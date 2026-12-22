//! Local steady conduction comparison. See review/thermal.md for limitations.
//! All lengths in mm, conductances W/K. Run in V2/segmented with baseline PCB path.
#[allow(dead_code)]
mod layout;
use layout::{field, records, xy};
use std::{env, f64::consts::PI, fmt::Write, fs};
type Point = [f64; 2];
const CU: f64 = 385. / 1000.;
const CORE: f64 = 0.30 / 1000.;
const FR4: f64 = 1.04;
const FOIL: f64 = 0.060;
const WALL: f64 = 0.020;
struct Mesh {
    x: f64,
    y: f64,
    h: f64,
    w: usize,
    n: usize,
    copper: Vec<bool>,
    barrel: Vec<f64>,
    drill: Vec<bool>,
    source: Vec<f64>,
}
fn angle(s: &str) -> f64 {
    field(s, "(at ")
        .split_whitespace()
        .nth(2)
        .unwrap_or("0")
        .parse::<f64>()
        .unwrap()
        .to_radians()
}
fn num(s: &str, k: &str) -> f64 {
    field(s, k).parse().unwrap()
}
impl Mesh {
    fn new(x: f64, y: f64, h: f64) -> Self {
        let w = (24. / h).round() as usize;
        let n = w * (20. / h).round() as usize;
        Self {
            x,
            y,
            h,
            w,
            n,
            copper: vec![false; 2 * n],
            barrel: vec![0.; n],
            drill: vec![false; n],
            source: vec![0.; 2 * n],
        }
    }
    fn point(&self, i: usize) -> Point {
        [
            self.x + (i % self.w) as f64 * self.h + self.h / 2.,
            self.y + (i % self.n / self.w) as f64 * self.h + self.h / 2.,
        ]
    }
    // Even-odd scan conversion includes cutouts in KiCad's slit polygons.
    fn fill(&mut self, poly: &str) {
        let side = if field(poly, "(layer ") == "\"F.Cu\"" {
            0
        } else {
            self.n
        };
        let mut p: Vec<_> = records(poly, "(xy ").map(|a| xy(a, "(xy ")).collect();
        p.push(p[0]);
        for r in (0..self.n).step_by(self.w) {
            let y = self.point(r)[1];
            let mut edges = vec![];
            for pair in p.windows(2) {
                let ([a, b], [c, d]) = (pair[0], pair[1]);
                if (y < b) != (y < d) {
                    edges.push(a + (y - b) * (c - a) / (d - b));
                }
            }
            edges.sort_by(f64::total_cmp);
            assert_eq!(edges.len() % 2, 0);
            for pair in edges.chunks(2) {
                let col = |v: f64| (((v - self.x) / self.h - 0.5).ceil() as usize).min(self.w);
                self.copper[side + r + col(pair[0])..side + r + col(pair[1])].fill(true);
            }
        }
    }
    fn cells(&self, [x, y]: Point, dx: f64, dy: f64) -> impl Iterator<Item = usize> + use<> {
        let col = |v: f64| (((v - self.x) / self.h) as usize).min(self.w);
        let row = |v: f64| (((v - self.y) / self.h) as usize).min(self.n / self.w);
        let cols = col(x - dx)..col(x + dx + self.h);
        let w = self.w;
        (row(y - dy)..row(y + dy + self.h)).flat_map(move |j| cols.clone().map(move |i| j * w + i))
    }
    fn hole(&mut self, p: Point, d: f64, plated: bool) {
        let mut ring = vec![];
        for i in self.cells(p, d, d) {
            let [x, y] = self.point(i);
            let r = (x - p[0]).hypot(y - p[1]);
            if r < d / 2. {
                self.drill[i] = true;
            } else if plated && r < d / 2. + self.h {
                ring.push(i);
            }
        }
        for &i in &ring {
            self.barrel[i] += CU * PI * (d + WALL) * WALL / 1.2 / ring.len() as f64;
        }
    }
    fn read(&mut self, pcb: &str, part: &str) {
        for poly in records(pcb, "(filled_polygon") {
            self.fill(poly);
        }
        for seg in records(pcb, "(segment(") {
            let ([a, b], [c, d]) = (xy(seg, "(start "), xy(seg, "(end "));
            let r = num(seg, "(width ") / 2.;
            let k = if field(seg, "(layer ") == "\"F.Cu\"" {
                0
            } else {
                self.n
            };
            let (u, v) = (c - a, d - b);
            for i in self.cells(
                [(a + c) / 2., (b + d) / 2.],
                r + u.abs() / 2.,
                r + v.abs() / 2.,
            ) {
                let [x, y] = self.point(i);
                let t = (((x - a) * u + (y - b) * v) / (u * u + v * v)).clamp(0., 1.);
                if (x - a - t * u).hypot(y - b - t * v) <= r {
                    self.copper[k + i] = true;
                }
            }
        }
        for via in records(pcb, "(via(")
            .chain(records(pcb, "(via "))
            .chain(records(pcb, "(via\n"))
        {
            let p = xy(via, "(at ");
            let r = num(via, "(size ") / 2.;
            for i in self.cells(p, r, r) {
                let [x, y] = self.point(i);
                if (x - p[0]).hypot(y - p[1]) <= r {
                    self.copper[i] = true;
                    self.copper[i + self.n] = true;
                }
            }
            self.hole(p, num(via, "(drill "), true);
        }
        // DRC permits same-net via-in-pad. Screen each added drill against
        // the bounding rectangle of exposed lands independently of net ID.
        let extra: Vec<_> = records(pcb, "(via(")
            .filter(|v| v.contains("a76f836e-a556-4936-8ce0"))
            .collect();
        assert!(extra.is_empty() || extra.len() == 12);
        for fp in records(pcb, "(footprint \"") {
            let [x, y] = xy(fp, "(at ");
            let (s, c) = angle(fp).sin_cos();
            for pad in records(fp, "(pad \"") {
                let [a, b] = xy(pad, "(at ");
                let p = [x + a * c + b * s, y - a * s + b * c];
                let [dx, dy] = xy(pad, "(size ").map(|q| q / 2.);
                let radius = dx.max(dy) * 1.42;
                if self.cells(p, radius, radius).next().is_none() {
                    continue;
                }
                if pad.contains("(drill ") {
                    self.hole(p, num(pad, "(drill "), pad.contains(" thru_hole "));
                }
                let layers = field(pad, "(layers ");
                let both = layers.contains("*.Cu");
                if !layers.contains(".Cu") || pad.contains("np_thru_hole") {
                    continue;
                }
                let target = fp.contains(&format!("\"Reference\" \"{part}\""))
                    && match part {
                        "U60" => pad.starts_with("(pad \"5\"") || pad.starts_with("(pad \"6\""),
                        _ => pad.contains("\"GND\""),
                    };
                let r = if pad.contains("(roundrect_rratio ") {
                    num(pad, "(roundrect_rratio ") * 2. * dx.min(dy)
                } else if pad.contains(" circle") || pad.contains(" oval") {
                    dx.min(dy)
                } else {
                    0.
                };
                let (sn, cs) = angle(pad).sin_cos();
                if layers.contains("Mask") {
                    for v in &extra {
                        let [vx, vy] = xy(v, "(at ");
                        let (u, w) = (vx - p[0], vy - p[1]);
                        let gap = ((u * cs - w * sn).abs() - dx)
                            .max(0.)
                            .hypot(((u * sn + w * cs).abs() - dy).max(0.))
                            - num(v, "(drill ") / 2.;
                        assert!(gap >= 0.24, "via {vx} {vy} near {p:?}, drill gap {gap}");
                    }
                }
                let mut src = vec![];
                for i in self.cells(p, radius, radius) {
                    let [qx, qy] = self.point(i);
                    let (u, v) = (qx - p[0], qy - p[1]);
                    let du = ((u * cs - v * sn).abs() - dx + r).max(0.);
                    let dv = ((u * sn + v * cs).abs() - dy + r).max(0.);
                    if du.hypot(dv) > r + 1e-9 {
                        continue;
                    }
                    if both || layers.contains("F.Cu") {
                        self.copper[i] = true;
                    }
                    if both || layers.contains("B.Cu") {
                        self.copper[i + self.n] = true;
                    }
                    if target {
                        src.push(i);
                    }
                }
                if target {
                    assert!(!src.is_empty());
                    let power = if part == "U60" { 0.5 } else { 0.25 };
                    for &i in &src {
                        self.source[i] += power / src.len() as f64;
                    }
                }
            }
        }
        assert!((self.source.iter().sum::<f64>() - 1.).abs() < 1e-9);
        for i in 0..self.n {
            if self.drill[i] {
                self.copper[i] = false;
                self.copper[i + self.n] = false;
            }
        }
    }
}

