//! Charge-deficit envelope, not a switching macromodel. Current starts tracking
//! the new demand after a swept lag. No recharge credit in the first 60 us.
use super::{Graph, Result, power};
use circuit_workbench::spice;
use std::{fmt::Write, fs};

pub fn run(card: &Graph, deck: &Graph) -> Result<()> {
    let out_nom = card.value("C34")? + card.value("C36")? + card.value("C37")?;
    let deck_nom = deck.value("C303")? + deck.value("C314")?;
    for cap in ["C303.1", "C314.1"] {
        deck.connected(cap, "J8.1")?;
    }
    for cap in ["C303.2", "C314.2"] {
        deck.connected(cap, "J8.2")?;
    }
    assert!((out_nom - 141e-6).abs() < 1e-10 && (deck_nom - 57e-6).abs() < 1e-10);
    type_c_indicator()?;
    fan_control()?;
    simultaneous_clicks(card, false)?;
    simultaneous_clicks(card, true)?;
    ramp(out_nom + deck_nom, false)?;
    ramp(out_nom + deck_nom + 2.4e-6, true)?;
    let mut results = String::from(
        "bank\tedge\tlag_us\tloop_nH\tloop_mohm\tU32_effective_uF\tdeck_effective_uF\tJ33_min_V\tJ33_max_V\tJ8_min_V\tJ8_max_V\tlow_margin_mV\thigh_margin_mV\tgate\n",
    );
    let mut control_failed = false;
    for (bank, local, remote) in [("target", 40, 20), ("derated", 16, 8)] {
        for (edge, from, to, corner) in [("rise", 0.30, 0.70, -1.), ("fall", 0.70, 0.30, 1.)] {
            for lag in [2, 5, 10, 20, 40] {
                for (ind, res) in [(100, 30), (300, 60), (800, 100)] {
                    // Rinit supplies the operating point only. The current sources
                    // exactly balance before each edge. Include capacitor ESR.
                    let model = format!(
                        "Deck load step
Vref ref 0 {}
Rinit ref reg 100k
Istage 0 reg PWL(0 {from} {}u {from} {}u {to})
Rlocal reg co 0.018
Cout co 0 {local}u
Rloop reg wire {res}m
Lloop wire deck {ind}n
Rdeck deck cd 0.025
Cdeck cd 0 {remote}u
Iload deck 0 PWL(0 {from} 5u {from} 7u {to})
.end",
                        power::setpoint(corner),
                        5 + lag,
                        7 + lag
                    );
                    let sim = spice::solve(&model, "tran 25n 65u", &["time", "v(reg)", "v(deck)"])?;
                    let extrema = |net: &str| {
                        let v = &sim.vectors[net];
                        assert!(v.iter().all(|x| x.is_finite()));
                        (
                            v.iter().copied().fold(f64::INFINITY, f64::min),
                            v.iter().copied().fold(f64::NEG_INFINITY, f64::max),
                        )
                    };
                    let (lo, hi) = extrema("v(deck)");
                    let (a, b) = extrema("v(reg)");
                    assert!(
                        (sim.vectors["v(deck)"][0]
                            - (power::setpoint(corner) - from * f64::from(res) / 1000.))
                            .abs()
                            < 0.002
                    );
                    let low = (lo - power::FLOOR) * 1000.;
                    let high = (power::MAXIMUM - hi.max(b)) * 1000.;
                    let required = bank == "target" && lag <= 10 && ind <= 300;
                    let pass = low >= 150. && high >= 100.;
                    if required {
                        assert!(pass, "{edge}, lag {lag}, {ind} nH, {lo}..{hi}");
                    }
                    if bank == "derated" && lo < power::FLOOR {
                        control_failed = true;
                    }
                    let gate = match (required, pass) {
                        (true, true) => "required_pass",
                        (_, true) => "extra_pass",
                        _ if low < 0. || high < 0. => "outside_limits",
                        _ => "margin_shortfall",
                    };
                    writeln!(
                        results,
                        "{bank}\t{edge}\t{lag}\t{ind}\t{res}\t{local}\t{remote}\t{a:.5}\t{b:.5}\t{lo:.5}\t{hi:.5}\t{low:.1}\t{high:.1}\t{gate}"
                    )?;
                }
            }
        }
    }
    assert!(control_failed);
    fs::write("segmented/transient.tsv", results)?;
    Ok(())
}

