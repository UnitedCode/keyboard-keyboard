#[path = "firmware/src/clunk.rs"]
#[allow(dead_code)]
mod clunk;
#[path = "oled64.rs"]
mod oled64;
use super::*;
use circuit_workbench::{carrier::shared, electrical::adc_index};
use oled64::Oled;
use virtual_daisy::{
    board::Board,
    machine::{Carrier, Error, Machine},
};
#[derive(Default)]
struct Rack {
    coupling: Option<magnetic::Matrix>,
    field_mt: f64,
    peak_pickup: f64,
    net: Network,
    oled: Oled,
    config: usize,
    selected: [u8; 2],
    fired: Vec<usize>,
    start: u64,
    first_adc: Option<u64>,
    moving: bool,
    frames: usize,
    samples: usize,
    last: u64,
    worst: u64,
    trigger: bool,
    edges: Vec<(u64, bool)>,
    addr: (usize, usize),
    changed: u64,
    settle: u64,
    seen: [u32; 5],
}
fn select(g: &[u16; 11]) -> (usize, usize) {
    (
        ((g[2] >> 8) & 7) as usize,
        (((g[6] >> 10) & 3) | ((g[1] >> 2) & 4)) as usize,
    )
}
impl Carrier for Rack {
    fn pins(&mut self, g: &[u16; 11], t: u64) -> [(u16, u16); 11] {
        let a = select(g);
        if a != self.addr {
            self.changed = t;
            self.addr = a;
        }
        let high = g[1] & (1 << 5) != 0;
        let zone = 2 * a.0 + (a.1 & 1);
        if self.trigger {
            assert_eq!(
                self.fired.last(),
                Some(&zone),
                "address changed during click"
            );
        } else if high {
            assert!(a.0 < 5 && t - self.changed >= 500);
            self.fired.push(zone);
        }
        if self.trigger != high {
            self.edges.push((t, high));
            self.trigger = high;
        }
        [(0, 0); 11]
    }
    fn i2c_write(&mut self, b: u8, a: u8, bytes: &[u8]) -> std::result::Result<(), Error> {
        let n = clunk::PROFILE.len();
        if b == 1 && matches!(a, 0x70 | 0x71) {
            assert_eq!(self.config % n, 0);
            assert_eq!(bytes.len(), 1);
            self.selected[(a & 1) as usize] = bytes[0];
            assert!(self.selected.iter().map(|b| b.count_ones()).sum::<u32>() <= 1);
            return Ok(());
        }
        if (b, a) == (1, 0x5a) {
            let mut expected = [0; 2];
            expected[self.config / n / 5] = 1 << (self.config / n % 5);
            if self.selected != expected || clunk::PROFILE[self.config % n] != bytes {
                return Err("unexpected haptic register write".into());
            }
            self.config += 1;
            return Ok(());
        }
        if (b, a) != (1, 0x3c) {
            return Err("wrong display".into());
        }
        self.oled
            .write(bytes)
            .map_err(|_| Error::from("OLED command"))
    }
    fn adc_input(
        &mut self,
        adc: u8,
        ch: u8,
        g: &[u16; 11],
        t: u64,
    ) -> std::result::Result<u32, Error> {
        let (r, s) = select(g);
        self.first_adc.get_or_insert(t);
        let b = adc_index(ch).map_err(|_| Error::from("ADC route"))?;
        if r >= 5 || b >= 5 || adc != 1 {
            return Err("unwired ADC/row".into());
        }
        if (r, s, b) == (0, 0, 0) {
            self.frames += 1;
            if self.frames == CALIBRATION_SAMPLES + 1 {
                self.start = t;
            }
            if self.start > 0 && self.last > 0 && self.last >= self.start {
                self.worst = self.worst.max(t - self.last)
            }
            self.last = t;
        }
        if b < 3 {
            self.seen[r] |= 1 << (8 * b + s);
        }
        let ms = if self.start == 0 {
            if self.moving {
                t as f64 / 1e6
            } else {
                0.
            }
        } else {
            (t - self.start) as f64 / 1e6
        };
        let dt = t - self.changed;
        if self.start > 0 && b == 0 {
            self.settle = self.settle.min(dt);
        }
        self.samples += 1;
        // Collapse the deck while the Seed remains alive. Simulate a midrail fault.
        if self.moving && self.start > 0 && ms >= 520. {
            return Ok(1_650_000);
        }
        let omitted = self.moving;
        let mut pickup = 0.;
        let v = self.net.sample(r, s, b, dt as f64 * 1e-9, |k| {
            if k >= CORNER {
                let pressed = match ms as u32 {
                    262..=280 => 4,
                    351..=357 | 374..=380 => 1,
                    358..=373 => 3,
                    _ => 0,
                };
                return if !omitted && pressed & (1 << (k - CORNER)) != 0 {
                    0.
                } else {
                    3.3
                };
            }
            if k > 100 {
                return if k == 101 && ms >= 62. { 0.2 } else { 1.65 };
            }
            let age = ms - strike(k);
            if let Some(matrix) = &self.coupling {
                let edges = self
                    .fired
                    .iter()
                    .zip(self.edges.iter().step_by(2))
                    .map(|(&z, &(ns, _))| (ns, z));
                let waves = magnetic::drive(edges, t, 0.);
                pickup = magnetic::volts(&matrix[k - 1], &waves, self.field_mt);
            }
            2.18 - 0.359676 * age.min(18. - age).clamp(0., 6.) / 6. + pickup
        });
        self.peak_pickup = self.peak_pickup.max(pickup.abs());
        Ok((v * 1e6).round() as u32)
    }
}
pub(super) fn run(n: Network, elf: &str) -> Result<()> {
    let moving = env::args().nth(3).as_deref() == Some("moving");
    let (field_mt, output) = match env::args().nth(3).as_deref() {
        Some("magnetic") => (magnetic::TRIAL, "magnetic-arm"),
        Some("shield") => (magnetic::TRIAL, "shield-arm"),
        Some("half-field") => (0.5 * magnetic::TRIAL, "half-field-arm"),
        Some("moving") | None => (0., ""),
        _ => return Err("unknown ARM scenario".into()),
    };
    let magnetic = field_mt > 0.;
    let (h, carrier) = shared(Rack {
        field_mt,
        coupling: if output == "shield-arm" {
            Some(magnetic::shield_matrix()?)
        } else if magnetic {
            Some(magnetic::matrix()?)
        } else {
            None
        },
        net: n,
        moving,
        settle: u64::MAX,
        ..Default::default()
    });
    let hash = circuit_workbench::sha256(elf.as_ref())?;
    let mut m = Machine::from_elf(Board::Rev4, &fs::read(elf)?)?;
    m.attach(carrier);
    let mut audio = 0;
    let mut samples = 0;
    let mut pcm_out = vec![];
    let mut sum = 0.;
    let mut input = 0;
    let mut midi = vec![];
    for ms in 1..=800 {
        if moving && ms == 590 {
            m.receive_serial(&[0x91, 72, 120])?;
        }
        if m.queued_input_frames() < 128 {
            let pcm: Vec<_> = (0..480)
                .map(|_| {
                    input += 1;
                    let x = if moving {
                        0.25 * (std::f32::consts::TAU * 440. * input as f32 / 48014.).sin()
                    } else {
                        0.
                    };
                    [x, x]
                })
                .collect();
            m.input_at_rate(&pcm, 48014)?;
        }
        m.run_until(ms * 1_000_000, 3_000_000)?;
        for [l, r] in m.take_audio() {
            audio += 1;
            pcm_out.push([l, r]);
            if ms > 200 {
                samples += 1;
                sum += f64::from((l + r) * 0.5).powi(2);
            }
        }
        midi.extend(m.take_serial());
        if ms % 25 == 0 {
            eprintln!(
                "{ms} ms, {} scans, {} MIDI bytes",
                h.borrow().frames,
                midi.len()
            );
        }
        if m.read32(0xe000ed28)? != 0 || m.read32(0xe000ed2c)? != 0 {
            return Err("Cortex-M fault".into());
        }
        let t = h.borrow().start;
        if t != 0 && m.time_ns() > t + 548_000_000 {
            break;
        }
    }
    let d = h.borrow();
    let mut report=format!("Virtual Daisy Rev4 proxy, Seed3 harness +60 pF, segmented ARM ELF SHA256 {}\n{} ns virtual, {} scans including {} boot, {} ADC reads, minimum settling {} ns, maximum live frame interval {} ns\n{} audio frames, {} OLED data bytes, J11 edges (ns) {:?}\n",hash,m.time_ns(),d.frames,CALIBRATION_SAMPLES,d.samples,d.settle,d.worst,audio,d.oled.data_bytes,d.edges);
    writeln!(report, "Motion during boot calibration = {moving}")?;
    let rms = (sum / samples as f64).sqrt();
    writeln!(
        report,
        "Stereo mean output RMS {rms:.5} FS, AUX 440 Hz present = {moving}"
    )?;
    assert_eq!(d.config, 10 * clunk::PROFILE.len());
    assert_eq!(d.selected, [0; 2]);
    assert!((0..10).all(|r| d.fired.contains(&r)));
    // Compute nearest motor independently of the embedded lookup table.
    let positions = fs::read_to_string("segmented/case/routes.tsv")?;
    let mut chords = std::collections::BTreeMap::new();
    for r in 0..5 {
        let channels = fs::read_to_string(format!("segmented/row-{}/channels.tsv", r + 1))?;
        for line in channels.lines().skip(1) {
            let key: usize = line.split('\t').nth(3).unwrap().parse()?;
            if !(71..=80).contains(&key) {
                let pos = positions
                    .lines()
                    .skip(1)
                    .find(|s| s.starts_with(&format!("{key}\t")))
                    .unwrap();
                let mut coords = pos.split('\t').skip(3);
                let x = line.split('\t').nth(4).unwrap().parse::<f64>()? - 188.30427;
                let l = coords.next().unwrap().parse::<f64>()?;
                let right = coords.next().unwrap().parse::<f64>()?;
                let z = 2 * r + usize::from((right - x).abs() < (l - x).abs());
                *chords.entry(strike(key) as u64).or_insert(0u16) |= 1 << z;
            }
        }
    }
    assert_eq!(chords.len(), 9);
    let mut observed = vec![];
    let mut start = 0;
    for (&r, pair) in d.fired.iter().zip(d.edges.chunks_exact(2)) {
        if pair[0].0 - start > 10_000_000 {
            observed.push(0u16);
            start = pair[0].0;
        }
        let mask = observed.last_mut().unwrap();
        assert_eq!(*mask & (1 << r), 0, "double click on zone {}", r + 1);
        *mask |= 1 << r;
    }
    assert_eq!(observed, chords.into_values().collect::<Vec<_>>());
    writeln!(
        report,
        "J11 zones (1L=1,1R=2,...,5R=10) {:?}",
        d.fired.iter().map(|r| r + 1).collect::<Vec<_>>()
    )?;
    let peak = |frames: &[[f32; 2]]| {
        frames
            .iter()
            .flatten()
            .map(|x| x.abs())
            .fold(0.0_f32, f32::max)
    };
    let end = peak(&pcm_out[pcm_out.len() - 400..]);
    let loudest = peak(&pcm_out);
    writeln!(report,"Peak {loudest:.5}, last 400 peak {end:.6}, DRV2605L writes {}, SSD1306 64 rows {} lower pixels {}",d.config,d.oled.tall,d.oled.lower_pixels())?;
    assert!(loudest <= 0.401 && end < 0.0002);
    if !moving {
        assert_eq!(peak(&pcm_out[..7000]), 0.0);
    }
    if moving {
        let tone = |hz: f64| {
            let (mut x, mut y) = (0., 0.);
            let frames = &pcm_out[29100..31900];
            for (i, v) in frames.iter().enumerate() {
                let (s, c) = (i as f64 * hz * std::f64::consts::TAU / 48014.).sin_cos();
                x += s * v[0] as f64;
                y += c * v[0] as f64;
            }
            2. * x.hypot(y) / frames.len() as f64
        };
        writeln!(
            report,
            "AUX 440 Hz {:.5} and held DIN C5 {:.5} before rail fault",
            tone(440.),
            tone(523.25)
        )?;
        assert!(tone(440.) > 0.06 && tone(523.25) > 0.025);
    }
    let mut notes = vec![];
    let mut pc = vec![];
    let mut cc = vec![];
    let mut bend = vec![];
    let mut fault_release = Vec::new();
    let mut extra_panic = Vec::new();
    let mut tail = &midi[..];
    while !tail.is_empty() {
        let (t, status) = tail[0];
        let n = tail[1].1;
        let len = if status & 0xf0 == 0xc0 { 2 } else { 3 };
        let v = if len == 2 { 0 } else { tail[2].1 };
        assert!(status >= 128 && n < 128 && v < 128);
        writeln!(
            report,
            "{t} ns   {status:02X} {n:02X}{}",
            if len == 2 {
                String::new()
            } else {
                format!(" {v:02X}")
            }
        )?;
        if (d.start + 264_000_000..d.start + 290_000_000).contains(&t) && n == 123 && v == 0 {
            extra_panic.push(status);
        }
        if t >= d.start + 520_000_000 && n == 123 && v == 0 {
            fault_release.push(status);
        }
        match status & 0xf0 {
            0x90 | 0x80 => {
                assert_eq!(status & 0xf0 == 0x90, v > 0);
                notes.push((status, n));
            }
            0xc0 => pc.push((status, n)),
            0xb0 => cc.push((status, n, v)),
            0xe0 => bend.push(u16::from(n) + 128 * u16::from(v)),
            _ => panic!(),
        }
        tail = &tail[len..];
    }
    if moving {
        assert!(extra_panic.is_empty());
        assert_eq!(fault_release, (0xb0..=0xbf).collect::<Vec<_>>());
    } else {
        assert!(fault_release.is_empty());
        assert_eq!(extra_panic, (0xb0..=0xbf).collect::<Vec<_>>());
    }
    writeln!(
        report,
        "EC11 installed = {}, CC123 channels at push = {}, channels released after rail fault = {}",
        !moving,
        extra_panic.len(),
        fault_release.len()
    )?;
    println!("{report}");
    assert_eq!(d.seen, [0xffffff; 5]);
    assert!(d.start > 0 && audio > 0 && d.oled.data_bytes >= 512);
    assert!(d.settle >= 10_000 && d.worst < 1_100_000);
    assert!(
        d.edges.len() >= 18
            && d.edges
                .chunks_exact(2)
                .all(|e| e[0].1 && !e[1].1 && (1000..50000).contains(&(e[1].0 - e[0].0)))
    );
    let mut expected = vec![];
    for &k in &SWITCH_TO_NOTE[..70] {
        expected.extend([(0x90, k - 24), (0x80, k - 24)])
    }
    for k in DRUM_NOTE {
        expected.extend([(0x99, k), (0x89, k)])
    }
    notes.sort();
    expected.sort();
    assert_eq!(notes, expected);
    for (_, _, id) in POT_MAP {
        assert!(cc.iter().any(|&(s, n, _)| s == 0xb0 && n == id));
    }
    assert!(cc.iter().any(|&(s, n, v)| s == 0xb0 && n == 7 && v > 100));
    for channel in 0..16 {
        assert!(cc.contains(&(0xb0 | channel, 123, 0)));
    }
    let mut programs = vec![(0xc0, 0), (0xc0, 1), (0xc0, 2)];
    if !moving {
        programs.extend([(0xc0, 3), (0xc0, 2)]);
    }
    programs.extend([(0xc0, 2), (0xc9, 0)]);
    assert_eq!(pc, programs);
    assert!(bend.iter().any(|&v| v > 8192) && bend.iter().any(|&v| v < 8192));
    assert!(cc.iter().any(|&(_, n, v)| n == 1 && v > 0));
    assert!(rms > 0.001 && rms <= 0.401);
    assert!(d.oled.tall && d.oled.lower_pixels());
    let first = d.first_adc.unwrap();
    writeln!(report, "First ADC read {first} ns after reset")?;
    assert!(
        first > 10_180_000,
        "scan starts before U32 maximum soft start interval"
    );
    if magnetic {
        assert!(d.peak_pickup > 0.);
        if output == "shield-arm" {
            writeln!(report,"Trial shield, 0.051 mm cup and plate, effective relative permeability 1000, 0.025 mm joint, {:.0}% field bypass",magnetic::BYPASS*100.)?;
        }
        writeln!(
            report,
            "Closed loop, assumed {} mT at 10 mm, peak injected {:.4} mV, {} paired notes",
            field_mt,
            1000. * d.peak_pickup,
            notes.len() / 2
        )?;
        fs::write(format!("segmented/controller/{output}.txt"), report)?;
        return Ok(());
    }
    save_audio(&pcm_out, moving)?;
    fs::write(
        if moving {
            "segmented/moving.txt"
        } else {
            "segmented/arm.txt"
        },
        report,
    )?;
    Ok(())
}
// Ten-key groups, starting with two inputs from each strip.
pub(super) fn strike(k: usize) -> f64 {
    match k {
        71..=73 => 290.,
        76 => 318.,
        77..=80 => 344. + (k - 77) as f64 * 23.,
        74 => 442.,
        75 => 490.,
        _ => {
            const FIRST: [usize; 10] = [1, 15, 30, 44, 59, 81, 85, 89, 93, 97];
            if FIRST.contains(&k) {
                return 30.;
            }
            let before =
                k - 1 - usize::from(k > 80) * 10 - FIRST.iter().filter(|&&x| x < k).count();
            58. + 28. * (before / 10) as f64
        }
    }
}

fn save_audio(frames: &[[f32; 2]], moving: bool) -> Result<()> {
    let bytes = frames.len() as u32 * 4;
    let mut wav = b"RIFF".to_vec();
    wav.extend((bytes + 36).to_le_bytes());
    wav.extend(b"WAVEfmt ");
    wav.extend(16u32.to_le_bytes());
    wav.extend([1, 0, 2, 0]);
    wav.extend(48014u32.to_le_bytes());
    wav.extend((48014u32 * 4).to_le_bytes());
    wav.extend([4, 0, 16, 0]);
    wav.extend(b"data");
    wav.extend(bytes.to_le_bytes());
    for v in frames.iter().flatten() {
        wav.extend(((v * 32767.).round() as i16).to_le_bytes());
    }
    fs::write(
        if moving {
            "segmented/moving.wav"
        } else {
            "segmented/standalone.wav"
        },
        wav,
    )?;
    Ok(())
}
