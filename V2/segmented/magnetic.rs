//! Applied sensor-axis field sensitivity. Not a measured field map.
use super::*;
#[path = "shield/replay.rs"]
mod shield_test;
use std::f64::consts::TAU;
pub type Matrix = [[f64; 10]; 100];
pub const TRIAL: f64 = 0.2;
pub const BYPASS: f64 = 0.2;
const GAIN: f64 = 0.02225;

pub fn matrix() -> Result<Matrix> {
    load_distances("segmented/case/coupling-mm.tsv")
}
fn shields() -> Result<Vec<(String, Matrix)>> {
    let file = fs::read_to_string("segmented/shield/gains.tsv")?;
    let mut lines = file.lines();
    assert_eq!(
        lines.next(),
        Some("dy_mm\tdz_mm\tsensor\t1L\t1R\t2L\t2R\t3L\t3R\t4L\t4R\t5L\t5R")
    );
    let mut out = vec![];
    for offset in ["0\t0", "-0.5\t-0.5", "0.5\t-0.5", "-0.5\t0.5", "0.5\t0.5"] {
        let mut m = [[0.; 10]; 100];
        for (i, row) in m.iter_mut().enumerate() {
            let mut fields = lines
                .next()
                .unwrap()
                .strip_prefix(&format!("{offset}\tHE{}\t", i + 1))
                .unwrap()
                .split('\t');
            for a in row {
                *a = fields.next().unwrap().parse::<f64>()?;
                assert!(*a > 0.);
            }
            assert!(fields.next().is_none());
        }
        out.push((offset.into(), m));
    }
    assert!(lines.next().is_none());
    Ok(out)
}
pub fn shield_matrix() -> Result<Matrix> {
    let mut m = matrix()?;
    let shield = &shields()?[0].1;
    for (a, b) in m.iter_mut().flatten().zip(shield.iter().flatten()) {
        *a = *a * BYPASS + *b * (1. - BYPASS);
    }
    Ok(m)
}
fn load_distances(file: &str) -> Result<Matrix> {
    let mut m = [[0.; 10]; 100];
    let data = fs::read_to_string(file)?;
    let mut rows = data.lines();
    assert_eq!(
        rows.next(),
        Some("sensor\t1L\t1R\t2L\t2R\t3L\t3R\t4L\t4R\t5L\t5R")
    );
    for row in rows {
        let mut s = row.split_whitespace();
        let k = s.next().unwrap()[2..].parse::<usize>()? - 1;
        assert_eq!(m[k], [0.; 10]);
        for a in &mut m[k] {
            let d = s.next().unwrap().parse::<f64>()?;
            assert!(d > 0.);
            *a = (10. / d).powi(3);
        }
        assert!(s.next().is_none());
    }
    assert!(m.iter().flatten().all(|&a| a > 0.));
    Ok(m)
}

// Bound each device by its most recent click. Start immediately at full amplitude.
pub fn drive(edges: impl Iterator<Item = (u64, usize)>, now: u64, phase: f64) -> [f64; 10] {
    let mut wave = [0.; 10];
    for (t, z) in edges {
        if t > now {
            break;
        }
        let ms = (now - t) as f64 * 1e-6;
        wave[z] = (TAU * 0.240 * ms + phase).cos() * (-(ms - 15.).max(0.) / 80.).exp2();
    }
    wave
}
pub fn volts(m: &[f64; 10], wave: &[f64; 10], mt: f64) -> f64 {
    GAIN * mt * m.iter().zip(wave).map(|(a, b)| a * b).sum::<f64>()
}

