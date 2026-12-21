//! Hot track-only row drop. Use the routed trees, omit parallel pours and
//! ignore pad spreading. Assign loads along shortest resistance paths from
//! the ribbon contacts. All drops include shared branches.
use super::{groups, loc, nums, prop, quoted, sub};
use std::collections::BTreeMap;
type Point = (i32, i32, u8);
fn node(x: f64, y: f64, z: u8) -> Point {
    ((1e3 * x).round() as i32, (1e3 * y).round() as i32, z)
}
fn layer(s: &str) -> u8 {
    u8::from(s.contains("\"B.Cu\""))
}
fn distance(p: Point, q: Point) -> f64 {
    ((p.0 - q.0) as f64).hypot((p.1 - q.1) as f64) / 1000.
}
pub fn estimate(board: &str, net: u8, deck: bool) -> [f64; 5] {
    let mut lines = vec![];
    let mut pads = vec![];
    let mut links = vec![];
    let mut points = BTreeMap::new();
    let matches = |g: &str| nums(sub(g, "net ")).first() == Some(&(net as f64));
    for g in groups(board) {
        if g.starts_with("(segment") && matches(g) {
            let pt = |field| {
                let v = nums(sub(g, field));
                node(v[0], v[1], layer(sub(g, "layer ")))
            };
            let (a, b) = (pt("start "), pt("end "));
            points.insert(a, ());
            points.insert(b, ());
            lines.push((a, b, nums(sub(g, "width "))[0]));
        } else if g.starts_with("(via") && matches(g) {
            let (x, y) = loc(g);
            let a = node(x, y, 0);
            let b = node(x, y, 1);
            points.insert(a, ());
            points.insert(b, ());
            links.push((
                a,
                b,
                0.022 / (std::f64::consts::PI * nums(sub(g, "drill "))[0] * 0.020),
            ));
        } else if g.starts_with("(footprint") {
            let name = prop(g, "Reference");
            let at = nums(sub(g, "at "));
            let (s, c) = at.get(2).unwrap_or(&0.).to_radians().sin_cos();
            for p in groups(g)
                .into_iter()
                .filter(|p| p.starts_with("(pad ") && matches(p))
            {
                let (u, v) = loc(p);
                let x = at[0] + u * c + v * s;
                let y = at[1] - u * s + v * c;
                let pin = quoted(p);
                let via = p.contains("thru_hole");
                let a = node(x, y, layer(sub(p, "layers ")));
                if via {
                    points.insert(node(x, y, 1), ());
                    links.push((a, node(x, y, 1), 0.5));
                }
                points.insert(a, ());
                let source = if deck {
                    name == "U4"
                } else {
                    name.starts_with('J') && pin != "MP"
                };
                let row = if deck && name.len() == 3 && name.starts_with("J2") && pin != "MP" {
                    name[2..].parse::<usize>().unwrap_or_default()
                } else {
                    0
                };
                let load = if deck {
                    if row > 0 && row <= 5 {
                        [26.2, 27.4, 22.6, 25., 23.8][row - 1] / if net == 1 { 4. } else { 2. }
                    } else {
                        0.
                    }
                } else if name.starts_with("HE") {
                    1.2
                } else if name.starts_with("AM") && matches!(pin, "8" | "16") {
                    1. / 3.
                } else {
                    0.
                };
                pads.push((a, source, load, row, format!("{name}.{pin}")));
            }
        }
    }
    for (a, b, w) in lines {
        let mut v = vec![];
        for &p in points.keys().filter(|p| p.2 == a.2) {
            let t = distance(a, p);
            let d = distance(a, b);
            if (t + distance(b, p) - d).abs() < 0.00001 {
                v.push((t, p))
            } else if d > 0. {
                let along = ((p.0 - a.0) as f64 * (b.0 - a.0) as f64
                    + (p.1 - a.1) as f64 * (b.1 - a.1) as f64)
                    / 1e6
                    / d;
                let at = along.clamp(0., d);
                let gap = (t * t + at * at - 2. * along * at).max(0.).sqrt();
                if gap <= w * 0.5 {
                    let q = (
                        a.0 + ((b.0 - a.0) as f64 * at / d).round() as i32,
                        a.1 + ((b.1 - a.1) as f64 * at / d).round() as i32,
                        a.2,
                    );
                    v.push((at, q));
                    links.push((p, q, 0.022 / 0.035 * gap / 0.2));
                }
            }
        }
        v.sort_by(|a, b| a.0.total_cmp(&b.0));
        for pair in v.windows(2) {
            links.push((
                pair[0].1,
                pair[1].1,
                0.022 / 0.035 * (pair[1].0 - pair[0].0) / w,
            ))
        }
    }
    // Connect near-coincident pad centres to the route grid, including 0.05 mm rounding.
    for &p in points.keys() {
        for &q in points
            .keys()
            .filter(|q| q.2 == p.2 && **q > p && q.0 - p.0 <= 80)
        {
            if distance(p, q) < 0.08 {
                links.push((p, q, 0.25))
            }
        }
    }
    let mut best = BTreeMap::new();
    for (a, source, ..) in &pads {
        if *source {
            best.insert(*a, (0., *a, 0.));
        }
    }
    for _ in 0..points.len() {
        let mut change = false;
        for &(a, b, r) in &links {
            for (p, q) in [(a, b), (b, a)] {
                if let Some(&(d, _, _)) = best.get(&p) {
                    if best.get(&q).is_none_or(|t| t.0 > d + r) {
                        best.insert(q, (d + r, p, r));
                        change = true
                    }
                }
            }
        }
        if !change {
            break;
        }
    }
    let mut branch = BTreeMap::new();
    let mut total = 0f64;
    for &(mut p, _, i, _, ref rf) in &pads {
        if i == 0. {
            continue;
        }
        total += i;
        while p
            != best
                .get(&p)
                .unwrap_or_else(|| panic!("no path net {net} {rf} {p:?}"))
                .1
        {
            *branch.entry(p).or_insert(0.) += i;
            p = best[&p].1;
        }
    }
    assert!(
        if deck {
            (total - 125.).abs() < 0.001
        } else {
            (22.5..28.).contains(&total)
        },
        "{total}"
    );
    let mut worst = [0f64; 5];
    for (mut p, _, i, row, _) in pads {
        if i == 0. {
            continue;
        }
        let mut mv = 0.;
        while p != best[&p].1 {
            mv += branch[&p] * best[&p].2 / 1000.;
            p = best[&p].1;
        }
        let k = row.saturating_sub(1);
        worst[k] = worst[k].max(mv);
    }
    worst
}
