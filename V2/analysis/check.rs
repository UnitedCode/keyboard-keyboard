//! Standalone KiCad 9 design checks and screening models. Run from V2 (see README).
use std::{collections::BTreeMap, env, fmt::Write, fs};
mod section;
mod stack;
use stack::{MID, RADIUS};
type Map = BTreeMap<String, String>;
fn quoted<'a>(s: &'a str, k: &str) -> &'a str {
    s.split_once(k)
        .unwrap_or_else(|| panic!("missing {k} in {s}"))
        .1
        .split('"')
        .next()
        .unwrap()
}
fn netlist(s: &str) -> (Map, Map) {
    let mut pins = Map::new();
    let mut values = Map::new();
    let mut net = "";
    let mut part = None;
    for line in s.lines().map(str::trim) {
        if line.starts_with("(comp (ref ") {
            part = Some(quoted(line, "(ref \""));
        }
        if line.starts_with("(value ")
            && let Some(r) = part.take()
        {
            assert!(
                values
                    .insert(r.into(), quoted(line, "(value \"").into())
                    .is_none(),
                "duplicate {r}"
            );
        }
        if line.starts_with("(net (code ") {
            net = quoted(line, "(name \"");
        }
        if line.starts_with("(node (ref ") {
            let pin = format!("{}.{}", quoted(line, "(ref \""), quoted(line, "(pin \""));
            assert!(
                pins.insert(pin.clone(), net.into()).is_none(),
                "duplicate {pin}"
            );
        }
    }
    (pins, values)
}
fn expected() -> Map {
    let mut pins = Map::new();
    // Start with every retained V1 pin, including the repaired U1 outputs and A11 route.
    for line in include_str!("../../circuits/baselines/keyboard-current.net").lines() {
        let mut columns = line.split('\t');
        if columns.next() != Some("N") {
            continue;
        }
        let net = columns.next().unwrap();
        for pin in columns {
            if pin.starts_with("J6.") || pin.starts_with("J7.") || matches!(pin, "J1.G" | "J2.G") {
                continue;
            }
            let n = match pin {
                "A1.11" => "HAPTIC_GPIO",
                "A1.36" => "unconnected-(A1-USB_D_--Pad36)",
                "A1.37" => "unconnected-(A1-USB_D_+-Pad37)",
                "U2.8" => "VIN",
                "J4.3" => "unconnected-(J4-Pad3)",
                _ => net,
            };
            pins.insert(pin.into(), n.into());
        }
    }
    for (n, added) in [
        ("HAPTIC_GPIO", "R12.2"),
        ("HAPTIC_TRIG", "R12.1 R13.2 J11.1"),
        ("GND", "R13.1 J11.2"),
        ("VIN", "J8.1 C301.1 C302.1 C303.1 C306.1 J10.1 U3.6"),
        (
            "GND",
            "J8.2 C301.2 C302.2 C303.2 C305.1 C306.2 C307.2 R11.1 U3.7",
        ),
        ("+3.3VA", "C307.1"),
        ("Audio_out_1", "R9.1"),
        ("Audio_out_2", "R10.1"),
        ("MONO_SUM", "R9.2 R10.2 C304.1"),
        ("AMP_IN_P", "C304.2 U3.3"),
        ("AMP_IN_N", "C305.2 U3.4"),
        ("BTL_P", "U3.5 J9.2"),
        ("BTL_N", "U3.8 J9.1"),
        ("AMP_ENABLE", "U3.1 J10.2 R11.2"),
        ("unconnected-(U3-NC-Pad2)", "U3.2"),
    ] {
        for pin in added.split_whitespace() {
            assert!(pins.insert(pin.into(), n.into()).is_none());
        }
    }
    pins
}
fn verify(pins: &Map, values: &Map) {
    let spec = expected();
    for (pin, n) in &spec {
        assert_eq!(pins.get(pin), Some(n), "net changed at {pin}");
    }
    assert_eq!(pins.len(), spec.len(), "unexpected new pins");
    for i in 1..=100 {
        assert_eq!(values[&format!("HE{i}")], "DRV5053RAQDBZR");
    }
    for i in 1..=12 {
        assert_eq!(values[&format!("RV{i}")], "10k linear");
    }
    for line in include_str!("../../circuits/baselines/keyboard-current.net").lines() {
        let f: Vec<_> = line.split('\t').collect();
        if f[0] == "C" && (f[1].starts_with('C') || f[1].starts_with("AM")) {
            assert_eq!(values[f[1]], f[2]);
        }
    }
    for (r, v) in [
        ("U3", "PAM8302AADCR"),
        ("J8", "5V INPUT"),
        ("J9", "EXT 4R BTL"),
        ("J10", "RUN"),
        ("R1", "1k"),
        ("R2", "1k"),
        ("R3", "1k"),
        ("R9", "270k"),
        ("R10", "270k"),
        ("R11", "100k"),
        ("R12", "1k"),
        ("R13", "100k"),
        ("J11", "HAPTIC LOGIC"),
        ("R5", "2.2k"),
        ("C301", "1u"),
        ("C302", "10u"),
        ("C303", "47u"),
        ("C304", "100n"),
        ("C305", "100n"),
        ("C306", "100n"),
        ("C307", "100n"),
    ] {
        assert_eq!(values[r], v);
    }
}
type Point = (f64, f64);
fn locations(board: &str) -> BTreeMap<String, Point> {
    let mut map = BTreeMap::new();
    for fp in board.split("\n\t(footprint \"").skip(1) {
        let r = quoted(fp, "(property \"Reference\" \"");
        let mut at = fp
            .split_once("(at ")
            .unwrap()
            .1
            .split(')')
            .next()
            .unwrap()
            .split_whitespace();
        let mut next = || at.next().unwrap().parse::<f64>().unwrap();
        assert!(
            map.insert(r.into(), (next(), next())).is_none(),
            "duplicate {r}"
        );
    }
    map
}
fn distance(a: Point, b: Point) -> f64 {
    (a.0 - b.0).hypot(a.1 - b.1)
}
// Expect KiCad 9's pretty-printed board format. Fail closed on changed geometry.
fn edges(board: &str) -> Vec<&str> {
    let mut e: Vec<_> = board
        .split("\n\t(")
        .filter(|s| s.contains("(layer \"Edge.Cuts\")"))
        .collect();
    e.sort_unstable();
    assert_eq!(e.len(), 36);
    e
}
fn mount(r: &str) -> bool {
    r.strip_prefix('H')
        .is_some_and(|s| s.parse::<u32>().is_ok())
}
fn anchors(board: &str) -> Map {
    let mut out = Map::new();
    for fp in board
        .split("\n\t(")
        .filter(|s| s.starts_with("footprint \""))
    {
        let r = quoted(fp, "(property \"Reference\" \"");
        if mount(r) {
            assert_eq!(fp.matches("(pad ").count(), 1);
            assert!(fp.contains(
                "(pad \"\" np_thru_hole circle\n\t\t\t(at 0 0)\n\t\t\t(size 3 3)\n\t\t\t(drill 3)"
            ));
        }
        if mount(r)
            || r.starts_with("MX")
            || r.starts_with("HE")
            || r.starts_with("RV")
            || matches!(r, "J1" | "J2" | "J3" | "J4" | "J5" | "A1")
        {
            let at = fp.split_once("(at ").unwrap().1.split_once(')').unwrap().0;
            out.insert(r.into(), format!("{} {at}", quoted(fp, "(layer \"")));
        }
    }
    assert_eq!(out.keys().filter(|r| mount(r)).count(), 54);
    out
}
fn mechanical(board: &str, parts: &BTreeMap<String, Point>) {
    assert!(
        board.contains("(general\n\t\t(thickness 0.5)"),
        "update the bend model for a new stack"
    );
    let v1 = fs::read_to_string("../keyboard_keyboard/kicad/keyboard_keyboard.kicad_pcb").unwrap();
    assert_eq!(edges(board), edges(&v1));
    let fixed = anchors(&v1);
    assert_eq!(fixed.len(), 272);
    assert_eq!(anchors(board), fixed);
    assert!(!parts.keys().any(|r| r.starts_with("LS")));
    let caps = board
        .split("\n\t(")
        .filter(|s| {
            s.starts_with("footprint \"Capacitor_SMD:C_0402_")
                && s.contains("\n\t\t(layer \"B.Cu\")")
                && matches!(
                    s.split_once("(at ")
                        .unwrap()
                        .1
                        .split_once(')')
                        .unwrap()
                        .0
                        .split_whitespace()
                        .nth(2),
                    Some("90" | "-90")
                )
        })
        .count();
    println!(
        "36 matching edge primitives, {} fixed anchors including 54 mounts, {caps} lengthwise underside 0402 capacitors",
        fixed.len()
    );
    assert_eq!(caps, 215, "review strain risks if layout changes");
    let mut stations =
        String::from("ref\tx_mm\tkicad_y_mm\ttilt_deg\tprojected_from_center_mm\trise_mm\n");
    for (r, &(x, y)) in parts {
        let a = (-y - MID) / RADIUS;
        writeln!(
            stations,
            "{r}\t{x:.6}\t{y:.6}\t{:.3}\t{:.3}\t{:.3}",
            a.to_degrees(),
            RADIUS * a.sin(),
            RADIUS * (1. - a.cos())
        )
        .unwrap();
    }
    fs::write("mechanical/stations.tsv", stations).unwrap();
    let mut seams = String::from(
        "kicad_y_mm\ttrack_segments\tdistinct_track_nets\tmux_centers_within_4mm\tmount_centers_within_3mm\n",
    );
    for y in [-152., -131., -110.5, -90., -69.5] {
        let mut nets = vec![];
        for seg in board.split("\n\t(").filter(|s| s.starts_with("segment\n")) {
            let field = |k| seg.split_once(k).unwrap().1.split_once(')').unwrap().0;
            let ord = |k| {
                field(k)
                    .split_whitespace()
                    .nth(1)
                    .unwrap()
                    .parse::<f64>()
                    .unwrap()
            };
            if (ord("(start ") < y) != (ord("(end ") < y) {
                nets.push(field("(net "));
            }
        }
        assert!(!nets.is_empty());
        let n = nets.len();
        nets.sort_unstable();
        nets.dedup();
        let near = |f: fn(&str) -> bool, d: f64| {
            let list = parts
                .iter()
                .filter(|(r, p)| f(r) && (p.1 - y).abs() <= d)
                .map(|(r, _)| r.as_str())
                .collect::<Vec<_>>()
                .join(",");
            if list.is_empty() { "-".into() } else { list }
        };
        writeln!(
            seams,
            "{y}\t{n}\t{}\t{}\t{}",
            nets.len(),
            near(|r| r.starts_with("AM"), 4.),
            near(mount, 3.)
        )
        .unwrap();
    }
    fs::write("mechanical/seams.tsv", seams).unwrap();
    section::draw(parts);
    let half = 81.407 / RADIUS;
    println!(
        "Chord {:.3}, rise {:.3}, angle {:.3}, strain {:.2} microstrain",
        2. * RADIUS * half.sin(),
        RADIUS * (1. - half.cos()),
        half.to_degrees(),
        250000. / RADIUS
    );
}
fn counts(mt: f64) -> f64 {
    mt * 0.070 * 4095. / 3.3
}
// Bz from a point moment normal to the board. Normalize the axial travel to 20 mT.
fn neighbor(dx: f64, dy: f64) -> f64 {
    // Project dipole field onto the normal at the receiving Hall element.
    // For this first screen put the sensing plane on the neutral cylinder.
    let cos = (dy / RADIUS).cos();
    let field = |z: f64| {
        let r = RADIUS - z;
        let d2 = dx * dx + z * z + 2. * RADIUS * r * (1. - cos);
        let mr = r - RADIUS * cos;
        let nr = r * cos - RADIUS;
        (3. * mr * nr - d2 * cos) / d2.powf(2.5)
    };
    20. * (field(3.5) - field(7.)) / (2. / 3.5_f64.powi(3) - 2. / 7_f64.powi(3))
}
fn hall(parts: &BTreeMap<String, Point>) -> String {
    let mut out = String::from(
        "key\tx_mm\ty_mm\tmx_offset_mm\tnearest_other_flat_mm\tneighbor_counts\tdynamic_counts_at_100mm\n",
    );
    let mut worst = (0., 0);
    let mut alignment = (0., 0);
    for i in 1..=100 {
        let key = format!("HE{i}");
        let (x, y) = parts[&key];
        let delta = distance((x, y), parts[&format!("MX{i}")]);
        if delta > alignment.0 {
            alignment = (delta, i);
        }
        let mut chord = 0.;
        let mut pitch = f64::MAX;
        for j in 1..=100 {
            if i != j {
                let other = parts[&format!("MX{j}")];
                pitch = pitch.min(distance((x, y), other));
                chord += neighbor(x - other.0, y - other.1).abs();
            }
        }
        let sum = counts(chord + speaker(100.).1 + WIRE);
        if sum > worst.0 {
            worst = (sum, i);
        }
        writeln!(
            out,
            "{key}\t{x:.3}\t{y:.3}\t{delta:.3}\t{pitch:.2}\t{:.2}\t{sum:.2}",
            counts(chord)
        )
        .unwrap();
    }
    println!("Worst modeled dynamic counts {worst:?}, max switch offset {alignment:?}");
    assert!(alignment.0 < 0.5 && worst.0 < 20.);
    let mut sweep =
        String::from("speaker_to_sensor_mm\tDC_counts\tAC_counts\tcombined_dynamic_counts\n");
    for d in [30., 40., 60., 80., 100., 150., 200.] {
        let (dc, ac) = speaker(d);
        writeln!(
            sweep,
            "{d}\t{:.2}\t{:.2}\t{:.2}",
            counts(dc),
            counts(ac),
            worst.0 + counts(ac - speaker(100.).1)
        )
        .unwrap();
    }
    fs::write("analysis/speaker.tsv", sweep).unwrap();
    out
}
const WIRE: f64 = 0.01; // mT, single long straight conductor at 1 A peak and 20 mm
fn speaker(mm: f64) -> (f64, f64) {
    let scale = (30. / mm).powi(3);
    (5. * scale, 0.5 * scale) // illustrative DC and AC fields, mT
}
fn power() -> String {
    let mut out = String::from(
        "case\tload\tambient_C\tcase_K_W\tpad38_A\treg_out_A\treg_loss_W\tamp_loss_W\tsupply_A\tboard_V\theat_W\tinternal_C\treg_proxy_C\tamp_proxy_C\thall_proxy_C\tmax_case_K_W_at85\tgate\n",
    );
    for (name, sensor, seed, other, eff, source, path) in [
        ("V1_typ", 0.006, 0.20, 0.05, 0.90, 5., 0.10),
        ("V2_typ", 0.0027, 0.20, 0.05, 0.90, 5., 0.10),
        ("V1_stress", 0.007, 0.40, 0.10, 0.80, 4.75, 0.20),
        ("V2_stress", 0.0036, 0.40, 0.10, 0.80, 4.75, 0.20),
    ] {
        let external = 100. * sensor + other;
        let rail = external + seed;
        let reg = 3.3 * rail * (1. / eff - 1.);
        for (load, w, eta) in [("mute", 0., 1.), ("monitor", 0.5, 0.80), ("loud", 2., 0.82)] {
            if name.starts_with("V1") && w > 0. {
                continue;
            }
            let amp = if w == 0. { 0. } else { w / eta + 0.04 };
            // Budget 50 mW on VIN for MIDI input in both cases for like-for-like comparison.
            let heat: f64 = 3.3 * rail + reg + amp + 0.05;
            let vin = (source + (source * source - 4. * path * heat).sqrt()) / 2.;
            let input = heat / vin;
            let local = [reg * 40., (amp - w) * 115., sensor * 3.3 * 333.2];
            let rise = local.into_iter().fold(0_f64, f64::max);
            for ambient in [25., 40., 55.] {
                for case in [3., 5., 10.] {
                    let inside = ambient + heat * case;
                    let gate = match (vin >= 4.5 && input <= 2., inside + rise <= 85.) {
                        (true, true) => "screen_pass",
                        (true, false) => "thermal",
                        (false, true) => "input",
                        (false, false) => "both",
                    };
                    writeln!(out,"{name}\t{load}\t{ambient}\t{case}\t{external:.3}\t{rail:.3}\t{reg:.3}\t{:.3}\t{input:.3}\t{vin:.3}\t{heat:.3}\t{inside:.1}\t{:.1}\t{:.1}\t{:.1}\t{:.2}\t{gate}",amp-w,inside+local[0],inside+local[1],inside+local[2],(85.-ambient-rise)/heat).unwrap();
                }
            }
        }
    }
    out
}
fn main() {
    let raw = fs::read_to_string(
        env::args()
            .nth(1)
            .expect("pass KiCad schematic .net export"),
    )
    .unwrap();
    let (pins, values) = netlist(&raw);
    verify(&pins, &values);
    println!("Verified {} pin assignments", pins.len());
    let board = fs::read_to_string("keyboard-v2.kicad_pcb").unwrap();
    let parts = locations(&board);
    mechanical(&board, &parts);
    let signals = hall(&parts);
    fs::write("analysis/hall.tsv", signals).unwrap();
    fs::write("analysis/power.tsv", power()).unwrap();
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn curved_fit() {
        let half = 81.407 / RADIUS;
        assert!((2. * RADIUS * half.sin() - 160.397).abs() < 0.001);
        assert!((RADIUS * (1. - half.cos()) - 12.086).abs() < 0.001);
        assert!((250000. / RADIUS - 918.66).abs() < 0.01);
    }
    #[test]
    fn monitor_and_leakage() {
        let gain = 10_f64.powf(24. / 20.) * 10. / (10. + 270. / 2.);
        assert!((gain * gain / 4. - 0.299).abs() < 0.001);
        assert!((counts(speaker(100.).0) - 11.73).abs() < 0.01);
        assert!(counts(speaker(40.).0) > 150.);
    }
    #[test]
    fn stroke() {
        assert!((neighbor(0., 0.) - 20.).abs() < 1e-10);
        assert!(neighbor(19.05, 0.).abs() < 0.1);
        assert!((neighbor(0., 20.56) - neighbor(0., -20.56)).abs() < 1e-10);
    }
    #[test]
    fn controls() {
        let table = power();
        assert_eq!(table.lines().count(), 73);
        assert!(
            table
                .lines()
                .any(|s| s.starts_with("V2_typ\tmonitor") && s.ends_with("screen_pass"))
        );
        assert!(
            table
                .lines()
                .any(|s| s.starts_with("V2_stress\tloud") && s.ends_with("both"))
        );
    }
    #[test]
    #[should_panic(expected = "net changed at U1.7")]
    fn v1_short() {
        let mut bad = expected();
        bad.insert("U1.7".into(), "GND".into());
        verify(&bad, &Map::new());
    }
}
