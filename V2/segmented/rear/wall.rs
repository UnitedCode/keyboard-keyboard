//! Sample complete rear bore perimeters in the supplied lower shell before cutting.
//! Run with the ASCII STL from case/import.rs. Assembly coordinates in mm.
use std::{env, fmt::Write, fs};
type Point = [f64; 3];
fn wall(tris: &[Point], x: f64, z: f64) -> Option<f64> {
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
            if (95.0..112.0).contains(&y) {
                hit.push(y)
            }
        }
    }
    hit.sort_by(f64::total_cmp);
    hit.dedup_by(|x, y| (*x - *y).abs() < 0.001);
    if hit.len() == 2 {
        Some(hit[1] - hit[0])
    } else {
        None
    }
}
fn main() {
    let mesh = fs::read_to_string(env::args().nth(1).unwrap()).unwrap();
    let pts: Vec<Point> = mesh
        .lines()
        .filter_map(|s| s.trim().strip_prefix("vertex "))
        .map(|s| {
            let mut nums = s.split_whitespace().map(|n| n.parse::<f64>().unwrap());
            let mut p: Point = std::array::from_fn(|_| nums.next().unwrap());
            // Remove the 1000 mm offset, 1.615 mm KiCad STL fixture height and 1.62 mm case datum.
            p[2] -= 1003.235;
            p
        })
        .collect();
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
                if let Some(d) = wall(&tris, x + r * c, z + r * s) {
                    depth = depth.min(d);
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
