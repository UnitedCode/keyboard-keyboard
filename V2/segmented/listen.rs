//! Host play-through of the exact synthesizer and both MIDI codecs in the V2 firmware.
#[path = "firmware/src/engine.rs"]
mod engine;
#[path = "firmware/src/wire.rs"]
#[allow(dead_code)]
mod wire;
use engine::{Engine, Event, Parser, DIN, PANEL, USB};

fn play(s: &mut Engine, n: usize) -> Vec<f32> {
    let mut b = [0; 128];
    let mut out = Vec::with_capacity(128 * n);
    for _ in 0..n {
        s.render(&mut b);
        out.extend(b.iter().map(|&v| engine::mix(v, 0., 0.).0));
    }
    out
}
fn packet(e: Event, ump: bool) -> Event {
    let (buf, n) = wire::encode(e, ump);
    let mut d = wire::Decoder::default();
    buf[..n]
        .chunks_exact(4)
        .find_map(|a| d.word(a.try_into().unwrap(), ump))
        .unwrap()
}
fn main() {
    assert_eq!(wire::GTB.len(), 18);
    let mut s = Engine::new();
    let mut audio = vec![];
    let mut din = Parser::default();
    let mut midi = |engine: &mut Engine, b: u8| {
        if let Some(e) = din.feed(b) {
            engine.event(DIN, e)
        }
    };
    // Panel arpeggio, USB chords and DIN bass. Eight short beats at 125 BPM.
    for (beat, (bass, notes)) in [
        (36, [60, 64, 67, 71]),
        (33, [57, 60, 64, 67]),
        (29, [57, 60, 64, 69]),
        (31, [55, 59, 62, 67]),
    ]
    .into_iter()
    .cycle()
    .take(8)
    .enumerate()
    {
        s.event(PANEL, Event(0xc0, if beat < 4 { 0 } else { 2 }, 0));
        for b in [0x92, bass, 100] {
            midi(&mut s, b)
        }
        for n in notes {
            s.event(USB, packet(Event(0x91, n, 45), true));
        }
        for (i, n) in notes.into_iter().enumerate() {
            if i % 2 == 0 {
                s.event(PANEL, Event(0x99, if i == 0 { 36 } else { 40 }, 92));
            }
            s.event(PANEL, Event(0x90, n + 12, if i == 0 { 108 } else { 86 }));
            audio.extend(play(&mut s, 36));
            s.event(PANEL, Event(0x80, n + 12, 0));
            audio.extend(play(&mut s, 9));
        }
        for b in [bass, 0] {
            midi(&mut s, b)
        }
        for n in notes {
            s.event(USB, packet(Event(0x81, n, 0), true));
        }
    }
    audio.extend(play(&mut s, 40));
    s.silence();
    assert!(audio.iter().all(|x| x.abs() <= 0.4));
    let size = audio.len() as u32 * 2;
    let mut wav = b"RIFF".to_vec();
    wav.extend((size + 36).to_le_bytes());
    wav.extend(b"WAVEfmt ");
    wav.extend(16u32.to_le_bytes());
    wav.extend([1, 0, 1, 0]);
    wav.extend(48014u32.to_le_bytes());
    wav.extend(96028u32.to_le_bytes());
    wav.extend([2, 0, 16, 0]);
    wav.extend(b"data");
    wav.extend(size.to_le_bytes());
    for v in audio {
        wav.extend(((v * 32767.).round() as i16).to_le_bytes());
    }
    std::fs::write("listen.wav", wav).unwrap();
}
#[test]
fn usb_roundtrip() {
    assert_eq!(wire::GTB[3] as usize, wire::GTB.len());
    for ch in 0..16 {
        for v in 0..128 {
            for e in [
                Event(0x80 | ch, 60, v),
                Event(0x90 | ch, 62, v.max(1)),
                Event(0xb0 | ch, 7, v),
                Event(0xc0 | ch, v, 0),
            ] {
                for format in [false, true] {
                    assert_eq!(packet(e, format), e);
                }
            }
        }
    }
    for bend in 0..16384 {
        let e = Event(0xe0, (bend & 127) as u8, (bend >> 7) as u8);
        assert_eq!(packet(e, true), e)
    }
    assert_eq!(
        wire::encode(Event(0x90, 60, 127), true).0,
        [0, 60, 144, 64, 0, 0, 255, 255]
    );
    assert_eq!(
        wire::encode(Event(0xe0, 0, 64), true).0,
        [0, 0, 224, 64, 0, 0, 0, 128]
    );
}
#[test]
fn ignore_unrelated_groups_and_data() {
    let mut d = wire::Decoder::default();
    for w in [
        [0, 0, 0, 0x50],
        [1, 2, 3, 0x20],
        [0, 60, 144, 64],
        [0, 0, 255, 255],
        [0, 60, 144, 65],
        [0, 0, 255, 255],
    ] {
        assert_eq!(d.word(w, true), None)
    }
    assert_eq!(d.word([100, 60, 144, 32], true), Some(Event(144, 60, 100)));
}
#[test]
fn din() {
    let mut p = Parser::default();
    let e: Vec<_> = [
        0x90, 60, 0xf8, 76, 64, 90, 0xf0, 72, 85, 0xf7, 66, 8, 0xc2, 4, 2,
    ]
    .into_iter()
    .filter_map(|v| p.feed(v))
    .collect();
    assert_eq!(
        e,
        [
            Event(144, 60, 76),
            Event(144, 64, 90),
            Event(194, 4, 0),
            Event(194, 2, 0)
        ]
    );
}
#[cfg(test)]
fn rms(a: &[f32]) -> f32 {
    (a.iter().map(|x| x * x).sum::<f32>() / a.len() as f32).sqrt()
}
#[test]
fn tuning_and_release() {
    let mut s = Engine::new();
    s.event(PANEL, Event(144, 69, 100));
    let a = play(&mut s, 375);
    let cycles = a.windows(2).filter(|p| p[0] < 0. && p[1] >= 0.).count();
    assert!((439..=441).contains(&cycles));
    assert!(rms(&a) > 0.03);
    s.event(PANEL, Event(128, 69, 0));
    play(&mut s, 24);
    assert_eq!(rms(&play(&mut s, 1)), 0.);
}
#[test]
fn sustain_sources_and_panic() {
    let mut s = Engine::new();
    for src in [DIN, USB, PANEL] {
        s.event(src, Event(144, 60, 100));
    }
    s.event(DIN, Event(176, 64, 127));
    s.event(DIN, Event(144, 60, 0));
    s.event(PANEL, Event(176, 123, 0));
    s.event(USB, Event(255, 0, 0));
    assert!(rms(&play(&mut s, 30)) > 0.02);
    s.event(DIN, Event(176, 64, 0));
    play(&mut s, 20);
    assert_eq!(rms(&play(&mut s, 1)), 0.);
    for n in 0..128 {
        s.event(PANEL, Event(144, n, 127));
    }
    assert!(play(&mut s, 20).iter().all(|v| v.abs() <= 0.40));
    s.silence();
    assert_eq!(rms(&play(&mut s, 1)), 0.);
}
#[test]
fn stereo() {
    assert_eq!(engine::mix(0, 1., -1.), (0.35, -0.35))
}
