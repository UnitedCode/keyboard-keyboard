//! Sample complete rear bore perimeters in the supplied lower shell before cutting.
//! Run with the ASCII STL from case/import.rs. Assembly coordinates in mm.
use std::{env, fmt::Write, fs};
type Point = [f64; 3];
fn wall(tris: &[Point], x: f64, z: f64, range: std::ops::Range<f64>) -> Option<[f64; 2]> {
    let mut hit = vec![];
    for t in tris.chunks_exact(3) {
        let [a, b, c] = [t[0], t[1], t[2]];
        let area =
            |v: Point, w: Point| (v[0] - a[0]) * (w[2] - a[2]) - (w[0] - a[0]) * (v[2] - a[2]);
        let det = area(b, c);
        if det.abs() < 1e-9 {
            continue;
        }
        let p = [x, 0., z];
        let u = area(p, c) / det;
        let v = area(b, p) / det;
        if u.min(v).min(1. - u - v) >= -1e-8 {
            let y = a[1] + u * (b[1] - a[1]) + v * (c[1] - a[1]);
            if range.contains(&y) {
                hit.push(y)
            }
        }
    }
    hit.sort_by(f64::total_cmp);
    hit.dedup_by(|x, y| (*x - *y).abs() < 0.001);
    if hit.len() == 2 {
        Some([hit[0], hit[1]])
    } else {
        None
    }
}
fn mesh(path: impl AsRef<std::path::Path>) -> Vec<Point> {
    fs::read_to_string(path)
        .unwrap()
        .lines()
        .filter_map(|s| s.trim().strip_prefix("vertex "))
        .map(|s| {
            let mut nums = s.split_whitespace().map(|n| n.parse::<f64>().unwrap());
            let mut p: Point = std::array::from_fn(|_| nums.next().unwrap());
            // All meshes share the remote fixture in case/import.rs.
            p[2] -= 1001.615;
            p
        })
        .collect()
}

// Measure actual connector extents in the exported parts against the
// unmodified donor wall. The original slot has no wall across its center.
fn flush(pts: &[Point], scratch: &str, placement: &str) {
    let shell: Vec<_> = pts
        .chunks_exact(3)
        .filter(|t| {
            t.iter().any(|p| p[1] >= 85.)
                && t.iter().any(|p| p[0] <= -90.)
                && t.iter().any(|p| p[0] >= -145.)
        })
        .flatten()
        .copied()
        .collect();
    let data = fs::read_to_string(placement).unwrap();
    let mut report = String::from("part\tx_mm\tmouth_y_mm\tshell_y_mm\tprotrusion_mm\n");
    let mut datum = 0.;
    for (name, file) in [
        ("LINE IN", "Line-jack"),
        ("LINE OUT", "Line-jack"),
        ("Recess USB-C power and MIDI", "inlet"),
    ] {
        let row: Vec<_> = data
            .lines()
            .find(|l| l.split('\t').next() == Some(name))
            .unwrap()
            .split('\t')
            .collect();
        assert_eq!(row[1], format!("{file}.step"));
        let read = |i: usize| row[i].parse::<f64>().unwrap();
        assert_eq!(read(5), 0.);
        let vertices = mesh(format!("{scratch}/{file}.stl"));
        let front = vertices
            .iter()
            .filter(|p| p[2] > -100.)
            .map(|p| p[1])
            .reduce(f64::max)
            .unwrap();
        let mouth = read(3) + front;
        let x = read(2) + if file == "inlet" { 9.6 } else { 2.3 };
        if file == "Line-jack" {
            let z = read(4) + 2.9;
            // Sample every degree on each bore and on a 1 mm surrounding land.
            for r in [3.3, 4.3] {
                for i in 0..360 {
                    let (s, c) = (i as f64).to_radians().sin_cos();
                    let [inner, outer] =
                        wall(&shell, x + r * c, z + r * s, 85.0..95.0).expect("missing shell land");
                    if datum == 0. {
                        datum = outer;
                    }
                    assert!((outer - datum).abs() < 0.01 && outer - inner > 2.2);
                }
            }
        }
        let delta = mouth - datum;
        assert!(delta.abs() < 0.01, "{name} offset {delta} mm");
        writeln!(report, "{name}\t{x:.2}\t{mouth:.4}\t{datum:.4}\t{delta:.4}").unwrap();
    }
    print!("{report}");
    fs::write("case/recess/depth.tsv", report).unwrap();
}
fn main() {
    let args: Vec<_> = env::args().collect();
    let mut pts = mesh(&args[1]);
    for p in &mut pts {
        p[2] -= 1.62;
    }
    if args.get(2).is_some_and(|a| a == "--flush") {
        return flush(&pts, &args[3], &args[4]);
    }
    let tris: Vec<_> = pts
        .chunks_exact(3)
        .filter(|t| t.iter().any(|p| p[1] >= 95.))
        .flatten()
        .copied()
        .collect();
    let mut out=String::from("ref\tx_mm\tz_mm\tbore_mm\trequired_diameter_mm\tprobe_extra_mm\tangles\twall_hits\tmin_depth_mm\n");
    let mut ok = true;
    for (id, x, z, bore, plug) in [
        ("J64", 162.3, 12.1, 10., 8.5),
        ("J65", 185.3, 12.1, 10., 8.5),
    ] {
        assert!(bore - plug >= 1.);
        for extra in [0., 0.5, 1.] {
            let mut depth = f64::INFINITY;
            let mut hits = 0;
            for i in 0..360 {
                let (s, c) = (i as f64).to_radians().sin_cos();
                let r = bore / 2. + extra;
                if let Some([inner, outer]) = wall(&tris, x + r * c, z + r * s, 95.0..112.0) {
                    depth = depth.min(outer - inner);
                    hits += 1;
                }
            }
            writeln!(
                out,
                "{id}\t{x}\t{z}\t{bore}\t{plug:.3}\t{extra}\t360\t{hits}\t{depth:.3}"
            )
            .unwrap();
            ok &= hits == 360 && depth > 0.;
        }
    }
    println!("{out}");
    assert!(ok);
    fs::write("rear/wall.tsv", out).unwrap();
}
