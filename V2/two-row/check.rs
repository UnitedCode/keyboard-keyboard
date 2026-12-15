//! Check exported schematic nets and panel datums, then pose two unbent KiCad meshes.
#[path = "../analysis/stack.rs"]
mod stack;
use stack::{MID, RADIUS as R};
mod support;
use std::{
    collections::{BTreeMap, HashMap},
    env, fs,
    path::Path,
};
type Pt = (f64, f64);
type Points = BTreeMap<String, Pt>;
const V: &str = "+3V3";
const G: &str = "GND";
fn num(s: &str) -> f64 {
    s.parse().unwrap()
}
fn field<'a>(s: &'a str, tag: &str) -> &'a str {
    s.split_once(tag).unwrap().1.split('"').next().unwrap()
}
fn at(s: &str, tag: &str) -> Pt {
    let mut a = s
        .split_once(tag)
        .unwrap()
        .1
        .split(')')
        .next()
        .unwrap()
        .split_whitespace();
    (num(a.next().unwrap()), num(a.next().unwrap()))
}
fn locations(s: &str) -> Points {
    let mut out = Points::new();
    for fp in s.split("\n\t(footprint \"").skip(1) {
        let r = field(fp, "(property \"Reference\" \"");
        assert!(out.insert(r.to_owned(), at(fp, "(at ")).is_none());
    }
    out
}
fn verify(row: usize, net: &str, board: &str, channels: &str, base: &Points) -> f64 {
    let mut actual = BTreeMap::new();
    let mut n = "";
    for line in net.lines().map(str::trim) {
        if line.starts_with("(net (code ") {
            n = field(line, "(name \"");
        }
        if line.starts_with("(node (ref ") {
            let pin = format!("{}.{}", field(line, "(ref \""), field(line, "(pin \""));
            assert!(actual.insert(pin, n).is_none());
        }
    }
    let pins = actual.len();
    let mut check =
        |name: &str, expected: &str| assert_eq!(actual.remove(name), Some(expected), "{name}");
    for (i, n) in [
        G, V, V, G, "SEL0", "SEL1", "SEL2", G, "ADC0", "ADC1", "ADC2", G,
    ]
    .iter()
    .enumerate()
    {
        check(&format!("J1.{}", i + 1), n)
    }
    check("J1.MP", G);
    let fp = locations(board);
    let ids: Vec<usize> = if row == 2 {
        (15..=29).chain(74..=76).chain(85..=88).collect()
    } else {
        (30..=43).chain(89..=92).collect()
    };
    let mut order = ids.iter();
    let mut lines = channels.lines().skip(1);
    let mut mean = 0.;
    for bank in 0..3 {
        let am = format!("AM{}", bank + 1);
        for (p, n) in [
            (6, G),
            (7, G),
            (8, G),
            (9, "SEL2"),
            (10, "SEL1"),
            (11, "SEL0"),
            (16, V),
        ] {
            check(&format!("{am}.{p}"), n);
        }
        check(&format!("{am}.3"), &format!("ADC{bank}"));
        check(&format!("C{}.1", 201 + bank), V);
        check(&format!("C{}.2", 201 + bank), G);
        let count = if row == 2 {
            [8, 7, 7][bank]
        } else {
            [7, 7, 4][bank]
        };
        for (ch, p) in [13, 14, 15, 12, 1, 5, 2, 4].into_iter().enumerate() {
            let input = format!("{am}.{p}");
            if ch >= count {
                check(&input, G);
                continue;
            }
            let i = *order.next().unwrap();
            let he = format!("HE{i}");
            let mx = format!("MX{i}");
            check(&input, &he);
            check(&format!("{he}.1"), V);
            check(&format!("{he}.2"), &he);
            check(&format!("{he}.3"), G);
            for (c, source) in [(i * 2 - 1, V), (i * 2, &he)] {
                check(&format!("C{c}.1"), source);
                check(&format!("C{c}.2"), G);
            }
            let (x, y) = fp[&mx];
            let (u, v) = fp[&he];
            assert_eq!(fp[&mx], base[&mx]);
            assert_eq!(fp[&he], base[&he]);
            assert_eq!(
                lines.next().unwrap(),
                format!("{row}\t{bank}\t{ch}\t{i}\t{x:.6}\t{y:.6}\t{u:.6}\t{v:.6}")
            );
            mean -= y;
        }
    }
    assert!(order.next().is_none() && lines.next().is_none() && actual.is_empty());
    let holes = if row == 2 { 19..=20 } else { 21..=28 };
    assert_eq!(fp.len(), ids.len() * 4 + holes.clone().count() + 7);
    for i in holes {
        let key = format!("H{i}");
        assert_eq!(fp[&key], base[&key])
    }
    let rect = board.split_once("\n\t(gr_rect").unwrap().1;
    let (x0, y0) = at(rect, "(start ");
    let (x1, y1) = at(rect, "(end ");
    let mid = -(y0 + y1) / 2.;
    assert!((mid - mean / ids.len() as f64).abs() < 0.000001);
    assert_eq!((x0, x1), (-35.21573, 411.82427));
    assert!((y1 - y0 - 19.2).abs() < 1e-6);
    assert!(board.contains("(general\n\t\t(thickness 1)"));
    assert!(board.matches("(filled_polygon").count() >= 2);
    println!(
        "Row {row}   {} keys   {pins} pins   tilt {:.4}°",
        ids.len(),
        ((mid - MID) / R).to_degrees()
    );
    mid
}
// +Y toward the rear, +Z toward the keycap. Place tangent planes on the PCB neutral arc.
fn pose([x, y, z]: [f64; 3], mid: f64) -> [f32; 3] {
    let (s, c) = ((mid - MID) / R).sin_cos();
    let r = R + 0.5 - z / 0.91;
    [
        x as f32,
        (MID + r * s + (y - mid) * c) as f32,
        (R - r * c + (y - mid) * s) as f32,
    ]
}
fn mesh(stl: &str, mid: f64, out: &mut Vec<u8>) {
    let mut pts = vec![];
    for v in stl.lines().filter_map(|s| s.trim().strip_prefix("vertex ")) {
        let mut a = v.split_whitespace().map(num);
        let p = std::array::from_fn(|_| a.next().unwrap());
        assert!((p[2] == 0. || p[2] == 0.91) && (p[1] - mid).abs() < 9.601);
        pts.push(pose(p, mid));
    }
    assert!(pts.len() > 1000 && pts.len().is_multiple_of(3));
    triangles(&pts, out);
}
fn triangles(pts: &[[f32; 3]], out: &mut Vec<u8>) {
    let mut edges = HashMap::new();
    for t in pts.chunks_exact(3) {
        let mut normal = [0.; 3];
        for i in 0..3 {
            let (j, k) = ((i + 1) % 3, (i + 2) % 3);
            let (a, b) = (t[i].map(f32::to_bits), t[j].map(f32::to_bits));
            edges.entry((a.min(b), a.max(b))).or_insert([0, 0])[usize::from(a < b)] += 1;
            normal[i] = (t[1][j] - t[0][j]) * (t[2][k] - t[0][k])
                - (t[1][k] - t[0][k]) * (t[2][j] - t[0][j]);
        }
        let len = normal[0].hypot(normal[1]).hypot(normal[2]);
        assert!(len > 0.);
        for x in [normal.map(|n| n / len), t[0], t[1], t[2]]
            .into_iter()
            .flatten()
        {
            out.extend(x.to_le_bytes())
        }
        out.extend([0; 2]);
    }
    assert!(edges.values().all(|e| *e == [1, 1]));
}
fn main() {
    let input = env::args()
        .nth(1)
        .expect("pass directory with net2.net, net3.net, flat2.stl, flat3.stl");
    let parent = locations(&fs::read_to_string("../keyboard-v2.kicad_pcb").unwrap());
    let mut out = vec![0; 84];
    let mut rails = vec![0; 84];
    let mut drawing = support::start();
    let mut spacing = 0.;
    for row in [2, 3] {
        let d = format!("row-{row}");
        let board = fs::read_to_string(format!("{d}/{d}.kicad_pcb")).unwrap();
        let tsv = fs::read_to_string(format!("{d}/channels.tsv")).unwrap();
        let net = fs::read_to_string(Path::new(&input).join(format!("net{row}.net"))).unwrap();
        let mid = verify(row, &net, &board, &tsv, &parent);
        support::add(row, mid, &locations(&board), &mut rails, &mut drawing);
        spacing += if row == 2 { mid } else { -mid };
        mesh(
            &fs::read_to_string(Path::new(&input).join(format!("flat{row}.stl"))).unwrap(),
            mid,
            &mut out,
        );
    }
    let h = spacing / (2. * R);
    let gap = 2. * ((R - 0.5) * h.sin() - 9.6 * h.cos());
    assert!(gap > 1.3);
    let faces = ((out.len() - 84) / 50) as u32;
    out[80..84].copy_from_slice(&faces.to_le_bytes());
    println!(
        "{} faces   {:.4}° relative   {:.4} mm closest edge gap",
        faces,
        (2. * h).to_degrees(),
        gap
    );
    fs::write("pair-fit.stl", out).unwrap();
    let faces = ((rails.len() - 84) / 50) as u32;
    rails[80..84].copy_from_slice(&faces.to_le_bytes());
    fs::write("support-fit.stl", rails).unwrap();
    fs::write("support.svg", drawing + "</svg>\n").unwrap();
}
