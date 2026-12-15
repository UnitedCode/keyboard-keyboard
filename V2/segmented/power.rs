//! Sensitivity screen. Two parallel constant-power branches on a fused, switched supply.
//! Voltages in volts, currents in amperes, power in watts, thermal resistances in K/W.
use std::fmt::Write;

fn loaded(source: f64, resistance: f64, power: f64) -> f64 {
    (source + (source * source - 4. * resistance * power).sqrt()) / 2.
}

pub fn calculate() -> String {
    let mut out=String::from("case\tload\tambient_C\tcase_K_W\tsource_V\tpath_ohm\tseed_loop_ohm\tseed_pin38_A\tU4_out_A\tseed_loss_W\tU4_loss_W\tamp_loss_W\tsupply_A\tJ8_V\tseed_V\theat_W\tinternal_C\tseed_proxy_C\tU4_proxy_C\tamp_proxy_C\tHall_proxy_C\tgate\n");
    // Budget all three encoder contacts closed and 5 mA for the added selectors.
    for (name, sensor, seed, other, eff, source, path) in [
        ("typ", 0.0027, 0.20, 0.05, 0.90, 5.15, 0.08),
        ("stress", 0.0036, 0.40, 0.10, 0.80, 5.15, 0.08),
        ("low_end", 0.0036, 0.40, 0.10, 0.80, 5.10, 0.08),
        ("long_lead", 0.0036, 0.40, 0.10, 0.80, 5.10, 0.20),
        ("weak", 0.0036, 0.40, 0.10, 0.80, 4.75, 0.20),
    ] {
        let deck = 100. * sensor + other + 0.005 + 3. * 3.3 / 4700.;
        let seed_w = 3.3 * seed / eff;
        let deck_w = 3.3 * deck / eff;
        let seed_loss = seed_w - 3.3 * seed;
        let u4_loss = deck_w - 3.3 * deck;
        for (load, w, eta) in [("mute", 0., 1.), ("monitor", 0.5, 0.8), ("loud", 2., 0.82)] {
            let amp = if w == 0. { 0. } else { w / eta + 0.04 };
            let amp_loss = amp - w;
            let power = seed_w + deck_w + amp + 0.05;
            // Include connector/lead losses from J8 to the Seed inside the case.
            for remote in [0., 0.10] {
                let mut heat = power;
                for _ in 0..8 {
                    let seed_v = loaded(loaded(source, path, heat), remote, seed_w);
                    heat = power + remote * (seed_w / seed_v).powi(2);
                }
                let j8 = loaded(source, path, heat);
                let seed_v = loaded(j8, remote, seed_w);
                let input = heat / j8;
                assert!((source - input * path - j8).abs() < 1e-8);
                assert!((input - (deck_w + amp + 0.05) / j8 - seed_w / seed_v).abs() < 1e-8);
                let input_ok = j8 >= 4.75 && seed_v >= 5.0 && input <= 1.25 && deck <= 1.;
                if name == "weak" {
                    assert!(!input_ok);
                }
                for ambient in [25., 40., 55.] {
                    for case in [3., 5., 10.] {
                        let air = ambient + heat * case;
                        let seed_t = air + seed_loss * 40.;
                        let u4_t = air + u4_loss * 40.;
                        let amp_t = air + amp_loss * 115.;
                        let hall_t = air + sensor * 3.3 * 333.2;
                        let thermal_ok = seed_t.max(u4_t).max(amp_t).max(hall_t) <= 85.;
                        let gate = match (input_ok, thermal_ok) {
                            (true, true) => "screen_pass",
                            (false, true) => "input",
                            (true, false) => "thermal",
                            (false, false) => "both",
                        };
                        writeln!(out,"{name}\t{load}\t{ambient}\t{case}\t{source}\t{path}\t{remote}\t0\t{deck:.4}\t{seed_loss:.3}\t{u4_loss:.3}\t{amp_loss:.3}\t{input:.3}\t{j8:.4}\t{seed_v:.4}\t{heat:.3}\t{air:.1}\t{seed_t:.1}\t{u4_t:.1}\t{amp_t:.1}\t{hall_t:.1}\t{gate}").unwrap();
                    }
                }
            }
        }
    }
    out
}
