//! Regulated battery pack feeding a protected star. These are engineering budgets, not measurements.
use std::fmt::Write;
pub fn rails(supply: f64, series: f64, deck_r: f64, branch: f64, cpu: f64) -> (f64, f64, f64) {
    let (mut bus, mut j8) = (supply, supply);
    for _ in 0..16 {
        let input = branch / j8 + cpu / bus;
        bus = supply - input * series;
        j8 = bus - deck_r * branch / j8;
    }
    (bus, j8, branch / j8 + cpu / bus)
}
pub fn calculate() -> String {
    let mut out=String::from("case\tload\tambient_C\tcase_K_W\tsource_V\tfuse_leads_ohm\tU31_ohm\tdeck_loop_ohm\tU4_A\tpack_A\tseed_V\tJ8_V\tU31_loss_W\tpack_loss_W\ttotal_heat_W\tinternal_C\tU31_C\tseed_proxy_C\tU4_C\tamp_C\tHall_C\tpack_hours_est\tgate\n");
    // Nominal 47 Wh usable nameplate assumption, further reduced for reserve, aging and conversion.
    for (name, supply, lead, ron, deck_r, sensor, seed, aux, eta, boost) in [
        (
            "typ", 5.00, 0.060, 0.079, 0.04, 0.0027, 0.20, 0.085, 0.90, 0.90,
        ),
        (
            "stress", 5.00, 0.065, 0.120, 0.04, 0.0036, 0.40, 0.135, 0.80, 0.82,
        ),
        (
            "low", 4.90, 0.065, 0.120, 0.04, 0.0036, 0.40, 0.135, 0.80, 0.82,
        ),
        (
            "long", 5.00, 0.20, 0.120, 0.10, 0.0036, 0.40, 0.135, 0.80, 0.82,
        ),
        (
            "weak", 4.75, 0.20, 0.120, 0.10, 0.0036, 0.40, 0.135, 0.80, 0.82,
        ),
    ] {
        for (mode, audio, haptic) in [
            ("muted", 0., 0.),
            ("monitor", 0.10, 0.015),
            ("click", 0.10, 0.15),
            ("overdrive", 2., 0.15),
        ] {
            let deck = 100. * sensor + aux + 0.005 + 3. * 3.3 / 4700. + haptic;
            let logic = 3.3 * deck / eta;
            let cpu = 3.3 * seed / eta;
            let amp = if audio == 0. { 0. } else { 0.04 + audio / 0.80 };
            let branch = logic + amp + 0.05;
            let (bus, j8, input) = rails(supply, lead + ron, deck_r, branch, cpu);
            let protection = input * input * ron;
            let drawn = supply * input;
            let loss = drawn * (1. / boost - 1.);
            // All the input energy including sound is counted inside the closed case.
            let heat = drawn + loss;
            let runtime = 47. * 0.85 / heat;
            assert!(
                (drawn
                    - (branch
                        + cpu
                        + input * input * (ron + lead)
                        + deck_r * (branch / j8).powi(2)))
                .abs()
                    < 1e-7
            );
            let electrical = bus >= 4.0 && j8 >= 4.75 && deck <= 1.0 && input <= 1.25;
            if name == "weak" {
                assert!(!electrical)
            }
            if matches!(name, "typ" | "stress") && mode != "overdrive" {
                assert!(electrical)
            }
            for ambient in [25., 40., 55.] {
                for case in [3., 5., 10.] {
                    let air = ambient + heat * case;
                    let diode = air + protection * 192.;
                    let proc = air + (cpu - 3.3 * seed) * 40.;
                    let reg = air + (logic - 3.3 * deck) * 40.;
                    let speaker = air + (amp - audio) * 115.;
                    let hall = air + sensor * 3.3 * 333.2;
                    // Air is only a lower bound on pack temperature. A 50 C screen leaves room below cutoff.
                    let thermal =
                        air < 50. && diode.max(proc).max(reg).max(speaker).max(hall) <= 85.;
                    let gate = match (electrical, thermal) {
                        (true, true) => "screen_pass",
                        (true, false) => "thermal",
                        (false, true) => "input",
                        _ => "both",
                    };
                    writeln!(out,"{name}\t{mode}\t{ambient}\t{case}\t{supply}\t{lead}\t{ron}\t{deck_r}\t{deck:.4}\t{input:.4}\t{bus:.4}\t{j8:.4}\t{protection:.4}\t{loss:.3}\t{heat:.3}\t{air:.1}\t{diode:.1}\t{proc:.1}\t{reg:.1}\t{speaker:.1}\t{hall:.1}\t{runtime:.2}\t{gate}").unwrap();
                }
            }
        }
    }
    out
}
