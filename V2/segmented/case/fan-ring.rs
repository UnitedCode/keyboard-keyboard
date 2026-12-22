//! Fan seat test piece. Build from V2/segmented, dimensions in mm.
//! Four short locating lips leave corners open for motor lead exit.
//! No assumption about the unmodeled grille clip preload.
use std::{collections::BTreeMap, fs};
const OUTER: f32 = 24.8;
const BORE: f32 = 12.;
const SEAT: f32 = 12.75;
const LIP: f32 = 1.5;
const FLOOR: f32 = 1.6;
const TOP: f32 = 4.6;
const N: usize = 128;
type Point = [f32; 3];
fn sub(a: Point, b: Point) -> Point {
    std::array::from_fn(|i| a[i] - b[i])
}
fn cross(a: Point, b: Point) -> Point {
    std::array::from_fn(|i| a[(i + 1) % 3] * b[(i + 2) % 3] - a[(i + 2) % 3] * b[(i + 1) % 3])
}
fn main() {
    let mut faces = Vec::new();
    let mut quad = |a, b, c, d| {
        faces.push([a, b, c]);
        faces.push([a, c, d]);
    };
    let v = |i: usize, r: usize, z: f32| {
        let (s, c) = (std::f32::consts::TAU * ((i % N) as f32 / N as f32)).sin_cos();
        let d = match r {
            0 => BORE,
            1 => SEAT / s.abs().max(c.abs()),
            2 => (SEAT + LIP) / s.abs().max(c.abs()),
            3 => OUTER,
            _ => unreachable!(),
        };
        [d * c, d * s, z]
    };
    let raised = |i: usize| !(5..27).contains(&(i % 32));
    for i in 0..N {
        let j = i + 1;
        let h = if raised(i) { TOP } else { FLOOR };
        for r in 0..3 {
            let z = if r == 1 { h } else { FLOOR };
            quad(v(i, r, z), v(i, r + 1, z), v(j, r + 1, z), v(j, r, z));
            quad(v(i, r, 0.), v(j, r, 0.), v(j, r + 1, 0.), v(i, r + 1, 0.));
        }
        for (r, lower, upper) in [(0, FLOOR, 0.), (3, 0., FLOOR), (1, h, FLOOR), (2, FLOOR, h)] {
            if lower != upper {
                quad(
                    v(i, r, lower),
                    v(j, r, lower),
                    v(j, r, upper),
                    v(i, r, upper),
                );
            }
        }
        if raised(i) != raised(j) {
            let (a, b) = if raised(i) { (2, 1) } else { (1, 2) };
            quad(v(j, a, FLOOR), v(j, b, FLOOR), v(j, b, TOP), v(j, a, TOP));
        }
    }
    let mut record = vec![0u8; 80];
    record.extend((faces.len() as u32).to_le_bytes());
    let mut edges = BTreeMap::new();
    let mut volume = 0.;
    for [a, b, c] in faces {
        for (p, q) in [(a, b), (b, c), (c, a)] {
            let pair = (p.map(f32::to_bits), q.map(f32::to_bits));
            assert!(edges.insert(pair, ()).is_none(), "overlapping edge");
        }
        let n = cross(sub(b, a), sub(c, a));
        let len = n[0].hypot(n[1]).hypot(n[2]);
        assert!(len > 0.001);
        volume += n.into_iter().zip(a).map(|(m, x)| m * x / 6.).sum::<f32>();
        for p in [n.map(|x| x / len), a, b, c] {
            for x in p {
                record.extend(x.to_le_bytes());
            }
        }
        record.extend([0u8; 2]);
    }
    assert!(edges.keys().all(|&(p, q)| edges.contains_key(&(q, p))));
    assert!((2400.0..2800.0).contains(&volume));
    let depth = fs::read_to_string("case/basket.tsv").unwrap();
    let gap = depth
        .lines()
        .nth(18)
        .unwrap()
        .split_once('\t')
        .unwrap()
        .1
        .parse::<f32>()
        .unwrap()
        - FLOOR
        - 0.30
        - 10.;
    assert!(gap > 2.);
    println!("Closed mesh, volume {volume:.1} mm³, nominal corner clearance {gap:.3} mm");
    fs::write("case/fan-ring.stl", record).unwrap();
}
