//! Current-limited power-path screen using the actual ARM haptic schedule.
//! Loaded voltage at the pack plug, VBUS measured at U60. SI units.
use super::*;
const CC_REF: f64 = 1.225;
const ILIM_R: f64 = 3010.;
const SET_R: f64 = 3160.;
const RUN_R: f64 = 0.106; // eFuse, copper and paired wires
const BAT_R: f64 = 0.055; // fuse and tail downstream of PH
const MUX_R: f64 = 0.060; // TPS2116, high R_on corner
const OVERHEAD: f64 = 0.005;
fn ratio(c: f64) -> f64 {
    let r = (3435. * (1. / (273.15 + c) - 1. / 298.15)).exp();
    r / (1. + r)
}
fn window(r: f64) -> (bool, bool) {
    ((0.404..0.659).contains(&r), (0.280..0.850).contains(&r))
}
fn adapter(cc1: f64, cc2: f64) -> bool {
    cc1.max(cc2) > CC_REF
}
#[derive(Clone, Copy)]
struct Source {
    cc: [f64; 2],
    usb: f64,
    pack: f64,
    ambient: f64,
    eta: f64,
    limit: f64,
    rate: f64,
    theta: f64,
    kit: Kit,
    link_factor: f64,
    extra_r: f64,
}
#[derive(Default)]
struct ResultRow {
    charge: f64,
    min_charge: f64,
    source: f64,
    run: f64,
    low: f64,
    heat: f64,
    air: f64,
    pack: f64,
    ic: f64,
    charger: f64,
    motor: f64,
    vin: f64,
    deck: f64,
    starved: bool,
}
fn trial(source: Source, pulses: &[(u16, f64)], audio: f64, permit: bool) -> ResultRow {
    let Source {
        cc,
        usb,
        pack,
        ambient,
        eta,
        limit,
        rate,
        theta,
        kit,
        link_factor,
        extra_r,
    } = source;
    let feed = supply(4.85);
    let rail = feed.solve(branch(audio, LOGIC_A), 1.65);
    let load = rail.pack * feed.supply;
    let mut w = budget(feed, audio, LOGIC_A, 0.05, power::BANK, 1.);
    w[DECK] += w[LRA];
    w[LRA] = 0.;
    let mut a = ResultRow {
        min_charge: 1.,
        low: 6.,
        vin: rail.vin,
        deck: rail.j8,
        ..Default::default()
    };
    let mut duties = [0.; 10];
    let mut q_boost = 0.;
    let mut q_charger = 0.;
    let mut net = 0.;
    for &(mask, weight) in pulses {
        let n = mask.count_ones() as f64;
        for (i, t) in duties.iter_mut().enumerate() {
            if mask & (1 << i) != 0 {
                *t += weight
            }
        }
        let h = n * ACTIVE_W + (10. - n) * IDLE_W;
        let mechanical = n * 0.096;
        let demand = load / eta + h;
        // SUSP is low only with a 3 A advertisement. The voltage
        // comparators can still force selection of the battery.
        let external = adapter(cc[0], cc[1]) && (CC_REF * 3.8..CC_REF * 4.16).contains(&usb);
        let regulated = if external { usb } else { pack };
        let r = RUN_R + MUX_R + if external { 0.030 } else { BAT_R } + extra_r;
        let v = 0.5 * (regulated + (regulated * regulated - 4. * r * demand).sqrt());
        let i = demand / v;
        let sys = v + i * RUN_R;
        let charging = external && permit;
        let set = if pack < 3.10 { 88. / SET_R } else { rate };
        let c = if charging {
            set.min(limit - OVERHEAD)
        } else {
            0.
        };
        a.min_charge = a.min_charge.min(c);
        a.charge += weight * c;
        let supply_i = i + c + OVERHEAD;
        a.source = a.source.max(supply_i);
        a.run = a.run.max(i);
        a.low = a.low.min(sys);
        let dc = if external {
            (usb - pack) * c + usb * OVERHEAD
        } else {
            pack * OVERHEAD
        };
        a.starved |= if external {
            supply_i >= 3. || v > 5.2
        } else {
            supply_i >= 2.
        };
        let loss = CORE_R * if external { c * c } else { supply_i * supply_i };
        net += weight * (supply_i * if external { usb } else { pack } - c * pack + loss);
        q_charger += weight * dc;
        q_boost += weight * (i * i * r + load * (1. / eta - 1.));
        w[CELL] += weight * loss;
        w[LRA] += weight * mechanical;
        w[DECK] += weight * (h - mechanical);
    }
    let mut m = Model::build(kit, true);
    // Isolated, nonconductive AlN fingers. The shell-to-ambient conductance
    // is unchanged. Contact and spreading allowances need bench validation.
    let nodes = [MCU, DECK, PATCH, POWER, KEYS];
    let paths = include_str!("bridges.tsv").lines().skip(1);
    assert_eq!(paths.clone().count(), nodes.len());
    for (line, node) in paths.zip(nodes) {
        let v: Vec<f64> = line
            .split_whitespace()
            .skip(1)
            .map(|n| n.parse().unwrap())
            .collect();
        let [num, len, width, thickness, face, pad, interface]: [f64; 7] = v.try_into().unwrap();
        let r = interface + 1000. / num * (len / (150. * width * thickness) + pad / (5. * face));
        if link_factor > 0. {
            m.link(node, TOP, link_factor * r)
        }
    }
    // Insulated 2 mm interface below the converter, 60 mm² usable area.
    // 6.67 K/W bulk plus 33.33 K/W for package, floor and interfaces.
    let pad = if link_factor > 0. {
        1. / (40. * link_factor)
    } else {
        0.
    };
    let floor = 1. / (1. / 65. + pad);
    m.link(AIR, BASE, 100. + floor);
    w[AIR] += q_boost * floor / (100. + floor) + q_charger;
    w[BASE] += q_boost * 100. / (100. + floor);
    a.heat = w.iter().sum();
    assert!((a.heat - net).abs() < 1e-6);
    let t = m.steady(w).map(|v| v + ambient);
    a.air = t[AIR];
    a.pack = t[CELL];
    a.charger = a.air + theta * q_charger;
    a.motor = t[KEYS] + duties.into_iter().fold(0., f64::max) * 125. * 0.096;
    a.ic = peak(t)
        .max(a.charger)
        .max((floor * a.air + 100. * t[BASE] + 100. * floor * q_boost) / (100. + floor));
    a
}
fn status(a: &ResultRow, source: Source) -> &'static str {
    if a.starved
        || a.low < 3.54
        || a.run > pack::GUARD_MIN
        || a.vin < 4.25
        || !(5.0..=5.25).contains(&a.deck)
    {
        return "hold_supply";
    }
    if !window(ratio(a.pack)).1 || a.air >= 50. || a.motor >= 70. || a.ic >= 85. || a.pack >= 55. {
        return "hold_heat";
    }
    if !adapter(source.cc[0], source.cc[1]) || !(CC_REF * 3.8..CC_REF * 4.16).contains(&source.usb)
    {
        "battery"
    } else if a.charge > 0. {
        "play_charge"
    } else {
        "play_only"
    }
}
pub fn run() {
    let file = std::env::args()
        .nth(2)
        .expect("--rear requires the USB test log");
    let capture = fs::read_to_string(file).unwrap();
    assert!(
        capture.contains("test result: ok.")
            && capture.contains("test concurrent_inputs_under_load ...")
    );
    let peak: f64 = capture
        .lines()
        .find(|s| s.contains("USB + DIN + AUX + 90 panel notes"))
        .unwrap()
        .split_once("accessory, ")
        .unwrap()
        .1
        .split_whitespace()
        .next()
        .unwrap()
        .parse()
        .unwrap();
    assert!(peak > 0. && peak <= 0.1);
    let edges = performance("arm.txt");
    let full: Vec<_> = (0..10).map(|z| (0, z)).collect();
    let mut out=String::from("test\tpattern\tamb_C\tUSB_V\tPH_V\tmean_charge_A\tmin_charge_A\tpeak_source_A\tpeak_RUN_A\tmin_SYS_V\tSeed_V\tdeck_V\theat_W\tair_C\tpack_C\tU60_C\tICmax_C\tmotor_C\tresult\n");
    let nominal = Source {
        cc: [1.31, 0.],
        usb: 5.,
        pack: 3.8,
        ambient: 25.,
        eta: 0.90,
        rate: 890. / SET_R,
        limit: 1610. / ILIM_R,
        theta: 44.5,
        kit: Kit::Weak,
        link_factor: 1.,
        extra_r: 0.,
    };
    for (pattern, pulses, audio) in [
        ("chords", cycle(&edges, 252_000_000, 15), 0.100),
        ("max_rate", cycle(&full, 24_000_000, 15), 0.100),
        ("usb_din_aux", cycle(&edges, 252_000_000, 15), peak),
    ] {
        for (name, s) in [
            ("room", nominal),
            (
                "wire_USB",
                Source {
                    extra_r: 0.045,
                    ..nominal
                },
            ),
            (
                "wire_USB_blocked",
                Source {
                    extra_r: 0.045,
                    kit: Kit::Blocked,
                    ..nominal
                },
            ),
            (
                "wire_battery_380",
                Source {
                    extra_r: 0.102,
                    usb: 0.,
                    ambient: 40.,
                    ..nominal
                },
            ),
            (
                "wire_battery_405",
                Source {
                    extra_r: 0.102,
                    usb: 0.,
                    ambient: 40.,
                    pack: 4.05,
                    ..nominal
                },
            ),
            (
                "blocked_room",
                Source {
                    kit: Kit::Blocked,
                    ..nominal
                },
            ),
            (
                "double_contact_R",
                Source {
                    kit: Kit::Blocked,
                    ambient: 40.,
                    link_factor: 2.,
                    ..nominal
                },
            ),
            (
                "detached",
                Source {
                    kit: Kit::Blocked,
                    ambient: 40.,
                    link_factor: 0.,
                    ..nominal
                },
            ),
            (
                "cold",
                Source {
                    ambient: 0.,
                    ..nominal
                },
            ),
            // Terminal voltage at the regulation target, no further charge requested.
            (
                "terminated",
                Source {
                    pack: 4.2,
                    rate: 0.,
                    ..nominal
                },
            ),
            (
                "stacked",
                Source {
                    usb: 5.08,
                    pack: 3.10,
                    rate: 975. / (SET_R * 0.99),
                    theta: 70.,
                    eta: 0.85,
                    ..nominal
                },
            ),
            (
                "flipped",
                Source {
                    cc: [0., 1.31],
                    ..nominal
                },
            ),
            (
                "weak_CC",
                Source {
                    cc: [1.16, 0.],
                    ..nominal
                },
            ),
            (
                "overvoltage",
                Source {
                    usb: 5.25,
                    ..nominal
                },
            ),
            (
                "low_limit",
                Source {
                    limit: 1500. / (ILIM_R * 1.01),
                    ..nominal
                },
            ),
            (
                "high_limit",
                Source {
                    limit: 1720. / (ILIM_R * 0.99),
                    rate: 975. / (SET_R * 0.99),
                    ..nominal
                },
            ),
            (
                "low_bus",
                Source {
                    usb: 4.75,
                    ..nominal
                },
            ),
            (
                "high_bus",
                Source {
                    usb: 5.08,
                    ..nominal
                },
            ),
            (
                "precharge",
                Source {
                    pack: 2.95,
                    ..nominal
                },
            ),
            (
                "empty_fast",
                Source {
                    pack: 3.1,
                    ..nominal
                },
            ),
            (
                "hot",
                Source {
                    ambient: 40.,
                    ..nominal
                },
            ),
            (
                "hot_high",
                Source {
                    ambient: 40.,
                    usb: 5.08,
                    ..nominal
                },
            ),
            ("battery", Source { usb: 0., ..nominal }),
            (
                "battery_hot",
                Source {
                    usb: 0.,
                    ambient: 40.,
                    ..nominal
                },
            ),
            (
                "blocked",
                Source {
                    kit: Kit::Blocked,
                    ambient: 40.,
                    ..nominal
                },
            ),
            (
                "lossy",
                Source {
                    eta: 0.85,
                    ..nominal
                },
            ),
            (
                "poor_PCB",
                Source {
                    theta: 70.,
                    ..nominal
                },
            ),
        ] {
            let on = trial(s, &pulses, audio, true);
            let off = trial(s, &pulses, audio, false);
            let gate = window(ratio(on.pack)).0;
            let a = if gate { &on } else { &off };
            let mut result = status(a, s);
            if !gate && s.usb > 0. && window(ratio(off.pack)).0 {
                result = "hold_cycling"
            }
            assert!(s.usb == 0. || a.source < 3.0);
            match name {
                "room" | "wire_USB" | "wire_USB_blocked" | "blocked_room" | "stacked"
                | "flipped" | "low_bus" | "precharge" | "empty_fast" => {
                    assert_eq!(result, "play_charge");
                    assert!(a.min_charge > 0. && a.charge <= 0.4);
                }
                "hot" | "cold" | "terminated" | "blocked" | "double_contact_R" => {
                    assert_eq!(a.charge, 0.);
                    assert_eq!(result, "play_only")
                }
                "weak_CC" | "overvoltage" | "battery" | "battery_hot" | "wire_battery_405" => {
                    assert_eq!(a.charge, 0.);
                    assert_eq!(result, "battery")
                }

                "detached" => assert_eq!(result, "hold_heat"),
                "wire_battery_380" => assert_eq!(result, "hold_supply"),
                _ => {}
            }
            writeln!(out,"{name}\t{pattern}\t{}\t{}\t{}\t{:.4}\t{:.4}\t{:.4}\t{:.4}\t{:.4}\t{:.4}\t{:.4}\t{:.3}\t{:.2}\t{:.2}\t{:.2}\t{:.2}\t{:.2}\t{result}",s.ambient,s.usb,s.pack,a.charge,a.min_charge,a.source,a.run,a.low,a.vin,a.deck,a.heat,a.air,a.pack,a.charger,a.ic,a.motor).unwrap();
        }
    }
    fs::write("rear/play.tsv", out).unwrap();
    handoff(nominal);
}
// Energy between the opening of one FET and closing of the other.
// Excludes comparator delay, converter feedback, inrush and wiring L/ESR.
fn handoff(s: Source) {
    let rail = supply(4.85).solve(branch(0.1, LOGIC_A), 1.65);
    let watts = 4.85 * rail.pack / s.eta + 10. * ACTIVE_W;
    // 0.1% R82 and R83. Keep the worst high falling comparator threshold.
    let min_sys = 1.17 * (1. + 19.6 * 1.001 / 9.99);
    let mut out = String::from("from\tstart_SYS_V\tgap_us\tCeff_uF\tend_SYS_V\tmax_UVLO_V\tgate\n");
    for (mode, voltage) in [("battery", s.pack), ("adapter", s.usb)] {
        let series = MUX_R + if mode == "battery" { BAT_R } else { 0.030 };
        let load_v = 0.5 * (voltage + (voltage * voltage - 4. * (series + RUN_R) * watts).sqrt());
        let start = voltage - series * watts / load_v;
        for us in [6.5, 8., 16., 40.] {
            for uf in [35., 80., 120., 200.] {
                let end = (start * start - 2. * watts * us / uf).max(0.).sqrt();
                if us <= 8. && uf >= 120. {
                    assert!(end > min_sys, "nominal handoff lost");
                }
                if mode == "battery" && us >= 8. && uf == 35. {
                    assert!(end < min_sys, "negative control");
                }
                let gate = if end >= min_sys {
                    "above_threshold"
                } else {
                    "reset_risk"
                };
                writeln!(
                    out,
                    "{mode}\t{start:.3}\t{us}\t{uf}\t{end:.3}\t{min_sys:.3}\t{gate}"
                )
                .unwrap();
            }
        }
    }
    fs::write("rear/handoff.tsv", out).unwrap();
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn charge_inhibit() {
        for r in [0., 1.] {
            assert_eq!(window(r), (false, false))
        }
        for t in [-10., 0., 4., 40., 42.] {
            assert!(!window(ratio(t)).0)
        }
        assert_eq!(window(ratio(25.)), (true, true));
        assert_eq!(window(ratio(45.)), (false, true));
        assert_eq!(window(ratio(55.)), (false, false));
    }
    #[test]
    fn cc_both_orientations() {
        for (lo, hi) in [
            (0., false),
            (0.61, false),
            (1.16, false),
            (1.31, true),
            (2.04, true),
        ] {
            assert_eq!(adapter(0., lo), hi);
            assert_eq!(adapter(lo, 0.), hi);
        }
    }
}
