//! Feed the ARM codec capture and GPIO times through the linear output and DC supply models.
use super::{Graph, Result, power};
use std::{
    f64::consts::{SQRT_2, TAU},
    fmt::Write,
    fs,
};

#[path = "rear/input.rs"]
pub(super) mod input;
use super::pack;
use super::speaker::{RATE, speaker};
pub fn replay(g: &Graph) -> Result<()> {
    let mut results = String::new();
    for (trace_name, wav_name) in [("arm", "standalone"), ("moving", "moving")] {
        writeln!(results, "{trace_name}")?;
        results += &trial(g, trace_name, wav_name)?;
    }
    println!("{results}");
    fs::write("segmented/monitor.txt", results)?;
    Ok(())
}
fn trial(g: &Graph, trace_name: &str, wav_name: &str) -> Result<String> {
    for (part, value) in [
        ("R9", 560e3),
        ("R10", 560e3),
        ("C304", 100e-9),
        ("C305", 100e-9),
    ] {
        assert!((g.value(part)? - value).abs() < 1e-9 * value);
    }
    let reference = speaker((0..48014).map(|i| SQRT_2 * (TAU * 440. * i as f64 / RATE).sin()));
    let reference = reference.iter().sum::<f64>() / RATE;
    let spice = fs::read_to_string("segmented/virtual.txt")?;
    let spice_ref: f64 = spice
        .lines()
        .find(|l| l.starts_with("J9 mono"))
        .unwrap()
        .split_whitespace()
        .nth_back(1)
        .unwrap()
        .parse()?;
    assert!((spice_ref - reference).abs() < 0.001);
    let trace = fs::read_to_string(format!("segmented/{trace_name}.txt"))?;
    let events = pack::events(&trace);
    let rising: Vec<_> = events.iter().map(|e| e.0).collect();
    assert!(rising.len() >= 10);
    assert_eq!(
        pack::active_mask(&events, rising[0], rising[0] + 2_000_000, 15),
        0x3ff
    );
    let mut usb_peak = 0_f64;
    let wav = fs::read(format!("segmented/{wav_name}.wav"))?;
    assert_eq!(&wav[20..24], &[1, 0, 2, 0]);
    assert_eq!(&wav[24..28], &48014_u32.to_le_bytes());
    assert_eq!(&wav[32..36], &[4, 0, 16, 0]);
    assert_eq!(&wav[36..40], b"data");
    let pcm = wav[44..].chunks_exact(4);
    assert!(trace.contains(&format!("{} audio frames,", pcm.len())));
    let mono = pcm.map(|f| {
        let sample = |pair: &[u8]| i16::from_le_bytes(pair.try_into().unwrap()) as f64 / 32767.;
        (sample(&f[..2]) + sample(&f[2..])) * SQRT_2 / 2.
    });
    let watts = speaker(mono);
    let mut report = format!(
        "{}\nLinear J9 reference {reference:.5} W vs ngspice {:.5} W\n",
        trace.lines().next().unwrap(),
        spice_ref
    );
    writeln!(
        report,
        "{} frames, {} zone triggers. Historical 150 mA merged control vs 150 mW per active zone on protected supply, 15 ms windows.",
        watts.len(),
        rising.len()
    )?;
    let mut minimum = 6_f64;
    let mut original = 6_f64;
    let mut worst = 6_f64;
    let mut max_input = 0_f64;
    let mut seed = 6_f64;
    let mut peak = 0_f64;
    let mut maximum = 0_f64;
    let mut active = 0;
    let mut history = Vec::new();
    for (i, window) in watts.chunks(48).enumerate() {
        let t = (1e9 * (i * 48) as f64 / RATE) as u64;
        let click = rising
            .iter()
            .any(|&edge| edge < t + 1_000_000 && edge + 15_000_000 > t);
        let audio = window.iter().sum::<f64>() / window.len() as f64;
        let motors = pack::active_mask(&events, t, t + 1_000_000, 15);
        let n = motors.count_ones() as f64;
        let h = n * pack::ACTIVE_W + (10. - n) * pack::IDLE_W;
        let point = input::solve(
            input::MIN_V,
            input::CABLE,
            4.85,
            power::play_branch(audio, pack::LOGIC_A),
            h,
            input::ETA_MIN,
        )
        .unwrap();
        assert!(point.passes());
        usb_peak = usb_peak.max(point.source);
        if click && audio > 1e-4 {
            active += 1;
        }
        let cpu = 3.3 * 0.40 / 0.80;
        let branch = power::stress_branch(audio, click, false);
        let base = power::legacy(power::previous(branch), cpu);
        let revised = power::STRESS.solve(branch, cpu);
        history.push([base, revised.j8, point.j8, audio]);
        original = original.min(base);
        minimum = minimum.min(revised.j8);
        maximum = maximum.max(revised.pack);
        worst = worst.min(point.j8);
        max_input = max_input.max(point.source);
        seed = seed.min(point.seed);
        peak = peak.max(audio);
    }
    // Conservative sequential bound after U60 begins ramping: C61 +10%,
    // slew -30%, 5.50 V plus the longest tested deck ramp. Replay time
    // starts at processor reset, not plug insertion. Check both on the bench.
    let quiet_ms = 5.5 * input::SLEW_PF * 1.10 / (2000. * 0.70) + 8.68;
    let quiet = (quiet_ms * RATE / 1000.).ceil() as usize;
    assert!(rising[0] as f64 > quiet_ms * 1e6 && watts[..quiet].iter().all(|p| *p < 1e-9));
    writeln!(
        report,
        "Cold-start replay quiet for {quiet_ms:.2} ms, first J11 trigger at {:.3} ms.",
        rising[0] as f64 * 1e-6
    )?;
    if trace_name == "moving" {
        plot(&history, &rising)?;
    }
    assert!(
        active > 0 && peak > 0.001 && peak < 0.10,
        "{trace_name} {peak} W, {active} active bins"
    );
    assert!(
        minimum - original > 0.25
            && worst >= power::FLOOR + 0.25
            && max_input < input::ILIM_MIN
            && seed >= input::SEED_PLAY_MIN
    );
    writeln!(
        report,
        "{active} bins with actuator load and >0.1 mW audio. Peak window {:.2} mW into {} ohms.",
        peak * 1000.,
        super::speaker::OHMS
    )?;
    writeln!(
        report,
        "USB-C 4.75 V source, 150 mΩ cable loop, 4.85 V haptic supply, peak {usb_peak:.4} A with timed zones and accessory. Historical 5 V control follows."
    )?;
    writeln!(
        report,
        "5 V replay, prior J8 {original:.4} V, regulated J8 {minimum:.4} V, {:.1} mV margin, J32 {:.1} mA peak.",
        (minimum - power::FLOOR) * 1000.,
        maximum * 1000.
    )?;
    writeln!(
        report,
        "4.75 V USB-C source, low regulation corner, extra 50 mA on 3.3 V. J8 {worst:.4} V, {:.1} mV margin, Seed3 {seed:.4} V, USB {:.1} mA peak.",
        (worst - power::FLOOR) * 1000.,
        max_input * 1000.
    )?;
    Ok(report)
}

