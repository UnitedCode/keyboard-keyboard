//! Steady periodic thermal solution and peak electrical screen of the USB-only assembly.
use super::*;
#[path = "input.rs"]
mod input;
use input::*;
// Aggregate series/spreading allowance after the identical parallel paths.
// Dimensions in mm. Derate AlN to 150 W/mK and budget pad bulk at 5 W/mK.
fn bridges(baseline: bool) -> [f64; 6] {
    let table = if baseline {
        include_str!("bridges-original.tsv")
    } else {
        include_str!("bridges.tsv")
    };
    let mut r = [f64::INFINITY; 6];
    let mut lines = table.lines().skip(1);
    for (i, key) in ["Seed", "deck", "carrier", "rows", "converter", "perimeter"]
        .into_iter()
        .enumerate()
    {
        if baseline && i >= 4 {
            break;
        }
        let mut fields = lines.next().unwrap().split('\t');
        assert_eq!(fields.next(), Some(key));
        let [num, len, width, thickness, face, pad, interface] =
            std::array::from_fn(|_| fields.next().unwrap().parse::<f64>().unwrap());
        assert!(fields.next().is_none() && num >= 1. && face <= len * width && interface >= 0.);
        r[i] = interface + 1000. / num * (len / (150. * width * thickness) + pad / (5. * face));
        assert!(r[i].is_finite() && r[i] > 0.);
    }
    assert!(lines.next().is_none());
    r
}

