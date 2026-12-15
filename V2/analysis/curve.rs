//! KiCad 9 ASCII STL to a faceted, static-fit envelope in millimetres.
//! Also used by the electrical screen to place Hall sensors along the same arc.
use std::{collections::HashMap, env, fs};
mod stack;
use stack::{MID, RADIUS};
type Vertex = [f64; 3];
/// KiCad exports the board core alone. Map both surfaces to the 0.5 mm finished stack.
fn bend([x, y, z]: Vertex) -> [f32; 3] {
    let a = (y - MID) / RADIUS;
    let r = RADIUS + 0.25 - 0.5 * z / 0.41;
    [
        x as f32,
        (MID + r * a.sin()) as f32,
        (RADIUS - r * a.cos()) as f32,
    ]
}
fn cut(mut a: Vertex, mut b: Vertex, y: f64) -> Vertex {
    if a[1] > b[1] {
        std::mem::swap(&mut a, &mut b)
    }
    let t = (y - a[1]) / (b[1] - a[1]);
    [a[0] + (b[0] - a[0]) * t, y, a[2] + (b[2] - a[2]) * t]
}
// Subdivide against common Y planes, including both sides of every shared edge.
fn strips(tri: &[Vertex], out: &mut Vec<u8>) {
    let low = tri.iter().map(|v| v[1]).fold(f64::MAX, f64::min);
    let high = tri.iter().map(|v| v[1]).fold(f64::MIN, f64::max);
    let mut y = (low / 3.).floor() * 3.;
    loop {
        let mut polygon = vec![];
        for i in 0..3 {
            let (a, b) = (tri[i], tri[(i + 1) % 3]);
            if a[1] >= y && a[1] <= y + 3. {
                polygon.push(a);
            }
            let levels = if a[1] < b[1] {
                [y, y + 3.]
            } else {
                [y + 3., y]
            };
            for h in levels {
                if a[1].min(b[1]) < h && h < a[1].max(b[1]) {
                    polygon.push(cut(a, b, h));
                }
            }
        }
        for i in 2..polygon.len() {
            let [a, b, c] = [polygon[0], polygon[i - 1], polygon[i]].map(bend);
            let mut n = [0_f32; 3];
            for (j, v) in n.iter_mut().enumerate() {
                let (p, q) = ((j + 1) % 3, (j + 2) % 3);
                *v = (b[p] - a[p]) * (c[q] - a[q]) - (b[q] - a[q]) * (c[p] - a[p]);
            }
            let norm = n[0].hypot(n[1]).hypot(n[2]);
            if norm == 0. {
                continue;
            }
            for v in [n.map(|v| v / norm), a, b, c].into_iter().flatten() {
                out.extend(v.to_le_bytes());
            }
            out.extend([0; 2]);
        }
        y += 3.;
        if y >= high {
            break;
        }
    }
}
fn main() {
    let flat = fs::read_to_string(env::args().nth(1).expect("pass flat board-only STL")).unwrap();
    let vertices: Vec<Vertex> = flat
        .lines()
        .filter_map(|s| s.trim().strip_prefix("vertex "))
        .map(|s| {
            let mut c = s.split_whitespace().map(|v| v.parse().unwrap());
            let p: Vertex = std::array::from_fn(|_| c.next().unwrap());
            assert!(
                (p[2] == 0. || p[2] == 0.41) && (39.82..202.64).contains(&p[1]),
                "unexpected KiCad core or coordinates"
            );
            p
        })
        .collect();
    assert!(vertices.len() > 3000 && vertices.len().is_multiple_of(3));
    let mut out = vec![0; 84];
    for t in vertices.chunks_exact(3) {
        strips(t, &mut out)
    }
    let count = (out.len() - 84) / 50;
    let mut edges = HashMap::new();
    for t in out[84..].chunks_exact(50) {
        let v = |i: usize| <[u8; 12]>::try_from(&t[12 + 12 * i..24 + 12 * i]).unwrap();
        for i in 0..3 {
            let (a, b) = (v(i), v((i + 1) % 3));
            let e = edges.entry((a.min(b), a.max(b))).or_insert([0, 0]);
            e[usize::from(a < b)] += 1;
        }
    }
    let bad = edges.values().filter(|&&e| e != [1, 1]).count();
    println!("{count} facets, {bad} unpaired or non-manifold edges");
    assert_eq!(bad, 0);
    out[80..84].copy_from_slice(&(count as u32).to_le_bytes());
    fs::create_dir_all("mechanical").unwrap();
    fs::write("mechanical/curved-fit.stl", out).unwrap();
}