// Check actual KiCad pin numbers on the joined controller. The physical harness
// maps each actuator to a pad pair, independently of the driver routing.
pub fn check(g: &Graph, motor: [usize; 10]) -> Result<()> {
    let part = |r: String, v: &str, ns: &[&str]| -> Result<()> {
        assert_eq!(g.components[&r], v);
        for (i, n) in ns.iter().enumerate() {
            if n.is_empty() {
                let name = g.net(&format!("{r}.{}", i + 1))?;
                assert!(name.starts_with("unconnected-"));
            } else {
                pin(g, format!("{r}.{}", i + 1), n)?;
            }
        }
        Ok(())
    };
    let v = "+3V3";
    let b = "HAP_BAT";
    let ground = "GND";
    for (p, n) in [
        ("J40.1", b),
        ("J40.2", ground),
        ("J11.1", "HAPTIC_TRIG"),
        ("J3.3", "SDA"),
        ("J3.4", "SCL"),
    ] {
        pin(g, p, n)?;
    }
    part("C425".into(), "10u", &[b, ground])?;
    part(
        "U54".into(),
        "SN74LVC1G04DBVR",
        &["", "SEL0", ground, "H_SIDE_N", v],
    )?;
    for i in 420..=424 {
        part(format!("C{i}"), "100n", &[v, ground])?;
    }
    for (side, letter) in ["L", "R"].into_iter().enumerate() {
        let rst = format!("H_RST{letter}");
        let left = side == 0;
        let mut bus = [if left { ground } else { v }, ground, &rst]
            .map(String::from)
            .to_vec();
        let mut decode = [
            "ROW0",
            "ROW1",
            "ROW2",
            if left { "SEL0" } else { "H_SIDE_N" },
            ground,
            "HAPTIC_TRIG",
            "",
            ground,
            "",
            "",
        ]
        .map(String::from)
        .to_vec();
        part(format!("R{}", 420 + side), "10k", &[v, &rst])?;
        part(
            format!("R{}", 422 + side),
            "1.8k",
            &[v, ["SCL", "SDA"][side]],
        )?;
        for row in 1..=5 {
            let z = 2 * (row - 1) + side;
            let [reg, sc, sd, tr, p, m] =
                ["REG", "SC", "SD", "T", "P", "M"].map(|k| format!("H{row}{letter}_{k}"));
            part(
                format!("U{}", 40 + z),
                "DRV2605LDGSR",
                &[&reg, &sc, &sd, &tr, v, "", &p, ground, &m, b],
            )?;
            part(format!("C{}", 400 + 2 * z), "1u", &[&reg, ground])?;
            part(format!("C{}", 401 + 2 * z), "2.2u", &[b, ground])?;
            part(format!("R{}", 400 + 2 * z), "4.7k", &[v, &sc])?;
            part(format!("R{}", 401 + 2 * z), "4.7k", &[v, &sd])?;
            pin(g, format!("J{}.1", 41 + motor[z]), &p)?;
            pin(g, format!("J{}.2", 41 + motor[z]), &m)?;
            if row == 5 {
                bus.push(ground.into());
            }
            bus.extend([sd, sc]);
            decode.insert(10, tr);
        }
        bus.extend(["", "", "", "", "", "", ground, "SCL", "SDA", v].map(String::from));
        decode.push(v.into());
        part(
            format!("U{}", 50 + side),
            "TCA9548APWR",
            &bus.iter().map(String::as_str).collect::<Vec<_>>(),
        )?;
        part(
            format!("U{}", 52 + side),
            "74HC238PW",
            &decode.iter().map(String::as_str).collect::<Vec<_>>(),
        )?;
    }
    Ok(())
}