fn plot(data: &[[f64; 4]], triggers: &[u64]) -> Result<()> {
    let mut svg = String::from(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="1040" height="446" viewBox="0 0 1040 446">
<title>Voltage at the deck during the moving-key and sensor-fault trial</title>
<rect width="1040" height="446" rx="12" fill="#101b29"/>
<g fill="#ecf1fa" font-family="Helvetica,Arial,sans-serif" font-size="15">
<text x="30" y="37" font-size="22" font-weight="bold">Keyboard Keyboard V2   /   Deck supply during playback</text>
<text x="30" y="62" fill="#a9bdd2">Moving-key trial with DIN and AUX   ·   Calculated in 1 ms windows from the ARM recording   ·   Shading shows haptic load</text>"##,
    );
    let x = |ms: f64| 85. + ms;
    let y = |v: f64| 294. - (v - power::FLOOR) * 460.;
    for edge in triggers {
        let left = x(*edge as f64 * 1e-6);
        writeln!(
            svg,
            r##"<rect x="{left:.1}" y="84" width="15" height="305" fill="#24374a"/>"##
        )?;
    }
    for tick in [5.2, 5.1, 5.0, 4.9, 4.8, power::FLOOR] {
        let pos = y(tick);
        let color = if tick == power::FLOOR {
            "#fa8f92"
        } else {
            "#3a4b60"
        };
        writeln!(
            svg,
            r#"<path stroke="{color}" d="M85 {pos:.1}h709"/><text x="24" y="{:.1}">{tick:.2} V</text>"#,
            pos + 5.
        )?;
    }
    svg.push_str(
        r##"<text x="813" y="304" fill="#fa8f92">Minimum input</text>
<text x="14" y="337" font-size="13">100 mW</text><text x="60" y="393">0</text>
<path stroke="#3a4b60" d="M85 332h709 M85 389h709"/>
<text x="813" y="364">Speaker power</text>"##,
    );
    for (n, (label, color)) in [
        ("Old direct feed", "#ffbd79"),
        ("Old regulated feed", "#42debc"),
        ("USB-C + accessory", "#9fc3ff"),
        ("", "#bdb2ff"),
    ]
    .into_iter()
    .enumerate()
    {
        let start = format!(r#"<path fill="none" stroke="{color}" stroke-width="2" d="M"#);
        svg.push_str(&start);
        let mut min = f64::INFINITY;
        for (i, d) in data.iter().enumerate() {
            min = min.min(d[n]);
            let pos = if n == 3 { 389. - 570. * d[n] } else { y(d[n]) };
            let point = format!("{:.1},{pos:.2}", x(i as f64 * 48e3 / RATE));
            if i > 0 {
                svg.push('L');
            }
            svg.push_str(&point);
            if i % 50 == 49 && i + 1 < data.len() {
                svg.push_str("\"/>\n");
                svg.push_str(&start);
                svg.push_str(&point);
            }
        }
        svg.push_str("\"/>");
        if n < 3 {
            let pos = y(min);
            writeln!(
                svg,
                r#"<g fill="{color}"><text x="813" y="{:.1}">{label}</text><text x="813" y="{:.1}" font-weight="bold">{min:.4} V min</text></g>"#,
                pos - 3.,
                pos + 14.
            )?;
        }
    }
    for ms in (0..=700).step_by(100) {
        writeln!(
            svg,
            r#"<text text-anchor="middle" x="{}" y="420">{ms} ms</text>"#,
            x(f64::from(ms))
        )?;
    }
    svg.push_str("</g></svg>\n");
    fs::write("segmented/replay.svg", svg)?;
    Ok(())
}
