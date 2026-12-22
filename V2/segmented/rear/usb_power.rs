//! Steady periodic thermal solution and peak electrical screen of the USB-only assembly.
use super::*;
#[path = "fan.rs"]
mod fan;
#[path = "input.rs"]
mod input;
use input::*;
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
// Confirm that the candidate areas can meet the resistance budgets in bulk.
// Contacts, PCB and plastic spreading must fit in the balance on the bench.
fn check_material() {
    let mut area = [0.; 2];
    for line in include_str!("../case/recess/contact.tsv").lines().skip(1) {
        let f: Vec<f64> = line.split('\t').map(|s| s.parse().unwrap()).collect();
        assert!((f[5] - 5.666).abs() < 0.05);
        area[usize::from(f[3] <= 75.)] += f[4];
    }
    let bulk = |a: f64| 1000. * 5.666 / (1.3 * a * 0.85);
    assert!(bulk(area[0]) + 4.0 <= 9.0 && bulk(area[1]) + 21.0 <= 30.);
    assert!(1000. / (5. * 300. * 4.) + 1.33 <= 1.5);
}
fn exercise(pattern: &str, pulses: &[(u16, f64)], audio: f64, report: &mut String) {
    let panel = if pattern == "old_panel_control" {
        0.135
    } else {
        power::UI_A
    };
    simulate(pattern, pulses, audio, panel, report);
}
struct Covered {
    heat: f64,
    air: f64,
    seed: f64,
    gate: &'static str,
    model: Model,
    watts: State,
    source: f64,
    hottest: f64,
    motor: f64,
    boost_w: f64,
    drive_rise: f64,
}
fn simulate(
    pattern: &str,
    pulses: &[(u16, f64)],
    audio: f64,
    panel: f64,
    report: &mut String,
) -> Covered {
    run_fit(pattern, pulses, audio, panel, report, None)
}
fn run_fit(
    pattern: &str,
    pulses: &[(u16, f64)],
    audio: f64,
    panel: f64,
    report: &mut String,
    alternate: Option<fan::Fit>,
) -> Covered {
    let mut covered = None;
    for (name, kit, ambient, external, cable, eta, rail_v, link_factor) in [
        (
            "blocked_100mohm",
            Kit::Blocked,
            40.,
            MIN_V,
            0.100,
            0.83,
            4.85,
            1.1,
        ),
        (
            "covered_control",
            Kit::Covered,
            40.,
            MIN_V,
            CABLE,
            0.83,
            4.85,
            1.1,
        ),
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
            "blocked_no_seam",
            Kit::Blocked,
            40.,
            MIN_V,
            CABLE,
            0.83,
            4.85,
            1.1,
        ),
        (
            "blocked_no_carrier",
            Kit::Blocked,
            40.,
            MIN_V,
            CABLE,
            0.83,
            4.85,
            1.1,
        ),
        (
            "blocked_no_links",
            Kit::Blocked,
            40.,
            MIN_V,
            CABLE,
            0.83,
            4.85,
            0.,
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
        if alternate.is_some() && name != "covered_control" {
            continue;
        }
        let load = alternate.map_or_else(
            || power::panel_branch(audio, LOGIC_A, panel),
            |f| power::fan_branch(LOGIC_A, panel, f.current, f.accessory),
        );
        let accessory = if alternate.is_some_and(|f| !f.accessory) {
            0.
        } else {
            0.05
        };
        let mut w = [0.; N];
        let logic = 3.3 * (power::BANK + panel + 0.005 + 3. * 3.3 / 4700. + LOGIC_A + accessory);
        w[KEYS] = 3.3 * (power::BANK + 0.005);
        w[TRACO] = logic * (1. / 0.80 - 1.);
        w[DECK] = load - w[KEYS] - w[TRACO];
        w[MCU] = CPU_W * 0.70;
        w[POWER] = CPU_W * 0.30;
        let mut duties = [0.; 10];
        let (mut q_boost, mut net) = (0., 0.);
        let (mut amps, mut out, mut low, mut hap, mut seed, mut j8) =
            (0f64, 0f64, 10f64, 10f64, 10f64, 10f64);
        let mut ok = true;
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
            seed = seed.min(p.seed);
            j8 = j8.min(p.j8);
            net += weight * p.source * (external - p.source * cable);
            w[POWER] += weight * p.heat;
            w[BUCK] += weight * p.buck_loss;
            q_boost += weight * p.converter;
            w[LRA] += weight * n * 0.096;
            w[DECK] += weight * (p.deck_loop + rail_v * p.out - n * 0.096);
        }
        let mut m = Model::assembly(kit, true, false);
        let g = [0.01, 1. / 65., 0.];
        if link_factor > 0. {
            // One carrier strip. A separate seam strip couples the shell halves.
            // Resistances are effective requirements including all contact and spreading.
            if name != "blocked_no_carrier" {
                m.link(POWER, BASE, 9. * link_factor);
                m.link(BUCK, BASE, 30. * link_factor);
            }
            if name != "blocked_no_seam" {
                m.link(BASE, TOP, 1.5 * link_factor);
            }
        }
        converter(&mut m, &mut w, q_boost, g);
        if let Some(f) = alternate {
            // Effective external exchange only. Recirculation gets no credit.
            m.reject(AIR, 0.536 * f.cfm);
            let motor_w = f.current * 5.25;
            w[DECK] -= motor_w;
            w[AIR] += motor_w;
        }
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
        let gate = match (ok, air < 50. && hottest < 85. && motor < 70.) {
            (true, true) => "pass",
            (false, true) => "hold_supply",
            (true, false) => "hold_heat",
            (false, false) => "hold_supply_and_heat",
        };
        if name == "covered_control" {
            covered = Some(Covered {
                heat,
                air,
                seed,
                gate,
                model: m,
                watts: w,
                source: amps,
                hottest,
                motor,
                boost_w: q_boost,
                drive_rise: motor - t[KEYS],
            });
        }
        if !pattern.ends_with("_control")
            && !matches!(
                name,
                "extra_hot"
                    | "blocked_no_links"
                    | "blocked_no_seam"
                    | "blocked_no_carrier"
                    | "no_links"
            )
        {
            assert_eq!(gate, "pass", "{pattern} {name}");
            assert!(seed >= SEED_PLAY_MIN, "{pattern} {name} {seed}");
        }
        if pattern == "ten_at_max_rate" && name == "blocked_both" {
            assert!(air < 49.25 && hottest < 80. && motor < 65.);
        }
        writeln!(report,"{pattern}\t{name}\t{ambient}\t{external}\t{eta}\t{rail_v}\t{amps:.4}\t{:.0}\t{out:.4}\t{low:.4}\t{:.4}\t{:.4}\t{hap:.4}\t{heat:.3}\t{air:.2}\t{rear:.2}\t{regulator:.2}\t{hottest:.2}\t{motor:.2}\t{gate}",1000.*(ILIM_MIN-amps),seed,j8).unwrap();
    }
    covered.unwrap()
}

