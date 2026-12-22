//! Read the delivered SolidCraft STEP, compare projected openings in each local PCB plane.
//! Coordinates are in mm. Each switch has four corner vertices on both curved skins.
#[allow(dead_code)]
#[path = "../review/layout.rs"]
mod layout;
use std::{
    collections::{BTreeMap, BTreeSet},
    env,
    fmt::Write,
    fs,
    path::Path,
};
type Point = [f64; 3];
fn point(s: &str) -> Point {
    let mut coords = s
        .split_once("',(")
        .unwrap()
        .1
        .trim_end_matches([';', ')'])
        .split(',');
    std::array::from_fn(|_| coords.next().unwrap().parse().unwrap())
}
fn reference(s: &str) -> usize {
    s.trim_matches(['#', ')', ';']).parse().unwrap()
}
fn main() {
    let folder = env::args().nth(1).unwrap();
    let dir = Path::new(&folder);
    let step = fs::read_to_string(dir.join("Parts/Tray.step")).unwrap();
    let table: BTreeMap<_, _> = step
        .lines()
        .filter_map(|l| l.strip_prefix('#')?.split_once('='))
        .map(|(id, e)| (reference(id), e))
        .collect();
    let mut vertices = Vec::new();
    let mut holes = BTreeMap::new();
    for (&id, &e) in &table {
        if let Some(pt) = e.strip_prefix("VERTEX_POINT('',") {
            vertices.push(point(table[&reference(pt)]));
        }
        if let Some(rest) = e.strip_prefix("CYLINDRICAL_SURFACE('',") {
            let (axis, r) = rest.split_once(',').unwrap();
            let radius: f64 = r.trim_end_matches([';', ')']).parse().unwrap();
            if (radius - 1.1).abs() > 1e-5
                && (radius - 3.8).abs() > 1e-5
                && (radius - 1.9).abs() > 1e-5
            {
                continue;
            }
            let mut args = table[&reference(axis)].split(',').skip(1);
            holes.insert(
                id,
                (
                    radius,
                    point(table[&reference(args.next().unwrap())]),
                    point(table[&reference(args.next().unwrap())]),
                ),
            );
        }
    }
    assert_eq!(holes.len(), 78);
    let mut used = BTreeSet::new();
    let mut report = String::from("board\treference\tx_error_mm\ty_error_mm\tcenter_error_mm\n");
    let mut worst = [0_f64; 4];
    let mut count = [0; 4];
    let seats = fs::read_to_string("seats.tsv").unwrap();
    for row in fs::read_to_string(dir.join("Placement.tsv"))
        .unwrap()
        .lines()
        .skip(1)
    {
        let c: Vec<_> = row.split('\t').collect();
        let board = c[0];
        if board != "controller" && !board.starts_with("row-") {
            continue;
        }
        let n = |i: usize| c[i].parse::<f64>().unwrap();
        let (s, co) = n(5).to_radians().sin_cos();
        let project = |[x, y, z]: Point| {
            [
                x - n(2),
                (y - n(3)) * co + (z - n(4)) * s,
                (z - n(4)) * co - (y - n(3)) * s,
            ]
        };
        let mut record = |label: &str, group: usize, dx: f64, dy: f64| {
            let error = dx.hypot(dy);
            writeln!(report, "{board}\t{label}\t{dx:.6}\t{dy:.6}\t{error:.6}").unwrap();
            worst[group] = worst[group].max(error);
            count[group] += 1;
        };
        let mut bore = |label: &str, group: usize, r: f64, x: f64, y: f64| {
            let candidates: Vec<_> = holes
                .iter()
                .filter_map(|(&id, &(radius, p, d))| {
                    if (radius - r).abs() > 1e-5 || (d[2] * co - d[1] * s).abs() < 0.999999 {
                        return None;
                    }
                    let [a, b, _] = project(p);
                    ((a - x).hypot(b - y) < 0.3).then_some((id, a - x, b - y))
                })
                .collect();
            assert_eq!(candidates.len(), 1, "{board} {label}");
            let (id, dx, dy) = candidates[0];
            assert!(used.insert(id));
            record(label, group, dx, dy);
        };
        for line in seats.lines().skip(1) {
            let f: Vec<_> = line.split('\t').collect();
            if f[0] == board {
                bore(
                    f[1],
                    1,
                    1.1,
                    f[4].parse().unwrap(),
                    -f[5].parse::<f64>().unwrap(),
                );
            }
        }
        if board == "controller" {
            let pcb = fs::read_to_string("controller/controller.kicad_pcb").unwrap();
            for part in layout::records(&pcb, "(footprint \"") {
                let name = part
                    .split_once("\"Reference\" \"")
                    .unwrap()
                    .1
                    .split('"')
                    .next()
                    .unwrap();
                let [x, y] = layout::xy(part, "(at ");
                if matches!(name, "D1" | "D2" | "D3") {
                    bore(name, 3, 1.9, x + 1.27, -y);
                    continue;
                }
                let (dx, dy) = if name.starts_with("RV") {
                    (7.5, -2.5)
                } else if name == "SW1" {
                    (2.5, 7.5)
                } else {
                    continue;
                };
                bore(name, 2, 3.8, x + dx, -y + dy);
            }
        } else {
            let local: Vec<_> = vertices
                .iter()
                .copied()
                .map(project)
                .filter(|p| p[2] > 1. && p[2] < 10.)
                .collect();
            for line in fs::read_to_string(format!("{board}/channels.tsv"))
                .unwrap()
                .lines()
                .skip(1)
            {
                let k: Vec<_> = line.split('\t').collect();
                let x: f64 = k[4].parse().unwrap();
                let y = -k[5].parse::<f64>().unwrap();
                let mut dx = 0.;
                let mut dy = 0.;
                for a in [-7.05, 7.05] {
                    for b in [-7.05, 7.05] {
                        let v: Vec<_> = local
                            .iter()
                            .filter(|p| (p[0] - x - a).hypot(p[1] - y - b) < 0.2)
                            .collect();
                        assert_eq!(v.len(), 2, "{board} MX{} {a} {b}", k[3]);
                        for p in v {
                            dx += (p[0] - x) / 8.;
                            dy += (p[1] - y) / 8.;
                        }
                    }
                }
                record(&format!("MX{}", k[3]), 0, dx, dy);
            }
        }
    }
    assert_eq!(count, [100, 62, 13, 3]);
    println!("switch / mount / control / LED counts {count:?}, worst center errors {worst:?} mm");
    assert!(worst.iter().all(|d| *d < 0.05));
    fs::write(dir.join("Tray-fit.tsv"), report).unwrap();
}
