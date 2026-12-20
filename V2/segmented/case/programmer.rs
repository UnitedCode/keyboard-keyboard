//! Vertical insertion envelope over the Seed3 PTH array. Run on native CAD mesh exports.
use std::{env, fmt::Write, fs};
type P = [f64; 3];
fn vertices(file: &str) -> Vec<P> {
    fs::read_to_string(file)
        .unwrap()
        .lines()
        .filter_map(|l| l.trim().strip_prefix("vertex "))
        .map(|l| {
            let mut f = l.split_whitespace().map(|n| n.parse::<f64>().unwrap());
            [
                f.next().unwrap(),
                f.next().unwrap(),
                f.next().unwrap() - 1001.615,
            ]
        })
        .collect()
}
// Clip triangles at each gauge face. Include vertices generated on long board edges.
fn ceiling(pts: &[P], r: [f64; 4]) -> f64 {
    let mut z = f64::INFINITY;
    'tri: for t in pts.chunks_exact(3) {
        if t.iter().all(|p| p[2] < 10.) {
            continue;
        }
        let mut p = t.to_vec();
        for (k, d) in r.into_iter().enumerate() {
            let i = k / 2;
            let mut next = vec![];
            for j in 0..p.len() {
                let a = p[j];
                let b = p[(j + 1) % p.len()];
                let inside = |v: P| if k % 2 == 0 { v[i] >= d } else { v[i] <= d };
                if inside(a) {
                    next.push(a)
                }
                if inside(a) != inside(b) {
                    next.push(std::array::from_fn(|l| {
                        a[l] + (b[l] - a[l]) * (d - a[i]) / (b[i] - a[i])
                    }))
                }
            }
            if next.is_empty() {
                continue 'tri;
            }
            p = next;
        }
        for a in p {
            z = z.min(a[2])
        }
    }
    z
}
fn main() {
    let dir = env::args().nth(1).unwrap();
    let (s, c) = 21.850889f64.to_radians().sin_cos();
    let deck: Vec<_> = vertices(&format!("{dir}/controller.stl"))
        .into_iter()
        .map(|[x, y, z]| {
            [
                x - 188.30427,
                y * c - z * s - 111.36551,
                y * s + z * c - 42.226664,
            ]
        })
        .collect();
    let card: Vec<_> = vertices(&format!("{dir}/sidecar.stl"))
        .into_iter()
        .map(|[x, y, z]| [x - 167.27, y + 133.22, z + 4.05])
        .collect();
    for i in 0..7 {
        for j in 0..2 {
            let x = -93.734 + 1.27 * j as f64;
            let y = 56.679 + 1.27 * i as f64;
            for z in [8.745, 10.346] {
                let n = card
                    .iter()
                    .filter(|p| {
                        (p[2] - z).abs() < 0.002
                            && ((p[0] - x).hypot(p[1] - y) - 0.3048).abs() < 0.002
                    })
                    .count();
                assert!(n >= 20, "missing bore {x} {y} {z}: {n}");
            }
        }
    }
    let mut table =
        String::from("gauge\tdeck_min_z\troom_above_seed_mm\tgauge_top_z\tclearance_mm\n");
    for (name, r, top) in [
        ("plug", [-95.599, -90.599, 54.989, 65.989], 18.36),
        ("ribbon", [-90.599, -58.599, 56.044, 64.934], 17.8),
        (
            "vertical_extraction_5mm",
            [-95.599, -90.599, 54.989, 65.989],
            23.36,
        ),
        (
            "ribbon_extraction_5mm",
            [-90.599, -58.599, 56.044, 64.934],
            22.8,
        ),
        ("side_approach", [-145.43, -95.599, 54.989, 65.989], 23.36),
    ] {
        let z = ceiling(&deck, r);
        writeln!(
            table,
            "{name}\t{z:.3}\t{:.3}\t{top:.3}\t{:.3}",
            z - 10.346,
            z - top
        )
        .unwrap();
        assert!(
            z.is_finite() && z - top >= 1.0,
            "{name} clearance {} mm",
            z - top
        );
    }
    print!("{table}");
    fs::write("case/recess/programmer.tsv", table).unwrap()
}

#[test]
fn clip_sloping_ceiling_with_all_vertices_outside() {
    let mesh = [[0., 0., 15.], [10., 0., 15.], [0., 10., 25.]];
    assert_eq!(ceiling(&mesh, [1., 3., 1., 4.]), 16.);
    assert!(ceiling(&mesh, [11., 12., 3., 4.]).is_infinite());
}
#[test]
fn service_gauges_cover_measured_footprint_and_motion() {
    let fit = include_str!("recess/check-fit.json")
        .split_whitespace()
        .collect::<String>();
    for bounds in [
        r#""corner":[-95.599,54.989,11.86],"length":5,"width":11,"height":11.5,"body_name":"SWD_plug""#,
        r#""corner":[-90.599,56.044,16.8],"length":32,"width":8.89,"height":6,"body_name":"SWD_ribbon""#,
    ] {
        assert!(fit.contains(bounds), "{bounds}");
    }
}
