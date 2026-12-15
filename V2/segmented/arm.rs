use super::*;
use circuit_workbench::{carrier::shared, electrical::adc_index, oled::Oled};
use virtual_daisy::{
    board::Board,
    machine::{Carrier, Error, Machine},
};
#[derive(Default)]
struct Rack {
    net: Network,
    oled: Oled,
    start: u64,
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
        if self.trigger != high {
            self.edges.push((t, high));
            self.trigger = high;
        }
        [(0, 0); 11]
    }
    fn i2c_write(&mut self, b: u8, a: u8, bytes: &[u8]) -> std::result::Result<(), Error> {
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
            1.02 - 0.785714 * age.min(18. - age).clamp(0., 6.) / 6.
        });
        Ok((v * 1e6).round() as u32)
    }
}
pub(super) fn run(n: Network, elf: &str) -> Result<()> {
    let moving = env::args().nth(3).as_deref() == Some("moving");
    let (h, carrier) = shared(Rack {
        net: n,
        moving,
        settle: u64::MAX,
        ..Default::default()
    });
    let mut m = Machine::from_elf(Board::Rev4, &fs::read(elf)?)?;
    m.attach(carrier);
    let mut audio = 0;
    let mut samples = 0;
    let mut sum = 0.;
    let mut input = 0;
    let mut midi = vec![];
    for ms in 1..=800 {
        if m.queued_input_frames() < 128 {
            let pcm: Vec<_> = (0..480)
                .map(|_| {
                    input += 1;
                    let x = 0.25 * (std::f32::consts::TAU * 440. * input as f32 / 48014.).sin();
                    [x, x]
                })
                .collect();
            m.input_at_rate(&pcm, 48014)?;
        }
        m.run_until(ms * 1_000_000, 3_000_000)?;
        for [l, r] in m.take_audio() {
            audio += 1;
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
    let mut report=format!("Virtual Daisy Rev4, segmented ARM ELF SHA256 {}\n{} ns virtual, {} scans including {} boot, {} ADC reads, minimum settling {} ns, maximum live frame interval {} ns\n{} audio frames, {} OLED data bytes, J11 edges (ns) {:?}\n",circuit_workbench::sha256(elf.as_ref())?,m.time_ns(),d.frames,CALIBRATION_SAMPLES,d.samples,d.settle,d.worst,audio,d.oled.data_bytes,d.edges);
    writeln!(report, "Motion during boot calibration = {moving}")?;
    let rms = (sum / samples as f64).sqrt();
    writeln!(
        report,
        "Stereo mean output RMS {rms:.5} FS (440 Hz input, peak 0.25 FS)"
    )?;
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
                .all(|e| e[0].1 && !e[1].1 && (900000..1100000).contains(&(e[1].0 - e[0].0)))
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
    assert!((0.15..0.20).contains(&rms));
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
fn strike(k: usize) -> f64 {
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