#[derive(Clone, Copy, Default)]
struct Response {
    starts: usize,
    stops: usize,
    on: u32,
    off: u32,
    velocity: u8,
    peak: f64,
}
fn replay(
    mut n: Network,
    m: &Matrix,
    waves: &[[f64; 10]],
    amplitude: f64,
    stroke: f64,
    grouped: bool,
) -> [Response; 100] {
    replay_with_speaker(&mut n, m, waves, amplitude, stroke, grouped, |_, _| 0.)
}
fn replay_with_speaker(
    n: &mut Network,
    m: &Matrix,
    waves: &[[f64; 10]],
    amplitude: f64,
    stroke: f64,
    grouped: bool,
    speaker: impl Fn(usize, usize) -> f64,
) -> [Response; 100] {
    use switch::{ChannelFilter, SwitchEvent, SwitchState};
    n.harness_pf = 60.;
    let mut states = [SwitchState::new(); 100];
    let mut slow = [ChannelFilter::<4>::new(); 100];
    let mut fast = [ChannelFilter::<2>::new(); 100];
    let mut baseline = [0; 100];
    let mut out = [Response::default(); 100];
    for (tick, wave) in waves.iter().enumerate() {
        for sel in 0..8 {
            for row in 0..5 {
                for bank in 0..3 {
                    let voltage = n.sample(row, sel, bank, SETTLE_US as f64 * 1e-6, |k| {
                        let start = if grouped { arm::strike(k) } else { 30. };
                        let age = tick as f64 - start;
                        let err = volts(&m[k - 1], wave, amplitude) + speaker(k - 1, tick);
                        out[k - 1].peak = out[k - 1].peak.max(err.abs() * 4095. / 3.3);
                        2.18 - stroke * age.min(18. - age).clamp(0., 6.) / 6. + err
                    });
                    let key = n.keys[3 * row + bank][sel];
                    if key == 0 {
                        continue;
                    }
                    let i = key - 1;
                    let raw = (voltage * 4095. / 3.3).round().clamp(0., 4095.) as u16;
                    if tick == 0 {
                        baseline[i] = raw;
                        fast[i].prime(raw);
                        slow[i].prime(raw);
                        assert!(states[i].set_calibration(velocity::SWITCH_CALIBRATIONS[i]));
                    }
                    let r = &mut out[i];
                    match states[i].update(
                        slow[i].feed(raw),
                        fast[i].feed(raw),
                        baseline[i],
                        tick as u32,
                        i,
                    ) {
                        Some(SwitchEvent::NoteOn { velocity }) => {
                            r.starts += 1;
                            r.on = tick as u32;
                            r.velocity = velocity;
                        }
                        Some(SwitchEvent::NoteOff) => {
                            r.stops += 1;
                            r.off = tick as u32;
                        }
                        _ => (),
                    }
                }
            }
        }
    }
    out
}