// At the end of a linear soft start, capacitor charging power is at its
// maximum. Lump both banks at the far end with an upper bound on voltage.
// Hold haptics idle until regulation. Also test concurrent boot + all ten as a fault.
fn ramp(total: f64, fan: bool) -> Result<()> {
    use super::{monitor::input, pack};
    let mut table = String::from(
        "load\tcap_uF\tramp_ms\tcharging_A\tU32_A\tUSB_A\tseed_V\tU60_headroom_mA\tgate\n",
    );
    let target = power::setpoint(1.);
    for (mode, audio, click) in [("boot", 0., false), ("premature_hits_control", 0.10, true)] {
        for cap in [60e-6, total, 1.20 * total] {
            for ms in [6.42, 7.55, 8.68] {
                let charging = cap * target * 1000. / ms;
                let load = if fan {
                    power::fan_branch(pack::LOGIC_A, power::UI_A, 0., false)
                } else {
                    power::play_branch(audio, pack::LOGIC_A)
                };
                let h = 10. * if click { pack::ACTIVE_W } else { pack::IDLE_W };
                let p = input::at_target(
                    input::MIN_V,
                    input::CABLE,
                    4.85,
                    load + charging * target,
                    h,
                    0.83,
                    target,
                )
                .unwrap();
                let headroom = 1000. * (input::ILIM_MIN - p.source);
                if !click {
                    assert!(p.passes());
                }
                writeln!(
                    table,
                    "{mode}\t{:.1}\t{ms}\t{charging:.4}\t{:.4}\t{:.4}\t{:.4}\t{headroom:.1}\t{}",
                    cap * 1e6,
                    p.deck_a,
                    p.source,
                    p.seed,
                    if p.passes() { "pass" } else { "hold" }
                )?;
            }
        }
    }
    fs::write(
        if fan {
            "segmented/rear/fan-ramp.tsv"
        } else {
            "segmented/ramp.tsv"
        },
        table,
    )?;
    Ok(())
}
// Shared input transient. Use the high-power constant-P approximation
// after startup, with separate J62 wiring, hot copper and effective capacitance.
// Excludes switching loops, regulator current limits and supply recovery.
fn simultaneous_clicks(card: &Graph, fan: bool) -> Result<()> {
    use super::{monitor::input as dc, pack};
    for c in ["C62.1", "C63.1", "C32.1", "C33.1", "C35.1"] {
        card.connected(c, "J62.1")?;
    }
    let branch = if fan {
        power::fan_branch(pack::LOGIC_A, power::UI_A, power::FAN_START_A, false)
    } else {
        power::play_branch(0.1, pack::LOGIC_A)
    };
    let mut rows = String::from(
        "source_V\tcable_nH\tS13_pair_nH\tS13_in_uF\tC62_C63_uF\tU32_in_uF\tedge_us\tseed_min_V\tseed_max_V\tU32_in_min_V\tU32_in_max_V\tS13_in_min_V\tpeak_A\tgate\n",
    );
    let mut failed_control = false;
    for (v, cable, rail) in [(dc::MIN_V, dc::CABLE, 4.85), (5.50, 0., 5.15)] {
        let state = |h| dc::solve(v, cable, rail, branch, h, 0.83).unwrap();
        let idle = state(10. * pack::IDLE_W);
        let hit = state(10. * pack::ACTIVE_W);
        let deck = branch + hit.deck_loop + hit.buck_loss;
        let a = idle.converter + rail * idle.out;
        let b = hit.converter + rail * hit.out;
        for (lc, lp, cin) in [
            (200, 100, 1),
            (500, 300, 1),
            (500, 300, 10),
            (1500, 800, 1),
            (1500, 800, 10),
        ] {
            for (run, local) in [(10, 10), (22, 22), (44, 45)] {
                for edge in [2, 20] {
                    let model = format!(
                        "V2 protected input, ten-zone attack and release
Vsrc src 0 {v}
Lcord src wire {lc}n
Rin wire bus {}
Isense bus 0 {}
Rcommon bus star {}
Iled star 0 {}
Rbank star bank 18m
Cbank bank 0 {run}u
Rseed star seed {}
Bcpu seed 0 I={}/max(v(seed),2)
Rdeck star deck {}
Rcap deck local 18m
Cdeck local 0 {local}u
Bdeck deck 0 I={deck}/max(v(deck),2)
Rpair star lead {}
Lpair lead motor {lp}n
Cmodule motor 0 {cin}u
Vpower watts 0 PWL(0 {a} 20u {a} {}u {b} 400u {b} {}u {a})
Bmotor motor 0 I=v(watts)/max(v(motor),2)
.end",
                        cable + dc::PRE,
                        dc::INPUT_A,
                        dc::POST,
                        dc::RUN_A,
                        dc::SEED_R,
                        dc::CPU_W,
                        dc::DECK_R,
                        dc::PAIR,
                        20 + edge,
                        400 + edge
                    );
                    let sim = spice::solve(
                        &model,
                        "tran 50n 800u",
                        &["time", "v(seed)", "v(deck)", "v(motor)", "v(bus)"],
                    )?;
                    let x = &sim.vectors;
                    let span = |net: &str| {
                        x[net]
                            .iter()
                            .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), &z| {
                                assert!(z.is_finite());
                                (lo.min(z), hi.max(z))
                            })
                    };
                    let (lo, hi) = span("v(seed)");
                    let (dmin, dmax) = span("v(deck)");
                    let (hmin, _) = span("v(motor)");
                    // Current through source resistor from KCL at the protected node.
                    let peak = x["v(bus)"]
                        .iter()
                        .zip(&x["v(seed)"])
                        .map(|(bus, seed)| {
                            let star = seed + dc::SEED_R * dc::CPU_W / seed;
                            (bus - star) / dc::POST + dc::INPUT_A
                        })
                        .fold(0., f64::max);
                    assert!((x["v(seed)"][0] - idle.seed).abs() < 0.002);
                    let time = &x["time"];
                    assert!(*time.last().unwrap() >= 799e-6);
                    let ix = time.partition_point(|s| *s < 395e-6);
                    let settled = (x["v(seed)"][ix] - hit.seed).abs() < 0.002;
                    let pass = settled
                        && lo >= 4.25
                        && dmin >= 2.5
                        && dmax <= 5.50
                        && hmin >= 3.54
                        && peak < dc::ILIM_MIN;
                    if lc <= 500 && lp <= 300 {
                        assert!(
                            pass && lo >= dc::SEED_PLAY_MIN,
                            "{v} V, {lc}/{lp} nH, {run} uF, {edge} us"
                        );
                    }
                    failed_control |= !pass && lp == 800 && cin == 1;
                    // No clamp/UVLO model. Suppress nonphysical extrema after collapse.
                    if hmin < 2. {
                        writeln!(
                            rows,
                            "{v}\t{lc}\t{lp}\t{cin}\t{run}\t{local}\t{edge}\t-\t-\t-\t-\t-\t-\thold_model_range"
                        )?;
                        continue;
                    }
                    let gate = if pass { "pass" } else { "hold" };
                    writeln!(
                        rows,
                        "{v}\t{lc}\t{lp}\t{cin}\t{run}\t{local}\t{edge}\t{lo:.4}\t{hi:.4}\t{dmin:.4}\t{dmax:.4}\t{hmin:.4}\t{peak:.4}\t{gate}"
                    )?;
                }
            }
        }
    }
    assert!(failed_control);
    fs::write(
        if fan {
            "segmented/rear/fan-clicks.tsv"
        } else {
            "segmented/rear/clicks.tsv"
        },
        rows,
    )?;
    Ok(())
}

