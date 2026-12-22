//! 45 C qualification. No changes to the original electrical load, haptic
//! timing, contact penalties or stop limits. Airflow means net outside air.
use super::*;
const AMBIENT: f64 = 45.;
const W_PER_K_CFM: f64 = 0.52; // 45 C, 1.10 kg/m^3 * 1005 J/(kg K) * 0.00047195
const VENTS: usize = 18;
const DIAMETER: f64 = 5.6;
const KEY_AREA: f64 = 900.; // qualification requirement in mm^2, measure assembled

// Sensitivity bound. Take the largest peak across mesh pitches and keep
// the existing 10% contact penalty. No electrical credit for added pours.
#[derive(Clone, Copy)]
struct Spread {
    efuse: f64,
    buck: f64,
}
const BUDGET: Spread = Spread {
    efuse: 85.,
    buck: 30. * 1.1,
};
fn spreading(revised: bool) -> Spread {
    let peak = |part: &str| {
        let mut values = vec![];
        for line in include_str!("../review/spreading.tsv").lines().skip(1) {
            let f: Vec<_> = line.split_whitespace().collect();
            if f[0] == part {
                assert!((f[7].parse::<f64>().unwrap() - 1.).abs() < 1e-5);
                assert!((f[8].parse::<f64>().unwrap() - 1.).abs() < 1e-5);
                values.push(f[if revised { 5 } else { 4 }].parse::<f64>().unwrap());
            }
        }
        assert_eq!(values.len(), 3);
        1.1 * values.into_iter().fold(0., f64::max)
    };
    Spread {
        efuse: BUDGET.efuse.max(peak("U60")),
        buck: BUDGET.buck.max(peak("U32")),
    }
}
fn condition(spread: Spread, mut c: Covered, kit: Kit, exchange: f64) -> Covered {
    let m = &mut c.model;
    // Replace the original BUCK to BASE conductance in both the steady
    // and transient systems. Keep its separate path to internal air.
    let delta = 1. / spread.buck - 1. / BUDGET.buck;
    for (i, j) in [(BUCK, BASE), (BASE, BUCK)] {
        m.g[i][i] += delta;
        m.g[i][j] -= delta;
    }
    let reference = Model::assembly(kit, true, false);
    for k in [BASE, TOP] {
        m.reject(k, reference.outside[k] - m.outside[k]);
    }
    m.reject(AIR, W_PER_K_CFM * exchange);
    let rise = m.steady(c.watts);
    let rejected: f64 = rise.iter().zip(m.outside).map(|(t, g)| t * g).sum();
    assert!((rejected - c.heat).abs() < 1e-7);
    let t = rise.map(|v| v + AMBIENT);
    c.air = t[AIR];
    c.motor = t[KEYS] + c.drive_rise;
    let converter = (c.boost_w + 0.01 * t[AIR] + t[BASE] / 65.) / (0.01 + 1. / 65.);
    c.hottest = peak(t)
        .max(t[POWER] + c.source.powi(2) * 0.060 * spread.efuse)
        .max(converter);
    assert!(c.source < ILIM_MIN && c.seed >= SEED_PLAY_MIN);
    c
}
fn load(
    spread: Spread,
    pulses: &[(u16, f64)],
    audio: f64,
    fan: bool,
    kit: Kit,
    cfm: f64,
) -> Covered {
    let base = if fan {
        fit(pulses, FAN_RUN_A, false, 0.)
    } else {
        simulate("speaker_control", pulses, audio, UI_A, &mut String::new())
    };
    condition(spread, base, kit, cfm)
}
fn pass(c: &Covered) -> bool {
    c.air < 50. && c.hottest < 85. && c.motor < 70.
}
fn needed(spread: Spread, pulses: &[(u16, f64)], audio: f64, fan: bool, kit: Kit) -> f64 {
    let (mut lo, mut hi) = (0, 150);
    assert!(pass(&load(spread, pulses, audio, fan, kit, 1.5)));
    while lo < hi {
        let i = (lo + hi) / 2;
        if pass(&load(spread, pulses, audio, fan, kit, i as f64 / 100.)) {
            hi = i;
        } else {
            lo = i + 1;
        }
    }
    lo as f64 / 100.
}
// Discharge coefficient, grille free area, leakage and mixing are assumed.
// Screening pressure only. No motor operating point is inferred from free CFM.
fn pressure(fan: bool, cfm: f64) -> f64 {
    let knob_area = VENTS as f64 * std::f64::consts::PI * (DIAMETER / 2.).powi(2);
    let q = cfm * 0.00047195 / 0.8;
    let dp = |a: f64| 0.5 * 1.10 * (q / (0.60 * a * 1e-6)).powi(2);
    if fan {
        dp(KEY_AREA + knob_area) + dp(250.) + dp(240.)
    } else {
        dp(KEY_AREA) + dp(knob_area)
    }
}