pub fn screen(n: Network) -> Result<()> {
    let m = matrix()?;
    let budget = fs::read_to_string("segmented/case/field.tsv")?;
    let mut other = [0.; 100];
    for line in budget.lines().skip(1) {
        let s = line.split('\t').collect::<Vec<_>>();
        let i = s[0][2..].parse::<usize>()? - 1;
        other[i] = s[3].parse::<f64>()?;
        let limit = (f64::from(BASELINE_DRIFT_MAX) - other[i])
            / (m[i].iter().sum::<f64>() * GAIN * 4095. / 3.3);
        assert!((limit - s[5].parse::<f64>()?).abs() < 0.003 * limit);
    }
    let mut report=String::from("scenario\tmT_at_10mm\tpeak_added_counts\tworst_sensor\tmax_combined_counts\tover_20\tfalse_ons\tmissed_ons\tunpaired_keys\tmax_on_shift_ms\tmax_off_shift_ms\tchanged_velocities\tmax_velocity_change\n");
    let trace = fs::read_to_string("segmented/arm.txt")?;
    let events = pack::events(&trace);
    assert_eq!(events.len(), 30);
    let first = trace
        .split_once("First ADC read ")
        .unwrap()
        .1
        .split_whitespace()
        .next()
        .unwrap()
        .parse::<u64>()?;
    let start = first + CALIBRATION_SAMPLES as u64 * 1_000_000;
    shield_test::check(&n, &events, start)?;
    margin(&m, &other)?;
    draw(&m)?;
    let mut negative = false;
    let original = load_distances("segmented/case/original-mm.tsv")?;
    sensitivity(&n, &original, &m)?;
    for (name, stroke, grouped, polarity, phase) in [
        ("play_0", 0.359676, true, 0., 0.),
        ("play_90", 0.359676, true, 0., 0.25),
        ("play_180", 0.359676, true, 0., 0.5),
        ("play_270", 0.359676, true, 0., 0.75),
        ("idle_AC", 0., true, 0., 0.),
        ("idle_step", 0., false, -1., 0.),
        ("pressed_opposed", 0.359676, false, 1., 0.),
        ("pressed_assisted", 0.359676, false, -1., 0.),
        ("light_touch", 0.09, false, -1., 0.),
        ("near_threshold", 145. * 3.3 / 4095., false, -1., 0.),
        ("near_ac_0", 145. * 3.3 / 4095., true, 0., 0.),
        ("near_ac_90", 145. * 3.3 / 4095., true, 0., 0.25),
        ("near_ac_180", 145. * 3.3 / 4095., true, 0., 0.5),
        ("near_ac_270", 145. * 3.3 / 4095., true, 0., 0.75),
    ] {
        let waves = (0..if grouped { 560 } else { 90 })
            .map(|tick| {
                if grouped {
                    drive(
                        events.iter().copied(),
                        start + tick * 1_000_000,
                        TAU * phase,
                    )
                } else if (30..45).contains(&tick) {
                    [polarity; 10]
                } else {
                    [0.; 10]
                }
            })
            .collect::<Vec<_>>();
        let reference = replay(n.clone(), &m, &waves, 0., stroke, grouped);
        let expected = usize::from(stroke > 0.2);
        assert!(reference
            .iter()
            .all(|r| r.starts == expected && r.stops == expected));
        for mt in [
            0., 0.05, 0.1, TRIAL, 0.3, 0.4, 0.49, 0.5, 0.75, 1., 2., 4., 6., 8., 12.,
        ] {
            let mut bad = 0;
            let mut missed = 0;
            let mut unpaired = 0;
            let mut changed = 0;
            let mut over = 0;
            let (mut on, mut off, mut vel, mut worst, mut peak, mut combined) =
                (0, 0, 0, 1, 0., 0.0_f64);
            let data = replay(n.clone(), &m, &waves, mt, stroke, grouped);
            for (i, (r, c)) in data.into_iter().zip(reference).enumerate() {
                if r.peak > peak {
                    peak = r.peak;
                    worst = i + 1;
                }
                combined = combined.max(r.peak + other[i]);
                over += usize::from(r.peak + other[i] > f64::from(BASELINE_DRIFT_MAX));
                bad += r.starts.saturating_sub(c.starts);
                missed += c.starts.saturating_sub(r.starts);
                unpaired += usize::from(r.starts != r.stops);
                if c.starts == 1 && r.starts == 1 && r.stops == 1 {
                    on = on.max(c.on.abs_diff(r.on));
                    off = off.max(c.off.abs_diff(r.off));
                    vel = vel.max(c.velocity.abs_diff(r.velocity));
                    changed += usize::from(r.velocity != c.velocity);
                }
            }
            writeln!(report,"{name}\t{mt}\t{peak:.3}\tHE{worst}\t{combined:.3}\t{over}\t{bad}\t{missed}\t{unpaired}\t{on}\t{off}\t{changed}\t{vel}")?;
            if mt <= 0.1 || (mt <= TRIAL && !name.starts_with("near")) {
                assert_eq!(over + bad + missed + unpaired, 0, "{name} {mt}");
            }
            if name == "near_threshold" && mt == TRIAL {
                let old = replay(n.clone(), &original, &waves, mt, stroke, grouped);
                assert_eq!(
                    old.iter().map(|x| x.starts).sum::<usize>(),
                    12,
                    "old layout boundary control"
                );
                assert_eq!(bad, 0, "new nominal layout, 145 counts");
            }
            negative |= name == "idle_step" && bad > 0;
        }
    }
    assert!(negative, "stress case failed to elicit a spurious switch");
    fs::write("segmented/controller/pickup.tsv", report)?;
    Ok(())
}