// Each row stores the three links to predecessors and the diagonal.
// Solve with incomplete Cholesky preconditioned conjugate gradients.
fn dot(x: &[f64], y: &[f64]) -> f64 {
    x.iter().zip(y).map(|(a, b)| a * b).sum()
}
fn solve(m: &Mesh) -> (f64, f64, f64, Vec<f64>) {
    let areas: Vec<_> = include_str!("../case/recess/contact.tsv")
        .lines()
        .skip(1)
        .map(|l| {
            let v: Vec<f64> = l.split_whitespace().map(|t| t.parse().unwrap()).collect();
            (v[0], v[1], v[2], v[3], v[5])
        })
        .collect();
    let n = m.n * 2;
    let mut sink = vec![0.; n];
    let mut a = vec![[0.; 4]; n];
    let offset = [1, m.w, m.n];
    for i in 0..n {
        let [x, y] = m.point(i);
        if i >= m.n && !m.drill[i - m.n] {
            for &(l, r, t, b, gap) in &areas {
                if x >= l && x < r && y >= t && y < b {
                    sink[i] = 1.3e-3 * 0.85 * m.h * m.h / gap;
                }
            }
            a[i][3] += sink[i];
        }
        for (k, d) in offset.into_iter().enumerate() {
            if i < d || k == 0 && i % m.w == 0 || k == 1 && i % m.n < m.w {
                continue;
            }
            let j = i - d;
            let core = if m.drill[i % m.n] || m.drill[j % m.n] {
                0.026 / 1000.
            } else {
                CORE
            };
            let g = if k == 2 {
                core * m.h * m.h / FR4 + m.barrel[i - m.n]
            } else {
                core * FR4 / 2.
                    + if m.copper[i] && m.copper[j] {
                        CU * FOIL
                    } else {
                        0.
                    }
            };
            a[i][k] = g;
            a[i][3] += g;
            a[j][3] += g;
        }
    }
    let mut inv = vec![0.; n];
    for i in 0..n {
        let mut v = a[i][3];
        for (k, d) in offset.into_iter().enumerate() {
            if i >= d {
                v -= a[i][k].powi(2) * inv[i - d];
            }
        }
        assert!(v > 0.);
        inv[i] = 1. / v;
    }
    let mut r = m.source.clone();
    let mut t = vec![0.; n];
    let mut z = t.clone();
    let mut p = t.clone();
    let mut prev = 1.;
    for it in 0..3000 {
        for i in 0..n {
            let mut v = r[i];
            for (k, d) in offset.into_iter().enumerate() {
                if i >= d {
                    v += a[i][k] * z[i - d];
                }
            }
            z[i] = v * inv[i];
        }
        for i in (0..n).rev() {
            for (k, d) in offset.into_iter().enumerate() {
                if i >= d {
                    z[i - d] += a[i][k] * z[i] * inv[i - d];
                }
            }
        }
        let rz = dot(&r, &z);
        for i in 0..n {
            p[i] = z[i] + rz / prev * p[i];
        }
        for i in 0..n {
            z[i] = a[i][3] * p[i];
            for (k, d) in offset.into_iter().enumerate() {
                if i >= d {
                    z[i] -= a[i][k] * p[i - d];
                    z[i - d] -= a[i][k] * p[i];
                }
            }
        }
        let alpha = rz / dot(&p, &z);
        for i in 0..n {
            t[i] += alpha * p[i];
            r[i] -= alpha * z[i];
        }
        prev = rz;
        if dot(&r, &r) < 1e-16 {
            let rejected = dot(&sink, &t);
            assert!((rejected - 1.).abs() < 1e-5);
            let max = t.iter().copied().fold(0., f64::max);
            return (dot(&m.source, &t), max, rejected, t);
        }
        assert!(it < 2999, "no convergence");
    }
    unreachable!()
}