// Behavioral detector only. Test the two open collectors, actual divider,
// EN filter and shunt lamp together. RUN is a logic proxy here. Startup
// current, loaded bus droop and thermal behavior have separate checks.
fn type_c_indicator() -> Result<()> {
    use super::monitor::input::{CC_ERROR, CC_TRIP};
    let mut rows =
        String::from("active_CC\terror_mV\tstate\tms\tCC_V\ttrip_V\tEN_V\tRUN_logic\tamber_mA\n");
    for side in [1, 2] {
        for err in [-CC_ERROR, 0., CC_ERROR] {
            let ckt=format!("CC advertisement sequence, both comparators fitted
Vbus bus 0 4.75
Vref ref 0 1.225
R67 bus ref 12k
R70 ref sense 86.6k
R71 sense 0 100k
Voffset trip sense {err}
Vsrc cc{side} 0 PWL(0 0.61 5m 0.61 5.01m 0.71 50m 0.71 50.01m 1.31 70m 1.31 70.01m 0.71 90m 0.71 90.01m 0.61 110m 0.61 110.01m 1.31 160m 1.31)
R68 cc1 0 5100
R69 cc2 0 5100
S1 inhibit 0 cc1 trip oc
S2 inhibit 0 cc2 trip oc
.model oc sw(ron=50 roff=1e10 vt=0 vh=0.0001)
R65 bus inhibit 10k
R66 inhibit 0 20k
Sq60 en 0 inhibit 0 fet
.model fet sw(ron=5 roff=1e10 vt=2 vh=0.1)
R63 bus en 28k
R64 en 0 10k
C64 en 0 1u
Senable bus run en 0 uv
.model uv sw(ron=0.06 roff=1e10 vt=1.145 vh=0.055)
Rlogic run 0 100
Sq61 warn 0 run 0 fet
R73 bus warn 2200
Damber warn 0 amber
.model amber d(is=1e-20 n=2 rs=10)
.end");
            let sim = spice::solve(
                &ckt,
                "tran 10u 160m",
                &[
                    "time", "v(cc1)", "v(cc2)", "v(trip)", "v(en)", "v(run)", "v(warn)",
                ],
            )?;
            let v = &sim.vectors;
            for (name, t, on) in [
                ("default", 4, false),
                ("delay", 6, false),
                ("1.5A", 48, true),
                ("3A", 68, true),
                ("3A_to_1.5A", 88, true),
                ("default_again", 92, false),
                ("3A_restart", 158, true),
            ] {
                let i = v["time"].partition_point(|x| *x < f64::from(t) * 1e-3);
                let trip = v["v(trip)"][i];
                let cc = v[if side == 1 { "v(cc1)" } else { "v(cc2)" }][i];
                let en = v["v(en)"][i];
                let run = v["v(run)"][i] > 4.;
                let warn = v["v(warn)"][i];
                let ma = if warn < 0.1 { 0. } else { (4.75 - warn) / 2.2 };
                assert!((trip - CC_TRIP - err).abs() < 1e-5);
                assert_eq!(run, on, "CC{side} {err} {name} EN={en}");
                assert!(if on { ma == 0. } else { ma > 1. });
                writeln!(
                    rows,
                    "CC{side}\t{:.0}\t{name}\t{t}\t{cc:.2}\t{trip:.5}\t{en:.4}\t{run}\t{ma:.3}",
                    err * 1e3
                )?;
            }
            for (t, run) in v["time"].iter().zip(&v["v(run)"]) {
                if (0.048..0.090).contains(t) {
                    assert!(*run > 4.);
                }
            }
        }
    }
    fs::write("segmented/rear/indicator.tsv", rows)?;
    Ok(())
}

// Exercise the assembled control divider and open drain reset. U90 is an
// ideal hysteretic thermostat, U92 reset timing is imposed. Resistive motor
// proxy tests enable polarity, NOT rotor acceleration or current limiting.
fn fan_control() -> Result<()> {
    let mut table = String::from("delay_ms\ttrip_C\tstep\tms\tboard_C\tenable_V\tfan_V\ton\n");
    for delay in [130, 200, 270] {
        for trip in [41, 45, 49] {
            let release = delay + 630;
            let model = format!(
                "Optional J90 thermostat, preheated at plug-in
Vrail vin 0 PWL(0 5.05 600m 5.05 601m 4.0 629m 4.0 630m 5.05)
Vtemp temp 0 PWL(0 55 310m 55 330m {} 375m {} 390m 25 440m 25 460m 55 950m 55)
S90 vin hot temp 0 ts on
.model ts sw(ron=50 roff=1e11 vt={} vh=5)
Rlow hot 0 100k
R490 hot en 10k
R491 en 0 100k
Vhold hold 0 PWL(0 5 {delay}m 5 {}m 0 600m 0 601m 5 {release}m 5 {}m 0)
S92 en 0 hold 0 rst
.model rst sw(ron=100 roff=1e10 vt=2.5 vh=0.1)
S91 vin fan en 0 enabled
.model enabled sw(ron=1.3 roff=1e10 vt=1.4 vh=0.6)
C490 vin 0 100n
C491 vin 0 2.2u
C492 fan 0 100n
Rmotor fan 0 125
.end",
                trip - 5,
                trip - 5,
                trip - 5,
                delay + 1,
                release + 1
            );
            let sim = spice::solve(
                &model,
                "tran 50u 950m",
                &["time", "v(temp)", "v(en)", "v(fan)"],
            )?;
            let v = &sim.vectors;
            for (name, ms, expected) in [
                ("hot_start", 85, false),
                ("before_release", delay - 1, false),
                ("ready", delay + 3, true),
                ("hysteresis", 360, true),
                ("cooled", 425, false),
                ("reheat", 490, true),
                ("sag", 620, false),
                ("restart_delay", release - 1, false),
                ("restart", release + 3, true),
            ] {
                let i = v["time"].partition_point(|t| *t < ms as f64 * 0.001);
                let (en, fan, board) = (v["v(en)"][i], v["v(fan)"][i], v["v(temp)"][i]);
                assert!(
                    if expected {
                        en > 2.0 && fan > 4.9
                    } else {
                        en < 0.5 && fan < 0.05
                    },
                    "{name} {en} {fan}"
                );
                writeln!(
                    table,
                    "{delay}\t{trip}\t{name}\t{ms}\t{board:.1}\t{en:.4}\t{fan:.4}\t{expected}"
                )?;
            }
        }
    }
    fs::write("segmented/rear/fan-control.tsv", table)?;
    Ok(())
}
