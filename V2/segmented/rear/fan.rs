//! Alternate controller population. Current hypotheses are not motor curves.
use super::*;
use power::{FAN_RUN_A, FAN_START_A, UI_A};

#[derive(Clone, Copy)]
pub(super) struct Fit {
    pub current: f64,
    pub accessory: bool,
    pub cfm: f64,
}
const TEN: &[(u16, f64)] = &[(1023, 15. / 24.), (0, 9. / 24.)];
fn fit(pulses: &[(u16, f64)], current: f64, accessory: bool, cfm: f64) -> Covered {
    run_fit(
        "fan_control",
        pulses,
        0.,
        UI_A,
        &mut String::new(),
        Some(Fit {
            current,
            accessory,
            cfm,
        }),
    )
}
fn dc() -> String {
    let mut table = String::from(
        "population\taccessory_mA\tfan_mA\tpoints_per_CC_and_offer\tpeak_A\tmargin_mA\tmin_seed_V\tmin_J8_V\tmin_fan_V\tholds_per_486\n",
    );
    for (name, acc, amps) in [
        ("speaker", true, None),
        ("cold", false, Some(0.)),
        ("run", false, Some(FAN_RUN_A)),
        ("start", false, Some(FAN_START_A)),
        ("run_plus_accessory", true, Some(FAN_RUN_A)),
        ("start_plus_accessory", true, Some(FAN_START_A)),
        ("high_start_control", false, Some(0.120)),
    ] {
        let load = amps.map_or_else(
            || power::play_branch(0.1, LOGIC_A),
            |a| power::fan_branch(LOGIC_A, UI_A, a, acc),
        );
        let (mut total, mut holds, mut peak, mut seed, mut j8) = (0, 0, 0f64, 6f64, 6f64);
        for v in [MIN_V, 5., 5.50] {
            for cable in [0., 0.100, CABLE] {
                for eta in [0.83, ETA_MIN, 0.90] {
                    for rail in [4.85, 5., 5.15] {
                        for target in [power::setpoint(-1.), power::setpoint(1.)] {
                            for n in [0., 1., 10.] {
                                let p = at_target(
                                    v,
                                    cable,
                                    rail,
                                    load,
                                    n * ACTIVE_W + (10. - n) * IDLE_W,
                                    eta,
                                    target,
                                )
                                .unwrap();
                                for (cc, limit) in [(0.71, 1.5), (1.31, 3.)] {
                                    for pins in [[cc, 0.], [0., cc]] {
                                        assert!(
                                            allowed(pins, p.bus, true, true) && p.source < limit
                                        );
                                    }
                                }
                                total += 1;
                                peak = peak.max(p.source);
                                seed = seed.min(p.seed);
                                j8 = j8.min(p.j8);
                                holds += usize::from(!p.passes() || p.seed < SEED_PLAY_MIN);
                            }
                        }
                    }
                }
            }
        }
        assert_eq!(total, 486);
        if name == "start_plus_accessory" || name == "high_start_control" {
            assert!(holds > 0)
        } else {
            assert_eq!(holds, 0, "{name}")
        }
        // Allow 2.5 ohms in the feed, switch, return and connector. This
        // estimate applies while regulating voltage, not during limiting.
        let a = amps.unwrap_or(0.);
        let vf = if a > 0. {
            format!("{:.4}", j8 - 2.5 * a)
        } else {
            "-".into()
        };
        writeln!(
            table,
            "{name}\t{}\t{:.0}\t{total}\t{peak:.4}\t{:.1}\t{seed:.4}\t{j8:.4}\t{vf}\t{holds}",
            if acc { 50 } else { 0 },
            1000. * a,
            1000. * (ILIM_MIN - peak)
        )
        .unwrap();
    }
    table
}

fn thermostat(on: bool, board: f64, trip: f64) -> bool {
    if on {
        board > trip - 10.
    } else {
        board >= trip
    }
}