// Shorten every path together as a conservative bound on relative position
// error. This is intentionally harsher than rigid translation of a mount.
fn sensitivity(n: &Network, old: &Matrix, new: &Matrix) -> Result<()> {
    let waves: Vec<_> = (0..90)
        .map(|t| {
            if (30..45).contains(&t) {
                [-1.; 10]
            } else {
                [0.; 10]
            }
        })
        .collect();
    let mut out=String::from("layout\tcloser_mm\tmT_at_10mm\tpeak_counts\tstarts_144\tstarts_145\tstarts_146\tstarts_147\tstarts_148\n");
    for offset in [0., 0.05, 0.1, 0.25, 0.5, 1.] {
        for mt in [0.1, TRIAL] {
            let mut previous = f64::INFINITY;
            for (name, m) in [("original", old), ("selected", new)] {
                let stressed =
                    m.map(|row| row.map(|gain| (10. / (10. / gain.cbrt() - offset)).powi(3)));
                let peak = stressed
                    .iter()
                    .map(|row| volts(row, &[-1.; 10], mt).abs() * 4095. / 3.3)
                    .fold(0., f64::max);
                assert!(peak < previous);
                previous = peak;
                write!(out, "{name}\t{offset}\t{mt}\t{peak:.5}")?;
                for counts in 144..=148 {
                    let data = replay(
                        n.clone(),
                        &stressed,
                        &waves,
                        mt,
                        f64::from(counts) * 3.3 / 4095.,
                        false,
                    );
                    write!(out, "\t{}", data.iter().filter(|r| r.starts > 0).count())?;
                }
                out.push('\n');
            }
        }
    }
    fs::write("segmented/controller/mount-sensitivity.tsv", out)?;
    let corners = fs::read_to_string("segmented/case/corners.tsv")?;
    let lines: Vec<_> = corners.lines().skip(1).collect();
    assert_eq!(lines.len(), 1000);
    let mut out = String::from(
        "layout\tdy_mm\tdz_mm\tmT_at_10mm\tpeak_counts\tlimiter\tstarts_145\tstarts_146\n",
    );
    for group in lines.chunks_exact(100) {
        let mut gains = [[0.; 10]; 100];
        let scenario = group[0]
            .split_whitespace()
            .take(3)
            .collect::<Vec<_>>()
            .join("\t");
        for (i, line) in group.iter().enumerate() {
            let (sensor, g) = line
                .strip_prefix(&scenario)
                .unwrap()
                .trim()
                .split_once('\t')
                .unwrap();
            assert_eq!(sensor, format!("HE{}", i + 1));
            // Equal step on every output, so only the sum enters the ADC.
            gains[i][0] = g.parse()?;
        }
        for mt in [0.1, TRIAL] {
            let mut result = vec![];
            for counts in [145., 146.] {
                let data = replay(n.clone(), &gains, &waves, mt, counts * 3.3 / 4095., false);
                let (i, r) = data
                    .iter()
                    .enumerate()
                    .max_by(|a, b| a.1.peak.total_cmp(&b.1.peak))
                    .unwrap();
                if result.is_empty() {
                    write!(out, "{scenario}\t{mt}\t{:.5}\tHE{}", r.peak, i + 1)?;
                }
                result.push(data.iter().filter(|r| r.starts > 0).count());
            }
            writeln!(out, "\t{}\t{}", result[0], result[1])?;
        }
    }
    fs::write("segmented/controller/corners.tsv", out)?;
    Ok(())
}

fn margin(m: &Matrix, other: &[f64; 100]) -> Result<()> {
    let mut result=String::from("closer_mm\texponent\tactive\tlimiter\tlimit_mT_at_10mm\tpeak_haptic_counts_at_0.1mT\tpeak_haptic_counts_at_0.2mT\n");
    for offset in [0., 0.5, 1., 2.] {
        for exponent in [2, 3, 4] {
            let mut limits = [(f64::INFINITY, 0, 0.0_f64); 11];
            for (k, row) in m.iter().enumerate() {
                let mut values = row.map(|w| {
                    let mm = 10. / w.cbrt() - offset;
                    (10. / mm).powi(exponent) * GAIN * 4095. / 3.3
                });
                // For N active motors, the sum of the N largest absolute
                // contributions bounds every N-motor subset at this sensor.
                values.sort_by(|a, b| b.total_cmp(a));
                let mut sum = 0.;
                for (i, v) in values.iter().enumerate() {
                    sum += v;
                    let limit = (f64::from(BASELINE_DRIFT_MAX) - other[k]) / sum;
                    let t = &mut limits[i + 1];
                    t.2 = t.2.max(sum);
                    if limit < t.0 {
                        t.0 = limit;
                        t.1 = k + 1;
                    }
                }
            }
            for (count, (limit, key, gain)) in limits.into_iter().enumerate().skip(1) {
                writeln!(
                    result,
                    "{offset}\t{exponent}\t{count}\tHE{key}\t{limit:.4}\t{:.3}\t{:.3}",
                    gain * 0.1,
                    gain * TRIAL
                )?;
            }
        }
    }
    fs::write("segmented/controller/placement.tsv", result)?;
    Ok(())
}

