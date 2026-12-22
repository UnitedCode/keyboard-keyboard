//! Check cylindrical faces of the finished SolidCraft AP242 export. PCB
//! solids are in KiCad coordinates, tray and hardware in case coordinates.
include!("axes.rs");
#[allow(dead_code)]
mod hardware;
use hardware::*;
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
        if name.ends_with(PART) {
            // Two cylinders, three external planes, socket walls and the floor.
            assert_eq!(
                refs(shell).count(),
                if TOP { 9 } else { 12 },
                "check drive socket on {name}"
            );
        }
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
    let mut remaining = f64::INFINITY;
    for (i, h, _, _, x, y) in seats() {
        let row = rows[i - 1];
        let pcb = cylinders(&format!("row-{i}_PCB"));
        assert_eq!(
            pcb.iter()
                .filter(|v| (v.0 - DRILL / 2.).abs() < 1e-5)
                .count(),
            9
        );
        let screw = cylinders(&format!("R{i}-{h} {PART}"));
        let washer = cylinders(&format!("R{i}-{h} {NUT}"));
        let mut surfaces = vec![
            (&pcb, DRILL / 2., true),
            (&tray, if TOP { DRILL / 2. } else { MAJOR / 2. }, false),
            (&tray, 2.1, false),
            (&screw, MAJOR / 2., false),
            (&screw, HEAD / 2., false),
            (&washer, BORE / 2., false),
            (&washer, RING / 2., false),
        ];
        if TOP {
            surfaces.push((&tray, 1.7, false));
        }
        for (group, r, local) in surfaces {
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
            if local {
                // A 0.05 mm diametral drill shortfall and 0.15 mm net
                // axis shift are assumptions for this manufacturing screen.
                remaining = remaining.min((DRILL - 0.05 - MAJOR) / 2. - d - 0.15);
            }
            count += 1;
        }
        let [_, cy, cz] = row.local(center);
        let (rad, z) = if TOP {
            (HEAD / 2., BASE + HEIGHT)
        } else {
            (MAJOR / 2., 4.755)
        };
        tip =
            tip.min(cz - (266.985f64.powi(2) - ((cy - y).abs() - rad).max(0.).powi(2)).sqrt() - z);
    }
    assert_eq!(count, if TOP { 360 } else { 315 });
    assert!(tip > if TOP { 0.15 } else { 0.5 });
    assert!(remaining > 0.);
    println!(
        "{PART}: {DRILL} mm PCB holes, {:.3} mm minimum radial clearance at assumed limits.",
        remaining
    );
    println!("{count} cylindrical matches. Max center error {worst:.6} mm. Minimum depth of screw {} below tray face {tip:.4} mm.", if TOP {"head"} else {"tip"});
}
