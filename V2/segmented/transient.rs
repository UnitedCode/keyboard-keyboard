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
    simultaneous_clicks(card)?;
    ramp(out_nom + deck_nom)?;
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
fn ramp(total: f64) -> Result<()> {
    use super::{monitor::input, pack};
    let mut table = String::from(
        "load\tcap_uF\tramp_ms\tcharging_A\tU32_A\tUSB_A\tseed_V\tU60_headroom_mA\tgate\n",
    );
    let target = power::setpoint(1.);
    for (mode, audio, click) in [("boot", 0., false), ("premature_hits_control", 0.10, true)] {
        for cap in [60e-6, total, 1.20 * total] {
            for ms in [6.42, 7.55, 8.68] {
                let charging = cap * target * 1000. / ms;
                let load = power::play_branch(audio, pack::LOGIC_A);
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
    fs::write("segmented/ramp.tsv", table)?;
    Ok(())
}
// Shared input transient. Use the high-power constant-P approximation
// after startup, with separate J62 wiring, hot copper and effective capacitance.
// Excludes switching loops, regulator current limits and supply recovery.
fn simultaneous_clicks(card: &Graph) -> Result<()> {
    use super::{monitor::input as dc, pack};
    for c in ["C62.1", "C63.1", "C32.1", "C33.1", "C35.1"] {
        card.connected(c, "J62.1")?;
    }
    let branch = power::play_branch(0.1, pack::LOGIC_A);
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
    fs::write("segmented/rear/clicks.tsv", rows)?;
    Ok(())
}
