use i_overlay::{
    core::{fill_rule::FillRule, overlay_rule::OverlayRule},
    float::single::SingleFloatOverlay,
};
use std::fmt::Write;
// Preserve the saved GND copper except within the new drill keepouts.
// KiCad represents interior holes by a zero-width cut to an outer edge.
fn clear(b: &str, i: usize) -> String {
    let radius = match i {
        _ if TOP => 1.60,
        4 => 2.03,
        1 => 1.94,
        5 => 2.05,
        _ => 2.00,
    };
    let cuts: Vec<Vec<_>> = seats()
        .iter()
        .filter(|p| p.0 == i)
        .map(|&(_, _, _, _, x, y)| {
            (0..96)
                .map(|k| {
                    let (s, c) = (std::f64::consts::TAU * k as f64 / 96.).sin_cos();
                    [x + radius * c, y + radius * s]
                })
                .collect()
        })
        .collect();
    let mut out = String::new();
    for l in b.lines() {
        if !l.starts_with("(filled_polygon") {
            writeln!(out, "{l}").unwrap();
            continue;
        }
        let (head, tail) = l.split_once("(pts").unwrap();
        let (pts, suffix) = tail.rsplit_once("(xy ").unwrap();
        let end = &suffix[suffix.find(')').unwrap() + 1..];
        let rest = &end[2..];
        let mut poly = vec![];
        for pair in pts.split("(xy ").skip(1).chain([suffix]) {
            let (a, t) = pair.split_once(' ').unwrap();
            poly.push([
                a.parse::<f64>().unwrap(),
                t.split(')').next().unwrap().parse::<f64>().unwrap(),
            ]);
        }
        let shapes = poly.overlay(&cuts, OverlayRule::Difference, FillRule::EvenOdd);
        for mut shape in shapes {
            let mut ring = shape.remove(0);
            for hole in &mut shape {
                let k = (0..hole.len())
                    .min_by(|&a, &b| hole[a][0].total_cmp(&hole[b][0]))
                    .unwrap();
                hole.rotate_left(k);
            }
            shape.sort_by(|a, b| a[0][0].total_cmp(&b[0][0]));
            for hole in shape {
                let [x, y] = hole[0];
                let mut best = None;
                let mut left = -1e6;
                for j in 0..ring.len() {
                    let [a, b] = ring[j];
                    let [c, d] = ring[(j + 1) % ring.len()];
                    if (b > y) == (d > y) {
                        continue;
                    }
                    let u = a + (c - a) * (y - b) / (d - b);
                    if u <= x + 1e-7 && u > left {
                        left = u;
                        best = Some(j);
                    }
                }
                let k = best.unwrap();
                let link = [left, y];
                let p = hole[0];
                ring.splice(
                    k + 1..k + 1,
                    [link].into_iter().chain(hole).chain([p, link]),
                );
            }
            write!(out, "{head}(pts").unwrap();
            for [x, y] in ring {
                write!(out, "(xy {x:.6} {y:.6})").unwrap()
            }
            writeln!(out, "))").unwrap();
        }
        out += rest;
        out.push('\n');
    }
    out
}