// MAX4785EXK. Bound the latching switch's 50..120 mA and 14..60 ms
// corners with resistive proxies. This cannot predict rotor startup,
// transient junction temperature or the much faster short-circuit spike.
fn faults() -> String {
    let mut rows = String::from(
        "limit_mA\tblank_ms\tproxy\tload_ohm\tterminal_V\tdraw_mA\tenergy_to_trip_mJ\tgate\n",
    );
    for limit in [0.050_f64, 0.080, 0.120] {
        for blank in [14., 60.] {
            for (name, resistance, duration) in [
                ("rated", 125., 100.),
                ("start_fast", 62.5, 10.),
                ("start_slow", 62.5, 40.),
                ("locked_proxy", 25., 100.),
                ("short", 0., 100.),
            ] {
                let current = limit.min(5.25 / (resistance + 1.3));
                let terminal = current * resistance;
                let trip = current >= limit && duration >= blank;
                let energy = if trip {
                    current * (5.25 - terminal) * blank
                } else {
                    0.
                };
                let gate = if trip {
                    "latched_off"
                } else if current >= limit {
                    "limited"
                } else {
                    "below_limit"
                };
                writeln!(rows,"{:.0}\t{blank}\t{name}\t{resistance}\t{terminal:.3}\t{:.2}\t{energy:.2}\t{gate}",1000.*limit,1000.*current).unwrap();
            }
        }
    }
    rows
}
#[test]
fn current_clamp_and_startup_corners() {
    let results = faults();
    for name in ["short", "locked_proxy", "rated", "start_fast", "start_slow"] {
        let latched = results
            .lines()
            .filter(|s| s.contains(name) && s.ends_with("latched_off"))
            .count();
        assert_eq!(
            latched,
            match name {
                "short" | "locked_proxy" => 6,
                "start_slow" => 2,
                _ => 0,
            },
            "{name}"
        );
    }
    // Divider R490 / R491, 1% and 1 µA enable leakage.
    let divided =
        |out: f64, pull: f64, down: f64, leak: f64| (out / pull + leak) / (1. / down + 1. / pull);
    assert!(divided(5. - 1.5, 10100., 99000., -1e-6) > 2.0);
    assert!(divided(0.4, 9900., 101000., 1e-6) < 0.5);
}
pub(super) fn report(edges: &[(u16, f64)], peak: f64) {
    fs::write("rear/fan-dc.tsv", dc()).unwrap();
    fs::write("rear/fan-faults.tsv", faults()).unwrap();
    let mut rows = String::from(
        "stimulus\tfit\taccessory_mA\teffective_CFM\tpeak_A\theat_W\tair_C\tboard_C\thottest_C\tactuator_C\tgate\n",
    );
    let mut soak = String::from(
        "stimulus\tambient_C\ttrip_C\teffective_CFM\tfirst_on_s\tstarts\ton_pct\tpeak_air_C\tfinal_air_C\tpeak_board_C\tair_gate\n",
    );
    for (name, pulses, audio) in [("ten", TEN, 0.1), ("USB_DIN_AUX", edges, peak)] {
        let line = |s: &mut String, label: &str, c: &Covered, cfm: f64, acc: bool| {
            let board = c.model.steady(c.watts)[DECK] + 40.;
            writeln!(
                s,
                "{name}\t{label}\t{}\t{cfm}\t{:.4}\t{:.3}\t{:.2}\t{board:.2}\t{:.2}\t{:.2}\t{}",
                if acc { 50 } else { 0 },
                c.source,
                c.heat,
                c.air,
                c.hottest,
                c.motor,
                c.gate
            )
            .unwrap();
        };
        let speaker = simulate("speaker_control", pulses, audio, UI_A, &mut String::new());
        line(&mut rows, "speaker", &speaker, 0., true);
        let off = fit(pulses, 0., false, 0.);
        line(&mut rows, "fan_disconnected", &off, 0., false);
        for cfm in [0., 0.1, 0.25, 0.5] {
            let on = fit(pulses, FAN_RUN_A, false, cfm);
            line(&mut rows, "fan", &on, cfm, false);
            line(
                &mut rows,
                "fan_plus_accessory",
                &fit(pulses, FAN_RUN_A, true, cfm),
                cfm,
                true,
            );
            // Backward Euler, 2 h, duty-averaged heat. Local PCB temperature
            // proxy for the thermostat, with threshold errors in both directions.
            for ambient in [25., 35., 40., 45.] {
                for trip in [41., 45., 49.] {
                    let mut t = [0.; N];
                    let (mut active, mut starts, mut first, mut seconds, mut air, mut board) =
                        (false, 0, 0, 0, ambient, ambient);
                    for sec in (0..7200).step_by(2) {
                        let next = thermostat(active, ambient + t[DECK], trip);
                        if !active && next {
                            starts += 1;
                            if starts == 1 {
                                first = sec
                            }
                        }
                        active = next;
                        let c = if active {
                            seconds += 2;
                            &on
                        } else {
                            &off
                        };
                        t = c.model.solve(c.watts, Some((t, 2.)));
                        air = f64::max(air, t[AIR] + ambient);
                        board = f64::max(board, t[DECK] + ambient);
                    }
                    if ambient <= 40. {
                        assert!(
                            air < 50.,
                            "{name} at {ambient} °C, trip {trip}, {cfm} CFM reached {air} °C"
                        );
                    }
                    let gate = if air < 50. { "pass" } else { "hold" };
                    writeln!(soak,"{name}\t{ambient}\t{trip}\t{cfm}\t{first}\t{starts}\t{:.2}\t{air:.3}\t{:.3}\t{board:.3}\t{gate}",seconds as f64/72.,ambient+t[AIR]).unwrap();
                }
            }
        }
    }
    fs::write("rear/fan-heat.tsv", rows).unwrap();
    fs::write("rear/fan-soak.tsv", soak).unwrap();
}
#[test]
fn hysteresis_and_blocked_grille() {
    for trip in [41., 45., 49.] {
        assert!(thermostat(false, trip, trip));
        assert!(thermostat(true, trip - 9., trip));
        assert!(!thermostat(false, trip - 1., trip));
        assert!(!thermostat(true, trip - 10., trip));
    }
    let blocked = fit(TEN, FAN_RUN_A, false, 0.);
    let vent = fit(TEN, FAN_RUN_A, false, 0.25);
    assert!(vent.air < blocked.air && vent.gate == "pass");
    assert!(blocked.air > fit(TEN, 0., false, 0.).air);
    // The extra 50 mA nearly consumes the thermal margin at zero exchange.
    let loaded = fit(TEN, FAN_RUN_A, true, 0.);
    assert!(loaded.air > blocked.air && (49.9..50.).contains(&loaded.air));
    assert_eq!(fit(TEN, FAN_START_A, true, 0.).gate, "hold_supply_and_heat");
}
#[test]
fn fan_start_reserves_the_accessory_budget() {
    assert_eq!(dc().lines().count(), 8);
}