fn sensitivity() -> String {
    // Powered idles between hits. Hold all other loads and the 24 ms retrigger period fixed.
    let mut data = String::from("UI_mA\tpulse_ms\tmean_heat_W\tair_C\tmin_seed_V\tgate\n");
    for width in [0, 12, 15, 16, 17, 18, 24] {
        let duty = f64::from(width) / 24.;
        let pulses: Vec<_> = [(0, 1. - duty), (1023, duty)]
            .into_iter()
            .filter(|(_, w)| *w > 0.)
            .collect();
        let mut last = 0.;
        for ma in (25..=135).step_by(5) {
            let p = simulate(
                "sensitivity_control",
                &pulses,
                0.100,
                ma as f64 * 1e-3,
                &mut String::new(),
            );
            assert!(p.air > last);
            last = p.air;
            writeln!(
                data,
                "{ma}\t{width}\t{:.3}\t{:.3}\t{:.4}\t{}",
                p.heat, p.air, p.seed, p.gate
            )
            .unwrap();
        }
    }
    data
}
// Check advertised current and both CC orientations at each board operating
// point. The adapter can supply more on 3 A ports, but RUN never needs it.
fn sources() -> String {
    let dc = input::sweep();
    assert_eq!(dc, fs::read_to_string("power.tsv").unwrap());
    let mut table = String::from(
        "advertised_A\tactive_CC\tlow_CC_V\tpoints\tpeak_A\tmin_Seed_V\tmin_J8_V\tmin_HAP_V\tsource_margin_mA\tlimit_margin_mA\tgate\n",
    );
    for (rating, cc) in [(1.5, 0.71), (3., 1.31)] {
        for side in 0..2 {
            let mut pins = [0.; 2];
            pins[side] = cc;
            let mut peaks = [0.0_f64, 6., 6., 6.];
            let mut count = 0;
            for row in dc.lines().skip(1) {
                let cols: Vec<_> = row.split('\t').collect();
                assert_eq!(cols[15], "pass");
                let read = |i: usize| cols[i].parse::<f64>().unwrap();
                let v = read(0);
                let series = read(1) / 1000. + PRE;
                let start = v - INPUT_A * series;
                let bus = v - read(6) * series;
                assert!(allowed(pins, start, false, true) && allowed(pins, bus, true, true));
                assert!(start > threshold(28000., 1.223, 1.) && bus > threshold(28000., 1.116, 1.));
                assert_eq!(amber_ma(bus, true, true, 2.), 0.);
                assert!(read(6) < rating && read(6) < ILIM_MIN && read(7) >= SEED_PLAY_MIN);
                peaks[0] = peaks[0].max(read(6));
                for (k, i) in [7, 9, 10].into_iter().enumerate() {
                    peaks[k + 1] = peaks[k + 1].min(read(i));
                }
                count += 1;
            }
            let [a, seed, j8, hap] = peaks;
            assert_eq!(count, 486);
            writeln!(table,"{rating:.1}\tCC{}\t{cc}\t{count}\t{a:.4}\t{seed:.4}\t{j8:.4}\t{hap:.4}\t{:.1}\t{:.1}\tpass",side+1,1000.*(rating-a),1000.*(ILIM_MIN-a)).unwrap();
        }
    }
    table
}

