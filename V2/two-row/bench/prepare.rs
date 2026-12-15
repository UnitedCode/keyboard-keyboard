//! Regenerate blank inspection sheets and a 1:1 fit template from the two routed strips.
use std::{collections::BTreeMap, fmt::Write, fs};
fn xy(s: &str, tag: &str) -> (f64, f64) {
    let mut v = s
        .split_once(tag)
        .unwrap()
        .1
        .split(')')
        .next()
        .unwrap()
        .split_whitespace();
    (
        v.next().unwrap().parse().unwrap(),
        v.next().unwrap().parse().unwrap(),
    )
}
fn property<'a>(s: &'a str, k: &str) -> &'a str {
    s.split_once(k).unwrap().1.split('"').next().unwrap()
}
fn main() {
    let mut svg = String::from(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="594mm" height="420mm" viewBox="0 0 594 420">
<title>V2 physical dry fit at 1:1 on A2 landscape</title>
<style>text{font:3.5px Arial,sans-serif;fill:#163247}.title{font-weight:bold;font-size:7px}.id{font-size:2.4px;text-anchor:middle}</style>
<text x="65" y="32" class="title">Keyboard Keyboard    /    V2 two-row dry fit</text>
<text x="65" y="43">Top view   •   Rear edge up   •   Print actual size on A2 landscape or tile at 100%   •   Check both rulers before cutting</text>
<path d="M65 57v6M65 60h100M165 57v6M530 80h6M533 80v100M530 180h6" fill="none" stroke="#173644" stroke-width=".2"/>
<text x="108" y="56">100 mm</text><text x="538" y="130">100 mm</text>
<text x="65" y="81">Row 2     /     22 keys</text><text x="65" y="136">Row 3     /     18 keys</text>
<text x="65" y="195">Solid perimeter = cut line. Circles = drilled holes. Crosses = switch centers. Dashed boxes = approximate underside socket areas.</text>
<text x="65" y="205">Templates are separated for cutting. Install at 20.5505 mm developed center pitch on independent tangent seats, 4.3267° apart.</text>
<text x="65" y="215">Fit study only. Do not use to drill the steel or fabricate copper.</text>
"##,
    );
    let mut log = String::from(
        "row\tkey\tseed_adc\tselect\tcondition\trest_counts\tbottom_counts\tpeak_idle_shift_counts\tpresses\treleases\tfalse_events\tstuck_events\tresult\n",
    );
    let mut bom = String::from("row\tvalue\tfootprint\tquantity\treferences\n");
    for row in [2, 3] {
        let board = fs::read_to_string(format!("../row-{row}/row-{row}.kicad_pcb")).unwrap();
        let table = fs::read_to_string(format!("../row-{row}/channels.tsv")).unwrap();
        let rect = board.split_once("\n\t(gr_rect").unwrap().1;
        let (x0, y0) = xy(rect, "(start ");
        let (x1, y1) = xy(rect, "(end ");
        let top = if row == 2 { 90. } else { 145. };
        let mut groups = BTreeMap::<_, Vec<_>>::new();
        assert!((x1 - x0 - 447.04).abs() < 1e-6 && (y1 - y0 - 19.2).abs() < 1e-6);
        writeln!(svg,r##"<rect x="65" y="{top}" width="447.04" height="19.2" fill="none" stroke="#172d3a" stroke-width=".15"/>"##).unwrap();
        let mut holes = 0;
        let mut keys = 0;
        for f in board.split("\n\t(footprint \"").skip(1) {
            let r = property(f, "(property \"Reference\" \"");
            let val = property(f, "(property \"Value\" \"");
            let foot = f.split('"').next().unwrap();
            let (u, v) = xy(f, "(at ");
            let (x, y) = (65. + u - x0, top + v - y0);
            if r.starts_with("MX") || foot.starts_with("MountingHole:") {
                for pad in f.split("(pad \"\" np_thru_hole circle").skip(1) {
                    let (dx, dy) = xy(pad, "(at ");
                    let radius: f64 = property(pad, "(drill ")
                        .split(')')
                        .next()
                        .unwrap()
                        .parse::<f64>()
                        .unwrap()
                        / 2.;
                    writeln!(svg,r##"<circle cx="{:.5}" cy="{:.5}" r="{radius}" fill="none" stroke="#173644" stroke-width=".15"/>"##,x+dx,y+dy).unwrap();
                    holes += 1;
                }
                if let Some(k) = r.strip_prefix("MX") {
                    keys += 1;
                    writeln!(svg,r##"<path d="M{x:.5} {y:.5}m-2 0h4m-2 -2v4" stroke="#007668" stroke-width=".2"/><text x="{x:.5}" y="{:.5}" class="id">{k}</text>"##,y+6.).unwrap();
                }
            } else {
                assert!(f.contains("(layer \"B.Cu\")"));
                groups.entry((val, foot)).or_default().push(r);
                if r == "J1" {
                    writeln!(svg,r##"<rect x="{:.5}" y="{:.5}" width="11.6" height="7.4" fill="none" stroke="#953c19" stroke-dasharray="1 1" stroke-width=".2"/>"##,x-5.8,y-4.6).unwrap()
                }
            }
        }
        assert_eq!((keys, holes), if row == 2 { (22, 46) } else { (18, 44) });
        assert_eq!(groups.values().map(Vec::len).sum::<usize>(), 3 * keys + 7);
        for ((v, f), mut refs) in groups {
            refs.sort();
            writeln!(bom, "{row}\t{v}\t{f}\t{}\t{}", refs.len(), refs.join(" ")).unwrap()
        }
        for line in table.lines().skip(1) {
            let col: Vec<_> = line.split('\t').collect();
            let adc = col[1].parse::<usize>().unwrap() + 3 * (row - 2);
            for mode in ["absent", "installed_off", "remote_drive", "mounted_drive"] {
                writeln!(
                    log,
                    "{row}\t{}\tA{adc}\t{}\t{mode}\t-\t-\t-\t-\t-\t-\t-\tUNTESTED",
                    col[3], col[2]
                )
                .unwrap();
            }
        }
    }
    assert_eq!(log.lines().count(), 161);
    fs::write("fit.svg", svg + "</svg>\n").unwrap();
    fs::write("components.tsv", bom).unwrap();
    fs::write("key-log.tsv", log).unwrap();
    exercise();
}

// Four bars at 120 BPM, 96 ticks per quarter. One group per onset.
// With these durations all MIDI delta times fit in a single byte.
fn exercise() {
    let mut track = vec![0, 0xff, 0x51, 3, 7, 0xa1, 0x20];
    let mut score = String::from("onset_ms\tduration_ms\the_key\tmidi_note\tvelocity\n");
    let mut tick = 0u32;
    let mut rest = 0;
    let mut group = |keys: &[u8], velocity: u8, step: u8| {
        let gate = step / 4 * 3;
        let notes: Vec<_> = keys
            .iter()
            .map(|&key| match key {
                15..=29 => 71 + 2 * (key - 15),
                30..=43 => 66 + 2 * (key - 30),
                _ => panic!("outside the two melody rows"),
            })
            .collect();
        for (&key, &note) in keys.iter().zip(&notes) {
            writeln!(
                score,
                "{}\t{:.1}\t{key}\t{note}\t{velocity}",
                tick * 500 / 96,
                f64::from(gate) * 500. / 96.
            )
            .unwrap();
            track.extend([rest, 0x90, note, velocity]);
            rest = 0;
        }
        rest = gate;
        for note in notes {
            track.extend([rest, 0x80, note, 0]);
            rest = 0;
        }
        rest = step - gate;
        tick += u32::from(step);
    };
    for key in [33, 34, 35, 18, 19, 18, 35, 34] {
        group(&[key], 80, 48);
    }
    for velocity in [40, 100, 40, 100, 40, 100, 40, 100] {
        group(&[33], velocity, 48);
    }
    for keys in [[33, 35, 19], [34, 18, 20], [15, 34, 19], [33, 35, 19]] {
        group(&keys, 80, 96);
    }
    for key in [19, 19, 35, 35, 34, 34, 33, 33] {
        group(&[key], 80, 48);
    }
    assert_eq!(tick, 1536);
    assert_eq!(score.lines().count(), 37);
    track.extend([rest, 0xff, 0x2f, 0]);
    let mut midi = b"MThd\0\0\0\x06\0\0\0\x01\0\x60MTrk".to_vec();
    midi.extend((track.len() as u32).to_be_bytes());
    midi.extend(track);
    fs::write("exercise.mid", midi).unwrap();
    fs::write("exercise.tsv", score).unwrap();
}

#[test]
fn reference_track_matches_score_and_releases_every_note() {
    let midi = include_bytes!("exercise.mid");
    assert_eq!(&midi[..18], b"MThd\0\0\0\x06\0\0\0\x01\0\x60MTrk");
    assert_eq!(
        u32::from_be_bytes(midi[18..22].try_into().unwrap()) as usize,
        midi.len() - 22
    );
    assert_eq!(&midi[22..29], &[0, 255, 81, 3, 7, 161, 32]);
    let mut score = include_str!("exercise.tsv").lines().skip(1);
    let mut releases = BTreeMap::new();
    let mut ticks = 0u32;
    let events = &midi[29..];
    assert_eq!(events.len(), (36 * 2 + 1) * 4);
    for e in events.chunks_exact(4) {
        assert!(e[0] < 128 && e[2] < 128 && e[3] < 128);
        ticks += u32::from(e[0]);
        let ms = f64::from(ticks) * 500. / 96.;
        match e[1] {
            144 => {
                let fields: Vec<f64> = score
                    .next()
                    .unwrap()
                    .split('\t')
                    .map(|s| s.parse().unwrap())
                    .collect();
                assert_eq!(
                    (ms, f64::from(e[2]), f64::from(e[3])),
                    (fields[0], fields[3], fields[4])
                );
                assert!(releases.insert(e[2], ms + fields[1]).is_none());
            }
            128 => assert_eq!(releases.remove(&e[2]), Some(ms)),
            255 => assert_eq!((e, ms), (&[12, 255, 47, 0][..], 8000.)),
            _ => panic!(),
        }
    }
    assert!(score.next().is_none() && releases.is_empty());
    assert_eq!(ticks, 1536);
}

#[test]
fn each_key_has_one_log_entry_per_condition() {
    let mut entries = BTreeMap::new();
    for line in include_str!("key-log.tsv").lines().skip(1) {
        let cols: Vec<_> = line.split('\t').collect();
        assert_eq!(cols.len(), 13);
        assert_eq!(cols[12], "UNTESTED");
        assert!(
            entries
                .insert((cols[1], cols[4]), (cols[0], cols[2], cols[3]))
                .is_none()
        );
    }
    for (offset, table) in [
        (0, include_str!("../row-2/channels.tsv")),
        (3, include_str!("../row-3/channels.tsv")),
    ] {
        for line in table.lines().skip(1) {
            let c: Vec<_> = line.split('\t').collect();
            let adc = format!("A{}", offset + c[1].parse::<usize>().unwrap());
            for mode in ["absent", "installed_off", "remote_drive", "mounted_drive"] {
                assert_eq!(
                    entries.remove(&(c[3], mode)),
                    Some((c[0], adc.as_str(), c[2]))
                );
            }
        }
    }
    assert!(entries.is_empty());
}
