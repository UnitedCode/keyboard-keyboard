//! Validate transition order and convert the actual virtual UART traces to format 0 MIDI.
//! 1000 ticks per beat at 120 bpm gives 0.5 ms resolution.
use std::{collections::BTreeMap, fmt::Write, fs};

fn delta(ticks: u64, track: &mut Vec<u8>) {
    assert!(ticks < 1 << 28);
    if ticks >= 128 {
        delta(ticks >> 7, track);
        *track.last_mut().unwrap() |= 0x80;
    }
    track.push((ticks & 127) as u8);
}

fn uart(line: &str) -> Option<(u64, Vec<u8>)> {
    // The duration summary also starts with a nanosecond count.
    let (timestamp, data) = line.split_once(" ns   ")?;
    let bytes = data
        .split_whitespace()
        .map(|hex| u8::from_str_radix(hex, 16).unwrap())
        .collect();
    Some((timestamp.parse().unwrap(), bytes))
}

fn convert(name: &str) -> String {
    let trace = fs::read_to_string(format!("segmented/{name}.txt")).unwrap();
    let mut track = vec![0, 0xff, 0x51, 3, 7, 0xa1, 0x20];
    let mut tick = 0;
    let mut time = 0;
    let mut active = BTreeMap::new();
    let mut spans = Vec::new();
    let mut chord = Vec::new();
    let mut melodic = 0;
    let mut drums = 0;
    let mut out = String::new();
    for (ns, bytes) in trace.lines().filter_map(uart) {
        let kind = bytes[0] & 0xf0;
        let channel = 1 + (bytes[0] & 15);
        assert!(ns >= time && bytes.len() == if kind == 0xc0 { 2 } else { 3 });
        assert!(bytes[1..].iter().all(|x| *x < 128));
        let next = (ns + 250_000) / 500_000;
        delta(next - tick, &mut track);
        tick = next;
        time = ns;
        track.extend(&bytes);
        let key = (channel, bytes[1]);
        match kind {
            0x90 => {
                assert!(bytes[2] > 0);
                assert!(
                    active.insert(key, (ns, bytes[2])).is_none(),
                    "overlapping note {key:?}"
                );
                if channel == 10 {
                    drums += 1;
                } else {
                    assert_eq!(channel, 1);
                    melodic += 1;
                }
                chord.push(ns);
                if chord.len() == 10 {
                    spans.push(ns - chord[0]);
                    chord.clear();
                }
            }
            0x80 => {
                let (start, velocity) = active.remove(&key).expect("release without attack");
                assert!(ns > start);
                writeln!(
                    out,
                    "{name}\t{channel}\t{}\t{velocity}\t{start}\t{ns}\t{:.3}",
                    bytes[1],
                    (ns - start) as f64 / 1e6
                )
                .unwrap();
            }
            0xb0 | 0xc0 | 0xe0 => {}
            _ => panic!("unexpected status"),
        }
    }
    assert_eq!((melodic, drums, spans.len()), (70, 20, 9));
    assert!(active.is_empty());
    println!(
        "{name}: nine groups, maximum first-to-last Note On spread {:.3} ms",
        *spans.iter().max().unwrap() as f64 / 1e6
    );
    track.extend([0, 0xff, 0x2f, 0]);
    let mut file = b"MThd\0\0\0\x06\0\0\0\x01\x03\xe8MTrk".to_vec();
    file.extend((track.len() as u32).to_be_bytes());
    file.extend(track);
    fs::write(format!("segmented/{name}.mid"), file).unwrap();
    out
}