#[test]
fn detector_and_current_limit_corners() {
    // Worst polarity of errors, not RSS. ±12 mV on D62 includes its
    // ±9.2 mV temperature limit plus a bias allowance. Both U61 inputs
    // load SENSE. Allow 5.5 mV offset, 20 nA/pin and 5 mV extra noise.
    for reference in [1.213, 1.237] {
        for top in [86600. * 0.997, 86600. * 1.003] {
            for bot in [100000. * 0.997, 100000. * 1.003] {
                let z = top * bot / (top + bot);
                let sense = reference * bot / (top + bot);
                let error = 0.0055 + 20e-9 * (2. * z + 5200.) + 0.005;
                assert!((sense - CC_TRIP).abs() + error < CC_ERROR);
                let bias = (4.25 - reference) / 12120. - reference / (top + bot) - 40e-9;
                assert!(bias > 100e-6);
            }
        }
    }
    assert!(CC_TRIP - CC_ERROR > 0.61 && CC_TRIP + CC_ERROR < 0.71);
    assert!(ILIM_MAX + INPUT_A < 1.5);
    assert!(ILIM_MIN > 1.20);
    // Negative controls. The old detector rejected 1.5 A, its eFuse
    // allowed too much current and 4.7 nF was too fast at 1 mF.
    assert!(1.225 * 100. / 102.43 > 1.16);
    assert!(3334. / 1650. > 1.5);
    assert!(0.965 + 2600. / (4700. * 0.90) > 1.5);
    assert!(0.965 + 2600. / (SLEW_PF * 0.90) < ILIM_MIN);
}

