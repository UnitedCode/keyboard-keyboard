//! Clip triangles to each hardware slab before measuring radial gaps. The STEP check covers the mating faces.
include!("axes.rs");
use std::{
    fs::File,
    io::{BufRead, BufReader},
};
fn radial(poly: &[V], lo: f64, hi: f64) -> f64 {
    let mut q = poly.to_vec();
    for (h, sign) in [(lo, 1.), (hi, -1.)] {
        if q.is_empty() {
            return 1e5;
        }
        let mut a = *q.last().unwrap();
        let mut out = vec![];
        for b in q {
            if ((a[2] - h) * sign >= 0.) != ((b[2] - h) * sign >= 0.) {
                let t = (h - a[2]) / (b[2] - a[2]);
                out.push(std::array::from_fn(|i| a[i] + t * (b[i] - a[i])));
            }
            if (b[2] - h) * sign >= 0. {
                out.push(b)
            }
            a = b;
        }
        q = out;
    }
    if q.is_empty() {
        return 1e5;
    }
    let mut a = *q.last().unwrap();
    let mut d = 1e5f64;
    let mut inside = false;
    for b in q {
        let (u, v) = (b[0] - a[0], b[1] - a[1]);
        let t = (-(a[0] * u + a[1] * v) / (u * u + v * v).max(1e-24)).clamp(0., 1.);
        d = d.min((a[0] + t * u).hypot(a[1] + t * v));
        if (a[1] > 0.) != (b[1] > 0.) && a[0] - a[1] * u / v > 0. {
            inside = !inside
        }
        a = b;
    }
    if inside {
        0.
    } else {
        d
    }
}
fn main() {
    let rows = rows();
    let holes = seats();
    let mut pts = vec![[0.; 3]];
    let mut obj = String::new();
    let mut res = vec![
        [
            (10., String::new()),
            (10., String::new()),
            (10., String::new())
        ];
        45
    ];
    let mut pcb_radius = [1e5f64; 45];
    for line in BufReader::new(File::open(std::env::args().nth(1).unwrap()).unwrap()).lines() {
        let l = line.unwrap();
        if let Some(o) = l.strip_prefix("o ") {
            obj = o.to_string()
        }
        if let Some(p) = l.strip_prefix("v ") {
            let mut f = p.split_whitespace();
            pts.push(std::array::from_fn(|_| f.next().unwrap().parse().unwrap()))
        }
        if let Some(p) = l.strip_prefix("f ") {
            if obj.contains("SNS-M3-5-SD") || obj.contains(" insulator") {
                continue;
            }
            let mut it = p.split_whitespace();
            let tri: [V; 3] = std::array::from_fn(|_| {
                pts[it
                    .next()
                    .unwrap()
                    .split('/')
                    .next()
                    .unwrap()
                    .parse::<usize>()
                    .unwrap()]
            });
            assert!(it.next().is_none());
            let mn = tri.iter().map(|t| t[0]).fold(1e5, f64::min);
            let mx = tri.iter().map(|t| t[0]).fold(-1e5, f64::max);
            for (j, &(i, _, _, _, x, y)) in holes.iter().enumerate() {
                let r = rows[i - 1];
                if mn > x + r.t[0] + 12. || mx < x + r.t[0] - 12. {
                    continue;
                }
                let q = tri.map(|t| {
                    let [a, b, c] = r.local(t);
                    [a - x, b - y, c]
                });
                if q.iter().all(|p| p[1] > 12.)
                    || q.iter().all(|p| p[1] < -12.)
                    || q.iter().all(|p| p[2] > 5.)
                    || q.iter().all(|p| p[2] < -14.)
                {
                    continue;
                }
                if obj == "Curved tray" {
                    continue;
                }
                if obj.starts_with("row-") && obj.contains("_PCB") && obj == format!("row-{i}_PCB")
                {
                    pcb_radius[j] = pcb_radius[j].min(radial(&q, 0.05, 0.85));
                    continue;
                }
                for (n, (lo, hi, rad)) in [
                    (-3.245, -0.045, 2.25),
                    (-0.045, 4.755, 1.5),
                    (0.955, 4.65, 2.1),
                ]
                .into_iter()
                .enumerate()
                {
                    let d = radial(&q, lo, hi) - rad;
                    if d < res[j][n].0 {
                        res[j][n] = (d, obj.clone())
                    }
                }
            }
        }
    }
    println!("row,hole,old_x,old_y,new_x,new_y,head_gap_mm,nearest_to_head,shaft_gap_excluding_own_pcb_and_tray_mm,boss_gap_mm,pcb_mesh_radius_mm");
    for (j, (i, h, a, b, x, y)) in holes.iter().enumerate() {
        let [e, f, g] = &res[j];
        assert!(
            e.0 > 0. && f.0 > 0. && g.0 > 0. && (1.55..=1.601).contains(&pcb_radius[j]),
            "Check row {i} {h}"
        );
        println!(
            "{i},{h},{a},{b},{x},{y},{:.4},\"{}\",{:.4},{:.4},{:.4}",
            e.0, e.1, f.0, g.0, pcb_radius[j]
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn face_straddling_axis_and_clipped_edge() {
        let face = [[-2., -2., -2.], [2., -2., 2.], [0., 2., 0.]];
        assert_eq!(radial(&face, -1., 1.), 0.);
        assert!((radial(&face, 0.5, 1.) - 0.5).abs() < 1e-8);
        assert!(radial(&face, 3., 4.) > 100.);
    }
    #[test]
    fn pattern_and_tilts() {
        let all = seats();
        let transforms = rows();
        assert_eq!(all.len(), 45);
        for (index, (i, h, _, _, x, y)) in all.iter().enumerate() {
            assert_eq!(*i, 1 + index / 9);
            assert_eq!(h, &format!("H{}", 1 + index % 9));
            if index % 9 > 0 {
                assert!((26.0..=68.0).contains(&(x - all[index - 1].4)))
            }
            let t = transforms[i - 1];
            let p = t.local(t.world(*x, *y, 0.955));
            assert!((p[0] - x).hypot(p[1] - y) < 1e-7 && (p[2] - 0.955).abs() < 1e-7);
        }
    }
}
