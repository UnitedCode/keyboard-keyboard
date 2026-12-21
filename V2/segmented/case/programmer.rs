//! Vertical insertion envelope over the Seed3 PTH array. Run on native CAD mesh exports.
use std::{env, fmt::Write, fs};
type P = [f64; 3];
fn vertices(file: &str, offset: f64) -> Vec<P> {
    fs::read_to_string(file)
        .unwrap()
        .lines()
        .filter_map(|l| l.trim().strip_prefix("vertex "))
        .map(|l| {
            let mut f = l.split_whitespace().map(|n| n.parse::<f64>().unwrap());
            [
                f.next().unwrap(),
                f.next().unwrap(),
                f.next().unwrap() - offset,
            ]
        })
        .collect()
}
// Clip triangles at each gauge face. Include vertices generated on long board edges.
fn ceiling(pts: &[P], r: [f64; 4]) -> f64 {
    clip(pts, &r, 10.)
}
fn clip(pts: &[P], r: &[f64], min_z: f64) -> f64 {
    let mut z = f64::INFINITY;
    'tri: for t in pts.chunks_exact(3) {
        if t.iter().all(|p| p[2] < min_z) {
            continue;
        }
        let mut p = t.to_vec();
        for (k, d) in r.iter().copied().enumerate() {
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
    let native = env::args().nth(2).as_deref() == Some("--kicad");
    let offset = if native { 0. } else { 1001.615 };
    let (s, c) = 21.850889f64.to_radians().sin_cos();
    let deck: Vec<_> = vertices(&format!("{dir}/controller.stl"), offset)
        .into_iter()
        .map(|[x, y, z]| {
            [
                x - 188.30427,
                y * c - z * s - 111.36551,
                y * s + z * c - 42.226664,
            ]
        })
        .collect();
    let card: Vec<_> = vertices(&format!("{dir}/sidecar.stl"), offset)
        .into_iter()
        .map(|[x, y, z]| [x - 167.27, y + 133.22, z + 4.05])
        .collect();
    if native {
        let shell = vertices(&format!("{dir}/ref.stl"), 1001.615 + 1.62);
        let mouth = card
            .iter()
            .filter(|p| p[2] > 10. && (p[1] - 52.989).abs() < 6.)
            .map(|p| p[0])
            .reduce(f64::min)
            .unwrap();
        assert!((mouth + 142.099).abs() < 0.005);
        // A 22 x 12 x 7 mm USB overmold plus 10 mm straight withdrawal.
        // Grow by 0.5 mm on the four radial faces for the shell check.
        let gauge = [
            mouth - 32.,
            mouth,
            52.989 - 6.5,
            52.989 + 6.5,
            12.026 - 4.,
            12.026 + 4.,
        ];
        assert!(
            clip(&shell, &gauge, -100.).is_infinite(),
            "USB plug hits shell"
        );
        assert!(ceiling(&deck, gauge[..4].try_into().unwrap()) > gauge[5]);
        let mut old = gauge;
        old[2] += 7.5;
        old[3] += 7.5;
        assert!(
            clip(&shell, &old, -100.).is_finite(),
            "old position should hit rib"
        );
        println!(
            "USB X {mouth:.4}, installed and 10 mm withdrawal clear. Previous position hits rib."
        );
    }
    for i in 0..7 {
        for j in 0..2 {
            let x = -132.454 + 1.27 * j as f64;
            let y = 49.179 + 1.27 * i as f64;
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
    let mut blocked = Vec::new();
    let mut table =
        String::from("gauge\tdeck_min_z\troom_above_seed_mm\tgauge_top_z\tclearance_mm\n");
    for (name, r, top) in [
        ("plug", [-134.319, -129.319, 47.489, 58.489], 18.36),
        ("ribbon", [-129.319, -97.319, 48.544, 57.434], 17.8),
        (
            "vertical_extraction_5mm",
            [-134.319, -129.319, 47.489, 58.489],
            23.36,
        ),
        (
            "ribbon_extraction_5mm",
            [-129.319, -97.319, 48.544, 57.434],
            22.8,
        ),
        ("side_approach", [-184.15, -134.319, 47.489, 58.489], 23.36),
    ] {
        let z = ceiling(&deck, r);
        writeln!(
            table,
            "{name}\t{z:.3}\t{:.3}\t{top:.3}\t{:.3}",
            z - 10.346,
            z - top
        )
        .unwrap();
        if !z.is_finite() || z - top < 1.0 {
            blocked.push(name);
        }
    }
    print!("{table}");
    fs::write("case/recess/programmer.tsv", table).unwrap();
    assert!(blocked.is_empty(),"ST-Link gauges with under 1 mm clearance {blocked:?}. Preconnect the programmer before installing the deck.");
}

#[test]
fn clip_sloping_ceiling_with_all_vertices_outside() {
    let mesh = [[0., 0., 15.], [10., 0., 15.], [0., 10., 25.]];
    assert_eq!(ceiling(&mesh, [1., 3., 1., 4.]), 16.);
    assert!(ceiling(&mesh, [11., 12., 3., 4.]).is_infinite());
}
#[test]
fn block_outside_vertical_span_is_ignored() {
    let mesh = [[0., 0., 15.], [10., 0., 15.], [0., 10., 25.]];
    assert!(clip(&mesh, &[1., 3., 1., 4., 5., 10.], -100.).is_infinite());
    assert!(clip(&mesh, &[1., 3., 1., 4., 12., 17.], -100.).is_finite());
}