// Fit gauges for replacement control inserts only. These coordinates are
// derived from the current PCB, not from the photo or a shell measurement.
fn inserts() {
    let pcb = include_str!("../controller/controller.kicad_pcb");
    let mut svg = String::from(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="98mm" height="99mm" viewBox="0 0 98 99">
<g font-family="sans-serif" font-size="2.5" fill="#152734"><text x="3" y="5">V2   /   Trial inserts   ·   1:1   ·   Check fit before cutting</text>
<text x="3" y="10">Shaft Ø7.4 mm   ·   Vent Ø5.6 mm   ·   Knob Ø16 mm dashed</text>
"##,
    );
    let mut vents = 0;
    for bank in 0..3 {
        let pts: Vec<_> = (1 + bank * 4..=4 + bank * 4)
            .map(|n| {
                let key = format!("(property \"Reference\" \"RV{n}\"");
                let fp = pcb
                    .split("(footprint \"")
                    .find(|p| p.contains(&key))
                    .unwrap();
                assert!(fp.contains("(center 7.5 2.5)"));
                let a: Vec<f64> = fp
                    .split_once("(at ")
                    .unwrap()
                    .1
                    .split(')')
                    .next()
                    .unwrap()
                    .split_whitespace()
                    .map(|v| v.parse().unwrap())
                    .collect();
                assert_eq!(a.len(), 2);
                [a[0] + 7.5, a[1] + 2.5]
            })
            .collect();
        let cx = (pts[0][0] + pts[3][0]) / 2.;
        let cy = pts.iter().map(|p| p[1]).sum::<f64>() / 4.;
        let r = DIAMETER / 2.;
        let y = 24 + bank * 26;
        writeln!(svg,r##"<text x="3" y="{y}">RV{}</text><g transform="translate(50 {y})" stroke-width=".12" stroke="#172636" fill="none"><rect x="-37.9" y="-9.525" width="75.8" height="19.05"/>"##,bank*4+1).unwrap();
        for &[x, y] in &pts {
            writeln!(svg,r##"<g transform="translate({:.3} {:.3})"><circle r="3.7"/><circle r="8" stroke="#8090a0" stroke-dasharray=".6 .5"/></g>"##,x-cx,y-cy).unwrap();
        }
        for pair in pts.windows(2) {
            let x = (pair[0][0] + pair[1][0]) / 2.;
            for y in [-5.75_f64, 5.75] {
                assert!(9.525 - y.abs() - r > 0.9 && 37.9 - (x - cx).abs() - r > 0.9);
                assert!(
                    pts.iter()
                        .all(|p| (p[0] - x).hypot(p[1] - cy - y) > r + 8.2)
                );
                writeln!(
                    svg,
                    r##"<circle cx="{:.3}" cy="{y}" r="{r}" stroke="#00776a"/>"##,
                    x - cx
                )
                .unwrap();
                vents += 1;
            }
        }
        svg.push_str("</g>\n");
    }
    assert_eq!(vents, VENTS);
    svg.push_str(r##"<path d="M25 91v3m0-1.5h50m0-1.5v3" fill="none" stroke="#152734" stroke-width=".15"/><text x="45" y="97">50 mm</text></g></svg>"##);
    fs::write("case/vent-trial.svg", svg).unwrap();
}

pub(super) fn report(edges: &[(u16, f64)], peak: f64) {
    inserts();
    sweep(edges, peak, BUDGET, "rear/hot-budget-45.tsv");
    sweep(edges, peak, spreading(false), "rear/hot-before-45.tsv");
    sweep(edges, peak, spreading(true), "rear/hot-45.tsv");
}
fn sweep(edges: &[(u16, f64)], peak: f64, spread: Spread, file: &str) {
    let mut rows = String::from(
        "stimulus\tbuild\tsurface\ttrip_C\texchange_CFM\tfirst_pass_CFM_0p01_step\tpath_Pa_est\tW\tinlet_A_running\tfirst_on_s\tpeak_air_2h_C\tsteady_air_C\tmax_part_C\tmax_actuator_C\tU60_screen_C\tU32_node_C\tgate\n",
    );
    for (trial, pulses, audio) in [("ten", TEN, 0.1), ("USB_DIN_AUX", edges, peak)] {
        for (name, kit) in [
            ("desk", Kit::Stock),
            ("weak", Kit::Weak),
            ("covered", Kit::Covered),
        ] {
            for fan in [false, true] {
                let limit = needed(spread, pulses, audio, fan, kit);
                let off = condition(spread, fit(pulses, 0., false, 0.), kit, 0.);
                for cfm in [0., 0.1, 0.25, 0.4, 0.5, 0.75, 0.9] {
                    let run = load(spread, pulses, audio, fan, kit, cfm);
                    let steady = run.model.steady(run.watts);
                    let efuse = AMBIENT + steady[POWER] + run.source.powi(2) * 0.060 * spread.efuse;
                    let buck = AMBIENT + steady[BUCK];
                    let build = if fan { "fan" } else { "speaker" };
                    for trip in if fan { &[41., 45., 49.][..] } else { &[0.][..] } {
                        let mut rise = [0.; N];
                        let (mut on, mut first, mut air) = (false, None, AMBIENT);
                        for time in (0..7200).step_by(2) {
                            if fan {
                                on = thermostat(on, rise[DECK] + AMBIENT, *trip);
                                if on && first.is_none() {
                                    first = Some(time);
                                }
                            }
                            let c = if !fan || on { &run } else { &off };
                            rise = c.model.solve(c.watts, Some((rise, 2.)));
                            air = air.max(AMBIENT + rise[AIR]);
                        }
                        let ok = pass(&run) && air < 50. && (!fan || on);
                        let gate = if ok { "pass" } else { "hold" };
                        let time = first.map_or_else(|| "-".to_string(), |n| n.to_string());
                        writeln!(rows,"{trial}\t{build}\t{name}\t{trip}\t{cfm}\t{limit:.2}\t{:.3}\t{:.3}\t{:.4}\t{time}\t{air:.3}\t{:.3}\t{:.2}\t{:.2}\t{efuse:.3}\t{buck:.3}\t{gate}",pressure(fan,cfm),run.heat,run.source,run.air,run.hottest,run.motor).unwrap();
                        if name == "desk" && cfm >= 0.4 || cfm >= 0.75 {
                            assert!(ok, "{trial} {build} {name} {trip} {cfm} {air}");
                        }
                    }
                }
            }
        }
    }
    fs::write(file, rows).unwrap();
}
#[test]
fn thermal_thresholds_are_conditional() {
    let spread = spreading(true);
    let before = spreading(false);
    assert!(spread.efuse < before.efuse && spread.buck < before.buck);
    for fan in [false, true] {
        let c = |kit, q| load(spread, TEN, 0.1, fan, kit, q);
        assert!(!pass(&c(Kit::Stock, 0.)));
        assert!(!pass(&c(Kit::Covered, 0.5)));
        assert!(pass(&c(Kit::Stock, 0.4)));
        assert!(pass(&c(Kit::Covered, 0.75)));
        assert!(
            needed(spread, TEN, 0.1, fan, Kit::Covered) > needed(spread, TEN, 0.1, fan, Kit::Stock)
        );
        assert!(pressure(fan, 0.5) > pressure(fan, 0.25));
    }
}