fn guards() {
    let mut text = String::from(
        "case\tCC1_V\tCC2_V\tBUS_V\talready_on\tNC_closed\tR74_fitted\tJ69_closed\tgate\tamber_mA_Vf2\n",
    );
    for (name, a, b, v, run, closed, expected) in [
        ("unplug", 0., 0., 0., true, true, false),
        ("default", 0.61, 0., 5., false, true, false),
        ("default_flip", 0., 0.61, 4.75, false, true, false),
        ("1.5A", 0.71, 0., 4.75, false, true, true),
        ("1.5A_flip", 0., 0.71, 4.75, false, true, true),
        ("3A_to_1.5A", 1.16, 0., 5., true, true, true),
        ("downgrade", 0.61, 0., 5., true, true, false),
        ("downgrade_flip", 0., 0.61, 5., true, true, false),
        ("1.5A_trip", 0.71, 0., 5., true, false, false),
        ("1.5A_collapse", 0., 0.71, 4., true, true, false),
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
    assert!(CC_TRIP - CC_ERROR > 0.61 && CC_TRIP + CC_ERROR < 0.71);
    assert!(threshold(28000., 1.223, 1.) < 4.75 && threshold(28000., 1.116, 1.) < 4.35);
    assert!(threshold(37400., 1.183, -1.) > 5.5 && threshold(37400., 1.223, 1.) < 6.);
    assert!(ILIM_MAX + INPUT_A < 1.5 && ILIM_MIN > 1.20);
    // TI Eq.4 plus 30% slew allowance, C61 -10%. Conservative overlap
    // of the fast RUN ramp and the heaviest quiet deck ramp.
    let fast = 2000. / (SLEW_PF * 0.90) * 1.30;
    let ramp = fs::read_to_string("ramp.tsv").unwrap();
    let starts: Vec<_> = ramp
        .lines()
        .filter(|r| r.starts_with("boot\t"))
        .map(|r| r.split('\t').collect::<Vec<_>>())
        .collect();
    assert_eq!(starts.len(), 9);
    assert!(starts.iter().all(|r| r[8] == "pass"));
    let load = starts
        .iter()
        .map(|r| r[5].parse::<f64>().unwrap())
        .fold(0., f64::max);
    let load = (load * 1000.).ceil() / 1000.;
    let mut rows = String::from("effective_uF\tassumed_start_A\tcap_peak_A\ttotal_peak_A\tgate\n");
    for (uf, pass) in [(100., true), (470., true), (1000., true), (2200., false)] {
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
        .find(|s| s.contains("USB + DIN + AUX + 90 panel notes, zone replay"))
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

    check_material();
    assert!(capture.contains("test concurrent_fan_under_load ..."));
    fan::report(&cycle(&edges, 252_000_000, 15), peak);
    fs::write("rear/sensitivity.tsv", sensitivity()).unwrap();
    guards();
    fs::write("rear/sources.tsv", sources()).unwrap();
    {
        let mut report = String::from(
            "pattern\tcase\tambient_C\tsource_V\teta\tS13_out_V\tpeak_USB_A\tmargin_mA\tpeak_S13_A\tmin_S13_in_V\tSeed_V\tJ8_V\tmin_haptic_V\tmean_heat_W\tair_C\tefuse_C\tconverter_C\thottest_C\tmotor_C\tgate\n",
        );
        for (name, pulses, audio) in [
            ("USB_DIN_AUX", cycle(&edges, 252_000_000, 15), peak),
            // Same audio and electronics, with the haptic drivers still powered at idle.
            ("quiet_haptics", vec![(0, 1.)], 0.100),
            ("old_panel_control", cycle(&full, 24_000_000, 15), 0.100),
            ("chords", cycle(&edges, 252_000_000, 15), 0.100),
            ("ten_at_max_rate", cycle(&full, 24_000_000, 15), 0.100),
            ("ten_18ms_control", cycle(&full, 24_000_000, 18), 0.100),
            ("ten_always_on_control", vec![(1023, 1.)], 0.100),
        ] {
            exercise(name, &pulses, audio, &mut report);
        }
        fs::write("rear/play.tsv", report).unwrap();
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
    fn active_correlation() {
        let dc = fs::read_to_string("power.tsv").unwrap();
        assert_eq!(dc, input::sweep());
        let watts = |n| {
            dc.lines()
                .skip(1)
                .map(|s| s.split('\t').collect::<Vec<_>>())
                .find(|f| f[0..6] == ["4.75", "150", "0.83", "4.85", "5.0605", n])
                .unwrap()[14]
                .parse::<f64>()
                .unwrap()
        };
        let mut report = String::new();
        exercise(
            "ten_at_max_rate",
            &[(0, 9. / 24.), (1023, 15. / 24.)],
            0.1,
            &mut report,
        );
        let mean = report
            .lines()
            .find(|s| s.contains("\tblocked_both\t"))
            .unwrap()
            .split('\t')
            .nth(13)
            .unwrap()
            .parse::<f64>()
            .unwrap();
        assert!(((9. * watts("0") + 15. * watts("10")) / 24. - mean).abs() < 0.00056);
    }
    #[test]
    fn matched_pulses_reduce_watts_without_contact_credit() {
        let full: Vec<_> = (0..10).map(|z| (0, z)).collect();
        let mut report = String::new();
        exercise(
            "ten_at_max_rate",
            &cycle(&full, 24_000_000, 15),
            0.1,
            &mut report,
        );
        let values = |s: &str, name: &str| -> (f64, f64, f64, bool) {
            let fields: Vec<_> = s
                .lines()
                .find(|line| line.starts_with(&format!("ten_at_max_rate\t{name}\t")))
                .unwrap()
                .split('\t')
                .collect();
            (
                fields[6].parse().unwrap(),
                fields[13].parse().unwrap(),
                fields[14].parse().unwrap(),
                fields[19] == "pass",
            )
        };
        let old = values(include_str!("play-27.tsv"), "blocked_both");
        let new = values(&report, "blocked_both");
        assert!(old.0 - new.0 > 0.25 && old.1 - new.1 > 1.0 && new.3);
        for absent in ["blocked_no_carrier", "blocked_no_seam", "blocked_no_links"] {
            let control = values(&report, absent);
            assert_eq!((new.0, new.1), (control.0, control.1));
            assert!(control.2 > new.2);
            assert_eq!(control.3, absent == "blocked_no_carrier");
        }
        assert!(!values(&report, "extra_hot").3);
        let before = values(include_str!("play-35.tsv"), "covered_control");
        let covered = values(&report, "covered_control");
        assert!(!before.3 && covered.3 && covered.2 < 49.65);
        assert!(before.1 - covered.1 > 0.40);
    }
    #[test]
    fn copper_alone_is_insufficient_and_excessive_clicks_fail() {
        let full = |ms: f64, a| {
            simulate(
                "trial_control",
                &[(0, 1. - ms / 24.), (1023, ms / 24.)],
                0.1,
                a,
                &mut String::new(),
            )
        };
        let old = full(15., 0.135);
        let rated = full(15., power::UI_A);
        assert_eq!(old.gate, "hold_supply_and_heat");
        assert!(old.air >= 50.);
        assert!(old.seed > 4.33 && rated.seed > 4.36);
        assert_eq!(rated.gate, "pass");
        assert_eq!(full(18., power::UI_A).gate, "hold_heat");
        assert_eq!(sensitivity().lines().count(), 162);
    }
}