fn draw(m: &Matrix) -> Result<()> {
    let mut svg = String::from(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="1270" height="646" viewBox="0 0 1270 646" role="img" aria-labelledby="title desc">
<title id="title">Ten actuators and 100 Hall sensors</title>
<desc id="desc">Maximum added ADC counts at each switch, assuming a simultaneous aligned field of 0.2 millitesla per motor at ten millimetres.</desc>
<rect width="1270" height="646" fill="#101f30"/>
<g font-family="Arial, sans-serif" fill="#ffffff">
<text x="42" y="53" font-size="30" font-weight="bold">Hall pickup across the five rows</text>
<text x="42" y="86" font-size="18" fill="#c6d7e5">Assumed 0.20 mT per motor at 10 mm   ·   All ten aligned   ·   Inverse-cube estimate</text>
<text x="1225" y="49" text-anchor="end" font-size="15" fill="#79daca">KEYBOARD KEYBOARD   /   V2</text>
<text x="1225" y="86" text-anchor="end" font-size="16">Numbers identify sensors</text>
"##,
    );
    let coord = |x: f64| 660. + x * 2.51;
    let mut rows = [false; 5];
    for line in fs::read_to_string("segmented/case/routes.tsv")?
        .lines()
        .skip(1)
    {
        let f = line.split('\t').collect::<Vec<_>>();
        let id = f[0].parse::<usize>()?;
        let row = f[1].parse::<usize>()?;
        let y = 157 + (row - 1) * 83;
        let x = coord(f[2].parse()?);
        let peak = m[id - 1].iter().sum::<f64>() * TRIAL * GAIN * 4095. / 3.3;
        if !rows[row - 1] {
            writeln!(
                svg,
                r##"<rect x="89" y="{}" width="1140" height="52" rx="8" fill="#1b3347"/><text x="42" y="{}" font-size="18" fill="#aed2df">R{row}</text>"##,
                y - 26,
                y + 6
            )?;
            for (side, index) in [("L", 3), ("R", 4)] {
                let a = coord(f[index].parse()?);
                writeln!(
                    svg,
                    r##"<g transform="translate({a:.1} {})"><circle r="6" fill="#f2eddb"/><text x="13" y="5" font-size="14">{row}{side}</text></g>"##,
                    y - 39
                )?;
            }
            rows[row - 1] = true;
        }
        let color = if peak < 1. {
            "#35546e"
        } else if peak < 3. {
            "#167570"
        } else if peak < 5. {
            "#ffc96e"
        } else {
            "#ff8c67"
        };
        let fg = if peak < 3. { "white" } else { "#102639" };
        writeln!(
            svg,
            r##"<g transform="translate({x:.1} {y})"><title>HE{id} · {peak:.2} counts</title><rect x="-21" y="-20" width="42" height="40" rx="6" fill="{color}"/><text text-anchor="middle" font-size="16" y="6" fill="{fg}">{id}</text></g>"##
        )?;
    }
    svg.push_str(r##"<text x="42" y="564" font-size="18">Added ADC counts</text>"##);
    for (i, (color, range)) in [
        ("#35546e", "under 1"),
        ("#167570", "1 to &lt;3"),
        ("#ffc96e", "3 to &lt;5"),
        ("#ff8c67", "5 or more"),
        ("#f2eddb", "motor center along row"),
    ]
    .iter()
    .enumerate()
    {
        writeln!(
            svg,
            r##"<circle cx="{}" cy="558" r="8" fill="{color}"/><text x="{}" y="564" font-size="17">{range}</text>"##,
            242 + i * 167,
            260 + i * 167
        )?;
    }
    let (limiter, peak) = m
        .iter()
        .enumerate()
        .map(|(i, row)| (i + 1, volts(row, &[1.; 10], TRIAL) * 4095. / 3.3))
        .max_by(|a, b| a.1.total_cmp(&b.1))
        .unwrap();
    writeln!(
        svg,
        r##"<text x="42" y="611" font-size="18" fill="#b7cfde">HE{limiter} has the largest combined pickup ({peak:.2} counts). Compare with motor-off readings on the assembled frame.</text></g></svg>"##
    )?;
    fs::write("segmented/controller/hall-map.svg", svg)?;
    Ok(())
}

// Lumped open-drain release. A selected switch is approximated by 10 ohms.
// Cable, pad and device capacitances are scenarios, not a field extraction.
pub fn bus(g: &Graph) -> Result<()> {
    use circuit_workbench::spice;
    let data = fs::read_to_string("segmented/controller/copper.tsv")?;
    let mut lengths = std::collections::BTreeMap::new();
    for line in data.lines().skip(1) {
        let mut s = line.split('\t');
        lengths.insert(s.next().unwrap(), s.next().unwrap().parse::<f64>()?);
    }
    let mut out=String::from("trace_pF_mm\tother_upstream_pF\tnet\tselected_port\tupstream_pF\tbranch_pF\tup_rise_ns\tbranch_rise_ns\tunder_300ns\tR_up_ohm\n");
    let mut failed = false;
    for (pf, rest, control) in [(0.12, 60., false), (0.18, 120., false), (0.18, 120., true)] {
        for (i, net) in ["SCL", "SDA"].into_iter().enumerate() {
            let up = rest + pf * lengths[net];
            for z in 0..=10 {
                let branch = if z == 10 {
                    "isolated".to_string()
                } else {
                    format!("H{}{}_{}", 1 + z / 2, ["L", "R"][z % 2], ["SC", "SD"][i])
                };
                let down = if z == 10 {
                    0.
                } else {
                    15. + pf * lengths[branch.as_str()]
                };
                let mut circuit=format!("V2 selector release\nVdd rail 0 3.3\nRup rail up {}\nCup up 0 {up}p\nVgate gate 0 PULSE(3.3 0 1u 1n 1n 5u 10u)\nSsink up 0 gate 0 SW1\n.model SW1 SW(Ron=1 Roff=1e10 Vt=1.6 Vh=0.05)\n",if control {2200.}else{g.value(&format!("R{}",422+i))?});
                let mut names = vec!["time", "v(up)"];
                if z < 10 {
                    writeln!(
                        circuit,
                        "Rpass up down 10\nRdown rail down {}\nCdown down 0 {down}p",
                        g.value(&format!("R{}", 400 + 2 * z + i))?
                    )?;
                    names.push("v(down)");
                }
                circuit.push_str(".end");
                let tr = spice::solve(&circuit, "tran 1n 4u", &names)?;
                let rise = |name: &str| {
                    let t = |level: f64| {
                        tr.vectors["time"][tr.vectors[name]
                            .iter()
                            .position(|&v| v >= level * 3.3)
                            .unwrap()]
                    };
                    (t(0.7) - t(0.3)) * 1e9
                };
                let u = rise("v(up)");
                let d = if z < 10 { rise("v(down)") } else { 0. };
                let pass = u.max(d) <= 300.;
                if !control {
                    assert!(pass && u > 0.);
                }
                failed |= !pass;
                writeln!(
                    out,
                    "{pf}\t{rest}\t{net}\t{branch}\t{up:.2}\t{down:.2}\t{u:.1}\t{d:.1}\t{pass}\t{}",
                    if control {
                        2200.
                    } else {
                        g.value(&format!("R{}", 422 + i))?
                    }
                )?;
            }
        }
    }
    assert!(failed, "heavy harness control should fail rise time");
    fs::write("segmented/controller/i2c.tsv", out)?;
    Ok(())
}