// Draw the top face at 0.1 mm. Both columns use the same scale within a row.
fn tile(svg: &mut String, t: &[f64], part: &str, column: usize, mean: f64) {
    let (y, max, title) = if part == "U60" {
        (150, 150., "U60   /   USB protection")
    } else {
        (590, 60., "U32   /   Deck regulator")
    };
    let x = 64 + column * 610;
    if column == 0 {
        write!(svg,r##"<text x="{x}" y="{y}" font-weight="bold">{title}</text><rect x="910" y="{}" width="170" height="13" fill="url(#scale)"/><text x="885" y="{y}" font-size="16">0</text><text x="1090" y="{y}" font-size="16">{max} K/W</text>"##,y-13).unwrap();
    }
    let name = if column == 0 { "Before" } else { "Revised" };
    write!(svg,r##"<text x="{x}" y="{}" font-size="19">{name}   ·   {mean:.1} K/W at the lands</text><g transform="translate({x} {}) scale(3)" shape-rendering="crispEdges">"##,y+33,y+48).unwrap();
    let palette = [
        [19., 36., 62.],
        [27., 120., 141.],
        [79., 186., 164.],
        [255., 208., 105.],
        [245., 83., 49.],
    ];
    let mut paths = vec![String::new(); 65];
    let color = |i: usize| ((t[i] / max * 64.).round() as usize).min(64);
    let top = if part == "U60" { 40 } else { 20 };
    for j in 0..110 {
        let row = (j + top) * 240 + 30;
        let mut a = 0;
        while a < 180 {
            let k = color(row + a);
            let mut b = a + 1;
            while b < 180 && color(row + b) == k {
                b += 1;
            }
            write!(paths[k], "M{a} {j}H{b}v1H{a}Z").unwrap();
            a = b;
        }
    }
    for (k, path) in paths.iter().enumerate() {
        let a = (k / 16).min(3);
        let f = (k - 16 * a) as f64 / 16.;
        let [r, g, b] = std::array::from_fn(|i| {
            (palette[a][i] * (1. - f) + palette[a + 1][i] * f).round() as u8
        });
        write!(svg, r##"<path fill="#{r:02x}{g:02x}{b:02x}" d="{path}"/>"##).unwrap();
    }
    svg.push_str("</g>");
}
fn main() {
    let mut svg = String::from(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="1280" height="1056" viewBox="0 0 1280 1056">
<defs><linearGradient id="scale"><stop stop-color="#13243e"/><stop offset=".25" stop-color="#1b788d"/><stop offset=".5" stop-color="#4fbaa4"/><stop offset=".75" stop-color="#ffd069"/><stop offset="1" stop-color="#f55331"/></linearGradient></defs>
<rect width="1280" height="1056" fill="#f3f6fa"/><g font-family="Helvetica, sans-serif" fill="#13243e" font-size="23">
<text x="64" y="58" font-size="33" font-weight="bold">Keyboard Keyboard V2   /   Carrier heat spreading</text>
<text x="64" y="95" font-size="20">Simulated front copper and laminate  ·  Temperature rise per watt above a fixed shell  ·  Two layers</text>"##,
    );
    let before = fs::read_to_string(env::args().nth(1).expect("baseline PCB")).unwrap();
    let after = fs::read_to_string("sidecar/sidecar.kicad_pcb").unwrap();
    let mut table = String::from(
        "part\tstep_mm\tbefore_K_W\tafter_K_W\tpeak_before_K_W\tpeak_after_K_W\tmean_cut_pct\tbefore_W_out\tafter_W_out\n",
    );
    for (part, x, y) in [("U60", 85., 66.), ("U32", 136., 46.)] {
        for h in [0.10, 0.08, 0.05] {
            let run = |pcb: &str| {
                let mut m = Mesh::new(x, y, h);
                m.read(pcb, part);
                solve(&m)
            };
            let (a, b) = std::thread::scope(|s| {
                let old = s.spawn(|| run(&before));
                let new = run(&after);
                (old.join().unwrap(), new)
            });
            writeln!(
                table,
                "{part}\t{h}\t{:.3}\t{:.3}\t{:.3}\t{:.3}\t{:.2}\t{:.7}\t{:.7}",
                a.0,
                b.0,
                a.1,
                b.1,
                100. * (1. - b.0 / a.0),
                a.2,
                b.2
            )
            .unwrap();
            if h == 0.10 {
                tile(&mut svg, &a.3, part, 0, a.0);
                tile(&mut svg, &b.3, part, 1, b.0);
            }
            assert!(
                b.0 < a.0 && b.1 < a.1,
                "no improvement for {part} at {h} mm"
            );
            eprintln!("{}", table.lines().last().unwrap());
        }
    }
    svg.push_str(r##"<text x="64" y="1020" font-size="18">18 × 11 mm detail   /   0.10 mm cells   /   Each row uses its own scale. Values exclude package and enclosure heating.</text></g></svg>"##);
    if let Some(file) = env::args().nth(2) {
        fs::write(file, svg).unwrap();
    }
    fs::write("review/spreading.tsv", table).unwrap();
}
