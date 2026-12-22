//! Audit the exact KiCad scratch population, including footprints with no STEP body.
#[path = "../review/layout.rs"]
#[allow(dead_code)]
mod layout;
use std::{collections::BTreeMap, env, fmt::Write, fs, path::Path};

fn quoted<'a>(record: &'a str, tag: &str) -> &'a str {
    record.split_once(tag).unwrap().1.split('"').next().unwrap()
}
/// Cross-check the thermal drills against the cylinders on the exported carrier.
fn thermal_vias(pcb: &str, step: &str) {
    let mut holes = vec![];
    let mut lines = step.lines();
    while let Some(line) = lines.next() {
        if line.ends_with(",0.15);") && line.contains("CYLINDRICAL_SURFACE(") {
            let axis = lines.next().unwrap();
            let point = lines.next().unwrap();
            if !axis.contains("AXIS2_PLACEMENT_3D") {
                continue;
            }
            let Some((_, coords)) = point.split_once("CARTESIAN_POINT('',(") else {
                continue;
            };
            let mut nums = coords
                .split(',')
                .take(2)
                .filter_map(|v| v.parse::<f64>().ok());
            if let (Some(x), Some(y)) = (nums.next(), nums.next()) {
                holes.push([x, -y]);
            }
        }
    }
    let mut checked = 0;
    for via in layout::records(pcb, "(via(").filter(|s| s.contains("a76f836e-a556-4936-8ce0-")) {
        let [x, y] = layout::xy(via, "(at ");
        assert!(
            via.contains("(drill 0.3)") && holes.iter().any(|[a, b]| (x - a).hypot(y - b) < 0.0001),
            "missing thermal drill at {x},{y}"
        );
        checked += 1;
    }
    assert_eq!(checked, 12);
}
fn main() {
    let args: Vec<_> = env::args().collect();
    let tmp = Path::new(&args[1]);
    let mut out = "pcb\treference\tvalue\tgeometry\tfile\n".to_owned();
    let mut count = BTreeMap::new();
    for board in [
        "row-1",
        "row-2",
        "row-3",
        "row-4",
        "row-5",
        "controller",
        "sidecar",
    ] {
        let log = fs::read_to_string(tmp.join(format!("{board}.report"))).unwrap();
        let mut loaded: Vec<_> = log
            .lines()
            .filter_map(|l| l.strip_prefix("Adding component ")?.strip_suffix('.'))
            .collect();
        let pcb = fs::read_to_string(tmp.join(format!("{board}.kicad_pcb"))).unwrap();
        if board == "sidecar" {
            thermal_vias(
                &pcb,
                &fs::read_to_string(Path::new(&args[2]).join("Parts/sidecar.step")).unwrap(),
            );
        }
        for foot in layout::records(&pcb, "(footprint \"") {
            let label = quoted(foot, "\"Reference\" \"");
            let value = quoted(foot, "\"Value\" \"");
            let files: Vec<_> = layout::records(foot, "(model ")
                .map(|m| quoted(m, "(model \"").rsplit('/').next().unwrap())
                .collect();
            let mut row = |src: &str, f: &str| {
                *count.entry(src.to_owned()).or_insert(0usize) += 1;
                writeln!(out, "{board}\t{label}\t{value}\t{src}\t{f}").unwrap();
            };
            if foot.contains(" dnp)") {
                row("DNP", "");
                continue;
            }
            if files.is_empty() {
                assert!(
                    label.starts_with(['H', 'J', 'W']),
                    "Missing body {board}/{label}"
                );
                row(
                    if label.starts_with('J') {
                        "termination only"
                    } else {
                        "hole"
                    },
                    "",
                );
            }
            for f in files {
                let i = loaded
                    .iter()
                    .position(|&s| s == label)
                    .unwrap_or_else(|| panic!("Missing from KiCad export {board}/{label}"));
                loaded.swap_remove(i);
                let source = match f {
                    "ES_Daisy_Seed3_Rev5.step" | "EC11E-05SW.STEP" => "manufacturer",
                    "A1-posts.step" => "debug header dimensions",
                    "PJ320E.step" => "project jack",
                    "SIU0008A.step" | "pot-envelope.step" | "switch-envelope.step" => "envelope",
                    "C160352.stp" | "C527464.stp" | "C3662793.stp" => "part library",
                    _ => {
                        assert!(foot.contains("KICAD9_3DMODEL_DIR"), "{f}");
                        "KiCad library"
                    }
                };
                row(source, f);
            }
        }
        assert!(loaded.is_empty(), "{loaded:?}");
    }
    println!("{count:?}");
    fs::write(Path::new(&args[2]).join("Components.tsv"), out).unwrap();
}
