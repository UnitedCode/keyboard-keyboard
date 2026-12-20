//! Geometry only. DRC establishes continuity, the XML bench checks pin identities.
use super::{groups, nums, quoted, sub};
use std::{collections::BTreeMap, fmt::Write, fs};

pub fn audit(board: &str) {
    let mut ids = BTreeMap::new();
    let mut paths = BTreeMap::new();
    let mut trunk = 0.;
    for f in groups(board) {
        if f.starts_with("(net ") {
            ids.insert(nums(f)[0] as usize, quoted(f));
        }
    }
    for f in groups(board) {
        if !f.starts_with("(segment") && !f.starts_with("(via") {
            continue;
        }
        let name = ids[&(nums(sub(f, "net "))[0] as usize)];
        if !matches!(
            name,
            "ROW0"
                | "ROW1"
                | "ROW2"
                | "SEL0"
                | "SCL"
                | "SDA"
                | "HAPTIC_TRIG"
                | "H_SIDE_N"
                | "HAP_BAT"
        ) && !(name.starts_with('H') && name.as_bytes().get(1).is_some_and(u8::is_ascii_digit))
        {
            continue;
        }
        let path = paths.entry(name).or_insert((0., 0., 0));
        if f.starts_with("(via") {
            path.2 += 1;
            continue;
        }
        let a = nums(sub(f, "start "));
        let b = nums(sub(f, "end "));
        let length = (a[0] - b[0]).hypot(a[1] - b[1]);
        let w = nums(sub(f, "width "))[0];
        assert!(w >= 0.2);
        if name == "HAP_BAT" && w >= 0.9 {
            trunk += length;
        }
        path.0 += length;
        path.1 += length / w;
    }
    assert!(trunk > 220.);
    for row in 1..=5 {
        for side in ["L", "R"] {
            for branch in ["P", "M", "REG", "SD", "SC", "T"] {
                let (length, _, _) = paths[format!("H{row}{side}_{branch}").as_str()];
                assert!(length > 0.);
                if matches!(branch, "P" | "M" | "REG") {
                    assert!(length < 15., "{row}{side} {branch} length {length}");
                }
            }
        }
    }
    let mut out = String::from("net\tsummed_trace_mm\tsquares\tvias\n");
    for (name, (length, squares, vias)) in paths {
        writeln!(out, "{name}\t{length:.3}\t{squares:.2}\t{vias}").unwrap();
    }
    fs::write("segmented/controller/copper.tsv", out).unwrap();
}
