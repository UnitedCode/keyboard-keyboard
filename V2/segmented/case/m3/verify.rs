//! Check cylindrical faces of the finished SolidCraft AP242 export. PCB
//! solids are in KiCad coordinates, tray and hardware in case coordinates.
include!("axes.rs");
use std::collections::HashMap;
fn refs(s: &str) -> impl Iterator<Item = usize> + '_ {
    s.split('#').skip(1).map(|t| {
        t.split(|c: char| !c.is_ascii_digit())
            .next()
            .unwrap()
            .parse()
            .unwrap()
    })
}
fn point(s: &str) -> V {
    let mut f = s
        .split_once("',(")
        .unwrap()
        .1
        .trim_end_matches([')', ';'])
        .split(',');
    std::array::from_fn(|_| f.next().unwrap().parse().unwrap())
}
fn main() {
    let step = std::fs::read_to_string(std::env::args().nth(1).unwrap()).unwrap();
    let t: HashMap<usize, _> = step
        .lines()
        .filter_map(|l| l.strip_prefix('#')?.split_once('='))
        .map(|(k, v)| (k.parse().unwrap(), v))
        .collect();
    let cylinders = |name: &str| {
        let prefix = format!("MANIFOLD_SOLID_BREP('{name}',");
        let root = t.values().find(|v| v.starts_with(&prefix)).unwrap();
        let shell = t[&refs(root).next().unwrap()];
        refs(shell)
            .filter_map(|id| {
                let surf = t[&refs(t[&id]).last().unwrap()];
                if !surf.starts_with("CYLINDRICAL_SURFACE(") {
                    return None;
                }
                let mut ax = refs(t[&refs(surf).next().unwrap()]);
                let r = surf
                    .rsplit_once(',')
                    .unwrap()
                    .1
                    .trim_end_matches([')', ';'])
                    .parse::<f64>()
                    .unwrap();
                Some((
                    r,
                    point(t[&ax.next().unwrap()]),
                    point(t[&ax.next().unwrap()]),
                ))
            })
            .collect::<Vec<_>>()
    };
    let tray = cylinders("Curved tray");
    let rows = rows();
    let mut worst = 0f64;
    let (_, center, _) = *tray.iter().find(|v| (v.0 - 266.985).abs() < 1e-5).unwrap();
    let mut tip = 10f64;
    let mut count = 0;
    for (i, h, _, _, x, y) in seats() {
        let row = rows[i - 1];
        let pcb = cylinders(&format!("row-{i}_PCB"));
        let screw = cylinders(&format!("R{i}-{h} SNS-M3-5-SD"));
        let washer = cylinders(&format!("R{i}-{h} insulator"));
        for (group, r, local) in [
            (&pcb, 1.6, true),
            (&tray, 1.5, false),
            (&tray, 2.1, false),
            (&screw, 1.5, false),
            (&screw, 2.25, false),
            (&washer, 1.6, false),
            (&washer, 2.25, false),
        ] {
            let d = group
                .iter()
                .filter(|(radius, _, _)| (radius - r).abs() < 1e-5)
                .map(|&(_, p, a)| {
                    let [u, v, _] = if local {
                        [p[0], -p[1], p[2]]
                    } else {
                        row.local(p)
                    };
                    let cos = if local {
                        a[2]
                    } else {
                        a[2] * row.c - a[1] * row.s
                    };
                    if cos.abs() < 0.99999999 {
                        return f64::INFINITY;
                    }
                    (x - u).hypot(y - v)
                })
                .fold(f64::INFINITY, f64::min);
            assert!(d < 0.001, "{i} {h} r={r} offset={d}");
            worst = worst.max(d);
            count += 1;
        }
        let [_, cy, cz] = row.local(center);
        tip = tip
            .min(cz - (266.985f64.powi(2) - ((cy - y).abs() - 1.5).max(0.).powi(2)).sqrt() - 4.755);
    }
    assert_eq!(count, 315);
    assert!(tip > 0.5);
    println!("{} cylindrical matches. Max center error {:.6} mm. Minimum screw tip below tray face {:.4} mm.",count,worst,tip);
}
