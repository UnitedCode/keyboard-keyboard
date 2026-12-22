//! Clip triangles to each hardware slab before measuring radial gaps. The STEP check covers the mating faces.
include!("axes.rs");
#[allow(dead_code)]
mod hardware;
use hardware::*;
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
// Rank bench test sites using board coordinates. Distance alone does not
// establish an acceptable magnetic field or a safe iron fastener location.
fn hall_sites(rows: &[Row], holes: &[(usize, String, f64, f64, f64, f64)]) -> String {
    use std::fmt::Write;
    let mut sensors = vec![];
    for (index, table) in [
        include_str!("../../row-1/channels.tsv"),
        include_str!("../../row-2/channels.tsv"),
        include_str!("../../row-3/channels.tsv"),
        include_str!("../../row-4/channels.tsv"),
        include_str!("../../row-5/channels.tsv"),
    ]
    .iter()
    .enumerate()
    {
        for line in table.lines().skip(1) {
            let fields: Vec<_> = line.split_whitespace().collect();
            let xy = |k: usize| fields[k].parse::<f64>().unwrap();
            let p = rows[index].world(xy(6), xy(7), 0.955);
            sensors.push((index + 1, fields[3], p));
        }
    }
    assert_eq!(sensors.len(), 100);
    let mut map = String::from("row,hole,nearest_sensor_row,key,axis_to_he_board_center_mm\n");
    for (i, h, _, _, x, y) in holes {
        let (d, r, k) = sensors
            .iter()
            .map(|&(r, k, p)| {
                let [a, b, _] = rows[i - 1].local(p);
                ((a - x).hypot(b - y), r, k)
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .unwrap();
        writeln!(map, "{i},{h},{r},{k},{d:.4}").unwrap();
    }
    map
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
            (10., String::new()),
            (10., String::new()),
            (10., String::new()),
            (10., String::new())
        ];
        45
    ];
    let mut pcb_radius = [1e5f64; 45];
    let mut access = vec![
        (
            10f64,
            std::collections::BTreeSet::new(),
            std::collections::BTreeSet::new()
        );
        45
    ];
    let slabs = if TOP {
        [
            (BASE, BASE + HEIGHT, HEAD / 2.),
            (-4.045, -0.045, RING / 2.),
            (0.955, 4.65, 2.1),
            (BASE - 0.1, BASE + HEIGHT + 0.1, HEAD / 2. + 0.2),
            (-4.145, -0.045, RING / 2. + 0.2),
            (0.955, 4.75, 2.30),
        ]
    } else {
        [
            (BASE, -0.045, RING / 2.),
            (-0.045, 4.755, MAJOR / 2.),
            (0.955, 4.65, 2.1),
            (BASE - 0.1, -0.045, RING / 2. + 0.2),
            (-0.045, 4.855, MAJOR / 2. + 0.15),
            (0.955, 4.75, 2.30),
        ]
    };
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
            if obj.contains(PART) || obj.ends_with(NUT) {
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
                    || q.iter().all(|p| p[2] > if TOP { 32. } else { 5. })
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
                if TOP && obj != "Upper frame" {
                    // With shell and caps off, screen a straight driver and
                    // the separate upward sweep of the entire screw head.
                    let d = radial(&q, BASE, 32.);
                    let (clear, nominal, expanded) = &mut access[j];
                    *clear = clear.min(d - 1.25);
                    if d < HEAD / 2. + 0.20 {
                        let label = obj
                            .rsplit('/')
                            .next()
                            .unwrap()
                            .trim_end_matches(')')
                            .to_string();
                        if d < HEAD / 2. {
                            nominal.insert(label.clone());
                        }
                        expanded.insert(label);
                    }
                }
                for (n, (lo, hi, rad)) in slabs.into_iter().enumerate() {
                    let d = radial(&q, lo, hi) - rad;
                    if d < res[j][n].0 {
                        res[j][n] = (d, obj.clone())
                    }
                }
            }
        }
    }
    let second = if TOP { "sleeve" } else { "shaft" };
    println!("row,hole,old_x,old_y,new_x,new_y,head_gap_mm,nearest_to_head,{second}_gap_mm,boss_gap_mm,pcb_mesh_radius_mm,expanded_head_gap_mm,expanded_{second}_gap_mm,expanded_boss_gap_mm");
    if TOP {
        use std::fmt::Write;
        let mut map =
            String::from("row,hole,driver_gap_mm,head_lift_margin_mm,head_lift_margin_after_0.20_mm,nominal_obstructions,expanded_obstructions\n");
        for ((i, h, ..), (gap, a, b)) in holes.iter().zip(access) {
            let lift = gap + 1.25 - HEAD / 2.;
            let margin = lift - 0.20;
            assert!(
                gap > 0.45 && margin > 0. && gap < 10. && a.is_empty() && b.is_empty(),
                "removal at {i} {h} {gap} {a:?} {b:?}"
            );
            writeln!(
                map,
                "{i},{h},{gap:.4},{lift:.4},{margin:.4},{},{}",
                a.into_iter().collect::<Vec<_>>().join(" "),
                b.into_iter().collect::<Vec<_>>().join(" ")
            )
            .unwrap();
        }
        std::fs::write("Service.csv", map).unwrap();
        std::fs::write("Hall-sites.csv", hall_sites(&rows, &holes)).unwrap();
    }
    for (j, (i, h, a, b, x, y)) in holes.iter().enumerate() {
        let [e, f, g, eh, es, eb] = &res[j];
        assert!(
            eh.0 > 0.
                && es.0 > 0.
                && eb.0 > 0.
                && (DRILL / 2. - 0.05..=DRILL / 2. + 0.001).contains(&pcb_radius[j]),
            "Check row {i} {h}"
        );
        println!(
            "{i},{h},{a},{b},{x},{y},{:.4},\"{}\",{:.4},{:.4},{:.4},{:.4},{:.4},{:.4}",
            e.0, e.1, f.0, g.0, pcb_radius[j], eh.0, es.0, eb.0
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[cfg(feature = "switch-side")]
    #[test]
    fn switch_side_spacing() {
        let all = seats();
        assert_eq!(
            all.iter()
                .filter(|(_, _, a, b, x, y)| a != x || b != y)
                .count(),
            36
        );
        let distances = hall_sites(&rows(), &all);
        assert_eq!(distances.lines().count(), 46);
        for site in distances.lines().skip(1) {
            // Regression bound for this layout only, not a magnetic limit.
            assert!(
                site.rsplit(',').next().unwrap().parse::<f64>().unwrap() >= 11.97,
                "{site}"
            );
        }
    }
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