fn compare_field(a: &str, b: &str, path: &str) {
    assert_eq!(a.lines().next(), b.lines().next());
    let notes = |trace: &str| {
        let mut events = BTreeMap::new();
        let mut active = BTreeMap::new();
        let mut occurrences = BTreeMap::new();
        for (t, msg) in trace.lines().filter_map(uart) {
            let id = ((msg[0] & 15) + 1, msg[1]);
            match msg[0] & 0xf0 {
                0x90 => {
                    assert!(msg[2] > 0 && active.insert(id, (t, msg[2])).is_none());
                }
                0x80 => {
                    let (start, v) = active.remove(&id).unwrap();
                    let i = occurrences.entry(id).or_insert(0);
                    *i += 1;
                    assert!(t > start);
                    events.insert((id, *i), (start, t, v));
                }
                _ => (),
            }
        }
        assert!(active.is_empty());
        assert_eq!(events.len(), 90);
        events
    };
    let mut other = notes(b);
    let mut out = String::from(
        "channel\tpitch\toccurrence\ton_shift_ns\toff_shift_ns\tvelocity_control\tvelocity_field\n",
    );
    for (((channel, key), i), (start, end, v)) in notes(a) {
        let (on, off, vel) = other.remove(&((channel, key), i)).unwrap();
        writeln!(
            out,
            "{channel}\t{key}\t{i}\t{}\t{}\t{v}\t{vel}",
            on as i64 - start as i64,
            off as i64 - end as i64
        )
        .unwrap();
    }
    assert!(other.is_empty());
    fs::write(path, out).unwrap();
}

fn main() {
    let a = fs::read_to_string("segmented/arm.txt").unwrap();
    compare_field(
        &a,
        &fs::read_to_string("segmented/controller/magnetic-arm.txt").unwrap(),
        "segmented/controller/note-deltas.tsv",
    );
    compare_field(
        &a,
        &fs::read_to_string("segmented/controller/half-field-arm.txt").unwrap(),
        "segmented/controller/half-field-deltas.tsv",
    );
    let b = fs::read_to_string("segmented/moving.txt").unwrap();
    assert_eq!(
        a.lines().next(),
        b.lines().next(),
        "trials must use the same binary"
    );
    assert!(a.contains(
        "EC11 installed = true, CC123 channels at push = 16, channels released after rail fault = 0"
    ));
    assert!(b.contains("EC11 installed = false, CC123 channels at push = 0, channels released after rail fault = 16"));
    let mut out = String::from("trial\tchannel\tpitch\tvelocity\ton_ns\toff_ns\tduration_ms\n");
    for name in ["arm", "moving"] {
        out += &convert(name);
    }
    fs::write("segmented/notes.tsv", out).unwrap();
}
#[test]
fn trace_header_is_not_an_event() {
    assert_eq!(uart("709000001 ns virtual, 613 scans"), None);
    assert_eq!(uart("First ADC read 101500000 ns after reset"), None);
    assert_eq!(
        uart("521885155 ns   C0 03"),
        Some((521885155, vec![0xc0, 3]))
    );
}

#[test]
fn exported_events_match_uart() {
    for trial in ["arm", "moving"] {
        let trace = fs::read_to_string(format!("segmented/{trial}.txt")).unwrap();
        let smf = fs::read(format!("segmented/{trial}.mid")).unwrap();
        assert_eq!(&smf[..18], b"MThd\0\0\0\x06\0\0\0\x01\x03\xe8MTrk");
        assert_eq!(
            u32::from_be_bytes(smf[18..22].try_into().unwrap()) as usize,
            smf.len() - 22
        );
        assert_eq!(&smf[22..29], &[0, 0xff, 0x51, 3, 7, 0xa1, 0x20]);
        let mut track = &smf[29..];
        let mut ticks = 0u64;
        for line in trace.lines().filter(|l| l.contains(" ns   ")) {
            let mut elapsed = 0u64;
            loop {
                let b = track[0];
                track = &track[1..];
                elapsed = elapsed * 128 + u64::from(b & 127);
                if b < 128 {
                    break;
                }
            }
            ticks += elapsed;
            let mut fields = line.split_whitespace();
            let ns: u64 = fields.next().unwrap().parse().unwrap();
            assert!(ns.abs_diff(ticks * 500_000) <= 250_000);
            assert_eq!(fields.next(), Some("ns"));
            let len = if track[0] & 0xf0 == 0xc0 { 2 } else { 3 };
            assert!(fields.eq(track[..len].iter().map(|b| format!("{b:02X}"))));
            track = &track[len..];
        }
        assert_eq!(track, &[0, 0xff, 0x2f, 0]);
    }
}

#[test]
fn variable_time() {
    for (ticks, expected) in [
        (0, vec![0]),
        (127, vec![127]),
        (128, vec![0x81, 0]),
        (16384, vec![0x81, 0x80, 0]),
    ] {
        let mut actual = Vec::new();
        delta(ticks, &mut actual);
        assert_eq!(actual, expected);
    }
}
