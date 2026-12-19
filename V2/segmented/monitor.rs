//! Feed the ARM codec capture and GPIO times through the linear output and DC supply models.
use super::{power, Graph, Result};
use std::{
    f64::consts::{SQRT_2, TAU},
    fmt::Write,
    fs,
};

const RATE: f64 = 48014.0;
fn speaker(samples: impl Iterator<Item = f64>) -> Vec<f64> {
    // Two equal 270k resistors combine the sources. The 100 nF coupling capacitor
    // sees their parallel resistance plus the amplifier's assumed 10k input.
    let resistance = 270e3 / 2. + 10e3;
    let decay = (-1. / (RATE * resistance * 100e-9)).exp();
    let mut cap = 0.;
    samples
        .map(|v| {
            let difference = v - cap;
            cap += difference * (1. - decay);
            let btl = 15. * 10e3 / resistance * difference;
            btl * btl / 4.
        })
        .collect()
}
pub fn replay(g: &Graph) -> Result<()> {
    for (part, value) in [
        ("R9", 270e3),
        ("R10", 270e3),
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
    let trace = fs::read_to_string("segmented/arm.txt")?;
    let (_, edges) = trace.split_once("J11 edges (ns) [").unwrap();
    let rising: Vec<u64> = edges
        .split(']')
        .next()
        .unwrap()
        .split('(')
        .filter_map(|s| s.split_once(", true)").map(|(t, _)| t.parse().unwrap()))
        .collect();
    assert!(rising.len() >= 9);
    let wav = fs::read("segmented/standalone.wav")?;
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
    writeln!(report,"{} frames, {} trigger rises. 5 V stress budget, 150 mA for 15 ms per trigger, quasi-static 1 ms bins.",watts.len(),rising.len())?;
    let mut minimum = 5_f64;
    let mut peak = 0_f64;
    let mut maximum = 0_f64;
    let mut active = 0;
    for (i, window) in watts.chunks(48).enumerate() {
        let t = (1e9 * (i * 48) as f64 / RATE) as u64;
        let click = rising
            .iter()
            .any(|&edge| edge < t + 1_000_000 && edge + 15_000_000 > t);
        let audio = window.iter().sum::<f64>() / window.len() as f64;
        if click && audio > 1e-4 {
            active += 1;
        }
        let deck = 0.36 + 0.135 + 0.005 + 3. * 3.3 / 4700. + if click { 0.15 } else { 0. };
        let branch = 3.3 * deck / 0.8 + 0.04 + audio / 0.8 + 0.05;
        let (_, j8, input) = power::rails(5., 0.065 + 0.120, 0.040, branch, 3.3 * 0.4 / 0.8);
        minimum = minimum.min(j8);
        maximum = maximum.max(input);
        peak = peak.max(audio);
    }
    assert!(active > 0 && minimum >= 4.75 && maximum < 1.25 && peak > 0.001 && peak < 0.1);
    writeln!(report,"{active} bins with actuator load and >0.1 mW audio. Peak window {:.2} mW into 4 ohms, {:.1} mA at pack, minimum {:.4} V at J8.",peak*1000.,maximum*1000.,minimum)?;
    println!("{report}");
    fs::write("segmented/monitor.txt", report)?;
    Ok(())
}