// Eliminate the converter node exactly, preserving heat balance and all
// pairwise paths between case halves and air. Zero conductance = absent link.
fn converter(m: &mut Model, w: &mut State, q: f64, g: [f64; 3]) {
    let nodes = [AIR, BASE, TOP];
    let sum = g.iter().sum::<f64>();
    for (i, &a) in nodes.iter().enumerate() {
        w[a] += q * g[i] / sum;
        for j in 0..i {
            if g[i] * g[j] > 0. {
                m.link(a, nodes[j], sum / (g[i] * g[j]));
            }
        }
    }
}
fn exercise(pattern: &str, pulses: &[(u16, f64)], audio: f64, report: &mut String, baseline: bool) {
    let links = bridges(baseline);
    for (name, kit, ambient, external, cable, eta, rail_v, link_factor) in [
        ("desk", Kit::Stock, 25., 5., 0.10, 0.90, 5., 1.),
        ("hot", Kit::Weak, 40., MIN_V, CABLE, ETA_MIN, 4.85, 1.),
        (
            "blocked",
            Kit::Blocked,
            40.,
            MIN_V,
            CABLE,
            ETA_MIN,
            4.85,
            1.,
        ),
        (
            "blocked_links_110pct",
            Kit::Blocked,
            40.,
            MIN_V,
            CABLE,
            ETA_MIN,
            4.85,
            1.1,
        ),
        (
            "blocked_eta_83pct",
            Kit::Blocked,
            40.,
            MIN_V,
            CABLE,
            0.83,
            4.85,
            1.,
        ),
        (
            "blocked_both",
            Kit::Blocked,
            40.,
            MIN_V,
            CABLE,
            0.83,
            4.85,
            1.1,
        ),
        (
            "blocked_no_perimeter",
            Kit::Blocked,
            40.,
            MIN_V,
            CABLE,
            0.83,
            4.85,
            1.1,
        ),
        (
            "blocked_no_converter_top",
            Kit::Blocked,
            40.,
            MIN_V,
            CABLE,
            0.83,
            4.85,
            1.1,
        ),
        (
            "blocked_links_150pct",
            Kit::Blocked,
            40.,
            MIN_V,
            CABLE,
            0.83,
            4.85,
            1.5,
        ),
        ("high", Kit::Weak, 40., 5.50, 0., ETA_MIN, 5.15, 1.),
        ("no_links", Kit::Weak, 40., MIN_V, CABLE, ETA_MIN, 4.85, 0.),
        ("extra_hot", Kit::Weak, 45., MIN_V, CABLE, ETA_MIN, 4.85, 1.),
    ] {
        // Upper bound for the entire shared feed using the longest Seed branch.
        let feed = power::Feed {
            copper: CARRIER_OHMS,
            ..supply(rail_v)
        };
        let rail = feed.solve(branch(audio, LOGIC_A), 1.65);
        let load = rail.pack * feed.supply;
        let mut w = budget(feed, audio, LOGIC_A, 0.05, power::BANK, 1.);
        w[DECK] += w[LRA];
        w[LRA] = 0.;
        let mut duties = [0.; 10];
        let (mut q_boost, mut q_rear, mut net) = (0., 0., 0.);
        let (mut amps, mut out, mut low, mut hap) = (0f64, 0f64, 10f64, 10f64);
        let mut ok = rail.vin >= 4.25
            && (5.0..=5.25).contains(&rail.j8)
            && rail.pack <= 1.25
            && rail.output <= 0.8;
        for &(mask, weight) in pulses {
            let n = mask.count_ones() as f64;
            for (i, t) in duties.iter_mut().enumerate() {
                if mask & (1 << i) != 0 {
                    *t += weight
                }
            }
            let h = n * ACTIVE_W + (10. - n) * IDLE_W;
            let p = solve(external, cable, rail_v, load, h, eta).unwrap();
            ok &= p.passes();
            amps = amps.max(p.source);
            out = out.max(p.out);
            low = low.min(p.input);
            hap = hap.min(p.hap);
            net += weight * p.source * (external - p.source * cable);
            q_rear += weight * p.heat;
            q_boost += weight * p.converter;
            w[LRA] += weight * n * 0.096;
            w[DECK] += weight * (rail_v * h / p.hap - n * 0.096);
        }
        let mut m = Model::assembly(kit, true, false);
        let mut g = [0.01, 1. / 65., 0.];
        if link_factor > 0. {
            for (node, r) in [MCU, DECK, POWER, KEYS].into_iter().zip(links) {
                m.link(node, TOP, link_factor * r)
            }
            // Retain the converter floor pad and add an independent upper path.
            g[1] += 1. / (40. * link_factor);
            if name != "blocked_no_converter_top" {
                g[2] = 1. / (links[4] * link_factor);
            }
            if name != "blocked_no_perimeter" && links[5].is_finite() {
                m.link(BASE, TOP, links[5] * link_factor);
            }
        }
        converter(&mut m, &mut w, q_boost, g);
        w[POWER] += q_rear;
        let heat: f64 = w.iter().sum();
        assert!((heat - net).abs() < 1e-6);
        let t = m.steady(w).map(|v| v + ambient);

        let air = t[AIR];
        let motor = t[KEYS] + duties.into_iter().fold(0., f64::max) * 125. * 0.096;
        let regulator =
            (q_boost + g[0] * air + g[1] * t[BASE] + g[2] * t[TOP]) / g.iter().sum::<f64>();
        // Local rise above the common board temperature. Bound the eFuse
        // with the full source current and a provisional 85 K/W to board.
        let rear = t[POWER] + amps.powi(2) * 0.060 * 85.;
        let hottest = peak(t).max(rear).max(regulator);
        assert!(heat.is_finite() && air.is_finite() && hottest.is_finite() && motor.is_finite());
        let gate = if !ok {
            "hold_supply"
        } else if air >= 50. || hottest >= 85. || motor >= 70. {
            "hold_heat"
        } else {
            "pass"
        };
        if !baseline
            && matches!(
                name,
                "desk"
                    | "hot"
                    | "high"
                    | "blocked"
                    | "blocked_both"
                    | "blocked_eta_83pct"
                    | "blocked_links_110pct"
                    | "blocked_links_150pct"
                    | "blocked_no_perimeter"
                    | "blocked_no_converter_top"
            )
            && !pattern.ends_with("_control")
        {
            assert_eq!(gate, "pass", "{pattern} / {name}");
        }
        // A pass on the limit alone is insufficient at the simultaneous
        // low-efficiency + poor-contact corner. Preserve an explicit reserve.
        if pattern == "ten_at_max_rate" && name == "blocked_both" {
            if baseline {
                assert_eq!(gate, "hold_heat");
            } else {
                assert!(air < 49.25 && hottest < 80. && motor < 65.);
            }
        }
        writeln!(report,"{pattern}\t{name}\t{ambient}\t{external}\t{eta}\t{rail_v}\t{amps:.4}\t{:.0}\t{out:.4}\t{low:.4}\t{:.4}\t{:.4}\t{hap:.4}\t{heat:.3}\t{air:.2}\t{rear:.2}\t{regulator:.2}\t{hottest:.2}\t{motor:.2}\t{gate}",1000.*(ILIM_MIN-amps),rail.vin,rail.j8).unwrap();
    }
}
fn guards() {
    let mut text = String::from(
        "case\tCC1_V\tCC2_V\tBUS_V\talready_on\tNC_closed\tR74_fitted\tJ69_closed\tgate\tamber_mA_Vf2\n",
    );
    for (name, a, b, v, run, closed, expected) in [
        ("unplug", 0., 0., 0., true, true, false),
        ("default", 0.61, 0., 5., false, true, false),
        ("1.5A", 0., 1.16, 5., false, true, false),
        ("downgrade", 1.16, 0., 5., true, true, false),
        ("3A", 1.31, 0., 4.75, false, true, true),
        ("flip", 0., 1.31, 5.50, false, true, true),
        ("droop", 0., 1.7, 4.35, true, true, true),
        ("start_low", 0., 1.7, 4.35, false, true, false),
        ("collapse", 1.7, 0., 4., true, true, false),
        ("overvoltage", 1.7, 0., 6., true, true, false),
        ("wrong_9V", 0., 1.7, 9., false, true, false),
        ("wrong_12V", 1.7, 0., 12., false, true, false),
        ("trip_or_open", 1.7, 0., 5., true, false, false),
    ] {
        // R74 parallels J69. Neither can bypass J68 or override CC detection.
        for (bypass, contact) in [(true, false), (false, false), (false, true), (true, true)] {
            let switch = bypass || contact;
            let on = allowed([a, b], v, run, closed && switch);
            assert_eq!(on, expected && switch);
            let amber = amber_ma(v, switch, on, 2.);
            assert_eq!(amber > 0., switch && v > 2. && !expected);
            writeln!(
                text,
                "{name}\t{a}\t{b}\t{v}\t{run}\t{closed}\t{bypass}\t{contact}\t{}\t{amber:.3}",
                if on { "enable" } else { "off" }
            )
            .unwrap();
        }
    }
    fs::write("rear/guards.tsv", text).unwrap();
    let sense = 1.225 * 100. / 102.43;
    assert!(sense - 0.025 > 1.16 && sense + 0.025 < 1.31);
    assert!(threshold(28000., 1.223, 1.) < 4.75 && threshold(28000., 1.116, 1.) < 4.35);
    assert!(threshold(37400., 1.183, -1.) > 5.5 && threshold(37400., 1.223, 1.) < 6.);
    assert!(ILIM_MAX < 3. && ILIM_MIN > 1.6);
    // TI Eq.4 plus 30% slew allowance, C61 -10%. Cold capacitive load only.
    let fast = 2000. / (4700. * 0.90) * 1.30;
    let mut rows = String::from("effective_uF\tassumed_start_A\tcap_peak_A\ttotal_peak_A\tgate\n");
    for (uf, load, pass) in [
        (100., 0.8, true),
        (470., 0.8, true),
        (1000., 0.8, true),
        (2200., 0.8, false),
    ] {
        let cap = uf * fast * 0.001;
        assert_eq!(cap + load < ILIM_MIN, pass);
        writeln!(
            rows,
            "{uf}\t{load}\t{cap:.3}\t{:.3}\t{}",
            cap + load,
            if pass { "pass" } else { "hold" }
        )
        .unwrap();
    }
    fs::write("rear/inrush.tsv", rows).unwrap();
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

    guards();
    for baseline in [true, false] {
        let mut report = String::from(
            "pattern\tcase\tambient_C\tsource_V\teta\tstar_V\tpeak_USB_A\tmargin_mA\tpeak_star_A\tmin_input_V\tSeed_V\tJ8_V\tmin_haptic_V\tmean_heat_W\tair_C\tefuse_C\tconverter_C\thottest_C\tmotor_C\tgate\n",
        );
        for (name, pulses, audio) in [
            ("USB_DIN_AUX", cycle(&edges, 252_000_000, 15), peak),
            ("chords", cycle(&edges, 252_000_000, 15), 0.100),
            ("ten_at_max_rate", cycle(&full, 24_000_000, 15), 0.100),
            ("ten_18ms_control", cycle(&full, 24_000_000, 18), 0.100),
            ("ten_always_on_control", vec![(1023, 1.)], 0.100),
        ] {
            exercise(name, &pulses, audio, &mut report, baseline);
        }
        fs::write(
            if baseline {
                "rear/play-original.tsv"
            } else {
                "rear/play.tsv"
            },
            report,
        )
        .unwrap();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn converter_split_preserves_heat_and_node_flows() {
        for g in [[0.01, 1. / 65., 0.], [0.01, 1. / 65. + 1. / 40., 1. / 24.]] {
            let mut m = Model::default();
            let mut w = [0.; N];
            let q = 0.93;
            converter(&mut m, &mut w, q, g);
            assert!((w.iter().sum::<f64>() - q).abs() < 1e-12);
            let temps = [47., 43., 45.];
            let die =
                (q + temps.iter().zip(g).map(|(t, k)| t * k).sum::<f64>()) / g.iter().sum::<f64>();
            for (i, a) in [AIR, BASE, TOP].into_iter().enumerate() {
                let flow = w[a]
                    - [AIR, BASE, TOP]
                        .into_iter()
                        .zip(temps)
                        .map(|(b, t)| m.g[a][b] * t)
                        .sum::<f64>();
                assert!((flow - (die - temps[i]) * g[i]).abs() < 1e-12);
            }
        }
    }
    #[test]
    fn same_source_and_duty_recover_and_reject_controls() {
        let full: Vec<_> = (0..10).map(|z| (0, z)).collect();
        let pulses = cycle(&full, 24_000_000, 15);
        let mut old = String::new();
        let mut new = String::new();
        exercise("ten_at_max_rate", &pulses, 0.1, &mut old, true);
        exercise("ten_at_max_rate", &pulses, 0.1, &mut new, false);
        assert_eq!(old.lines().count(), new.lines().count());
        for (a, b) in old.lines().zip(new.lines()) {
            let x: Vec<_> = a.split('\t').collect();
            let y: Vec<_> = b.split('\t').collect();
            assert_eq!(x[..14], y[..14]);
            match x[1] {
                "no_links" => {
                    assert_eq!(a, b);
                    assert_eq!(y[19], "hold_heat");
                }
                "blocked_both" | "blocked_links_110pct" | "blocked_eta_83pct" => {
                    assert_eq!(x[19], "hold_heat");
                    assert_eq!(y[19], "pass");
                    assert!(x[14].parse::<f64>().unwrap() - y[14].parse::<f64>().unwrap() > 1.);
                }
                "extra_hot" => assert_eq!(y[19], "hold_heat"),
                _ => {}
            }
        }
    }
}
