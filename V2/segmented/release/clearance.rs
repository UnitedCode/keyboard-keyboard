// Nearest points of disjoint triangles occur at vertex/face or edge/edge pairs.
// Check all ten LRA envelopes against solids AND meshes in the unshifted chord export.
use super::*;
fn norm(a: P) -> f64 {
    dot(a, a).sqrt()
}
fn plus(a: P, b: P, t: f64) -> P {
    std::array::from_fn(|i| a[i] + t * b[i])
}
fn distance(a: Tri, b: Tri, mut best: f64) -> f64 {
    if (0..3).any(|i| a.min[i] > b.max[i] + best || b.min[i] > a.max[i] + best) {
        return best;
    }
    if pierce(a, b) || pierce(b, a) {
        return 0.;
    }
    for (t, u) in [(a, b), (b, a)] {
        let d = diff(u.p[1], u.p[0]);
        let e = diff(u.p[2], u.p[0]);
        let n = cross(d, e);
        let nn = dot(n, n);
        for i in 0..3 {
            let p = t.p[i];
            let q = diff(p, u.p[0]);
            if nn > 1e-24 {
                let s = dot(n, cross(q, e));
                let r = dot(n, cross(d, q));
                if s >= 0. && r >= 0. && s + r <= nn {
                    best = best.min(dot(q, n).abs() / nn.sqrt());
                }
            }
            let l = diff(t.p[(i + 1) % 3], p);
            for j in 0..3 {
                let w = diff(p, u.p[j]);
                let m = diff(u.p[(j + 1) % 3], u.p[j]);
                let mm = dot(m, m);
                if mm > 0. {
                    best = best.min(norm(plus(w, m, (-dot(w, m) / mm).clamp(-1., 0.))))
                }
                let n = cross(l, m);
                let nn = dot(n, n);
                if nn > 1e-24 {
                    let s = dot(n, cross(m, w)) / nn;
                    let r = dot(n, cross(l, w)) / nn;
                    if (0.0..=1.).contains(&s) && (0.0..=1.).contains(&r) {
                        best = best.min(dot(w, n).abs() / nn.sqrt());
                    }
                }
            }
        }
    }
    best
}
fn id(n: &str) -> Option<&str> {
    if n == "Haptic" {
        Some("1L")
    } else if n.starts_with("Haptic (") {
        n.trim_end_matches(')').rsplit_once(' ').map(|s| s.1)
    } else {
        None
    }
}
pub fn audit(parts: &[(&str, Vec<Tri>)]) {
    let shell = parts.iter().any(|(n, _)| *n == "Upper frame");
    let mut count = 0;
    let mut ok = true;
    for (name, ts) in parts.iter().filter(|(n, _)| id(n).is_some()) {
        count += 1;
        let mut expanded = ts.clone();
        expanded.extend(lead(ts));
        let ts = &expanded;
        let mut near = [(65.0, ""); 6];
        let lo: P =
            std::array::from_fn(|i| ts.iter().map(|t| t.min[i]).fold(f64::INFINITY, f64::min));
        let hi: P = std::array::from_fn(|i| {
            ts.iter()
                .map(|t| t.max[i])
                .fold(f64::NEG_INFINITY, f64::max)
        });
        for (n, other) in parts {
            if name == n
                || *n == "Part 2 (2)"
                || matches!(*n, "FFC-1" | "FFC-2" | "FFC-3" | "FFC-4" | "FFC-5")
            {
                continue;
            }
            let k = if n.starts_with("PCB mounting screws") {
                0
            } else if matches!(
                *n,
                "Left playing area" | "Right playing area" | "Drum and settings"
            ) {
                1
            } else if n.starts_with("SOT-23-3") {
                2
            } else if *n == "Upper frame" {
                4
            } else if *n == "Base" {
                5
            } else {
                3
            };
            let mut gap = near[k].0;
            for &u in other {
                if (0..3).any(|i| lo[i] > u.max[i] + gap || u.min[i] > hi[i] + gap) {
                    continue;
                }
                for &t in ts {
                    gap = distance(t, u, gap)
                }
            }
            if gap < near[k].0 {
                near[k] = (gap, n)
            }
        }
        let lid = if shell {
            format!("  lid {:.3}", near[4].0)
        } else {
            String::new()
        };
        println!(
            "{}   screws {:.3}   holder {:.3}   Hall {:.3}   base {:.3}{lid}   other {:.3} {}",
            id(name).unwrap(),
            near[0].0,
            near[1].0,
            near[2].0,
            near[5].0,
            near[3].0,
            near[3].1
        );
        ok &= near[1].0 < 1.;
        ok &= (0..6)
            .filter(|&i| i != 4 || shell)
            .all(|i| near[i].0 >= 0.5 && near[i].0 < 65.);
    }
    assert_eq!(count, 10);
    assert!(ok, "Check LRA spacing or missing body");
}
// Reserve a 3 mm wide, full-height terminal extension to six mm rearward.
fn lead(ts: &[Tri]) -> Vec<Tri> {
    let mut points: Vec<P> = ts.iter().flat_map(|t| t.p).collect();
    points.sort_by(|a, b| a.partial_cmp(b).unwrap());
    points.dedup();
    assert_eq!(points.len(), 8);
    let center: P = std::array::from_fn(|i| points.iter().map(|p| p[i]).sum::<f64>() / 8.);
    let edge = points
        .iter()
        .copied()
        .find(|&p| p[0] == points[0][0] && (norm(diff(p, points[0])) - 9.).abs() < 0.001)
        .unwrap();
    let axis = diff(edge, points[0]).map(|n| n / 9.);
    let mut out = ts.to_vec();
    for t in &mut out {
        for p in &mut t.p {
            let v = dot(diff(*p, center), axis);
            *p = plus(*p, axis, 5.25 - v * 5. / 6.);
            p[0] = center[0] + (p[0] - center[0]) / 3.;
        }
        for i in 0..3 {
            t.min[i] = t.p.iter().map(|p| p[i]).fold(f64::INFINITY, f64::min);
            t.max[i] = t.p.iter().map(|p| p[i]).fold(f64::NEG_INFINITY, f64::max);
        }
    }
    out
}
