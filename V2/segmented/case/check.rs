// Lower-shell clearance study. Run in V2/segmented. Coordinates in mm.
// Keep third-party meshes local. Publish fitted part positions and section measurements.
use std::{collections::BTreeMap, env, fmt::Write, fs};
mod grille;
mod placement;
mod response;
#[path = "../shield/field.rs"]
mod shield;
type P = [f64; 3];
const MID: f64 = 121.231855;
const CENTER: f64 = 188.30427;
// Grille datum, with assumed magnetic center. Z is independent of rim height.
const SPK: P = [159., 60., 13.];
#[path = "../battery/envelope.rs"]
mod envelope;
use envelope::{PACK, PAD};
const BAY: P = [14., 49., PAD[2]];
const MOTORS: [P; 5] = [
    [0.5, 22., 6.],
    [-28., 1., 2.],
    [0.5, -24., -0.76],
    [-9., -44., -1.5],
    [0.5, -62., -1.25],
];
const NAMES: [&str; 10] = ["1L", "1R", "2L", "2R", "3L", "3R", "4L", "4R", "5L", "5R"];
const ORIGINAL: [P; 10] = [
    [-114., 22., 6.],
    [142., 22., 6.],
    [-123., 1., 2.],
    [142., 1., 2.],
    [-114., -24., -0.76],
    [107., -24., -0.76],
    [-123., -44., -1.5],
    [114., -44., -1.5],
    [-114., -62., -1.25],
    [114., -62., -1.25],
];
const SCALE: f64 = 4.;
const W: usize = 1940;
fn ascii(file: &str) -> Vec<P> {
    fs::read_to_string(file)
        .unwrap()
        .lines()
        .filter_map(|l| l.trim().strip_prefix("vertex "))
        .map(|l| {
            let mut a = l.split_whitespace().map(|v| v.parse().unwrap());
            std::array::from_fn(|_| a.next().unwrap())
        })
        .collect()
}
fn rows(file: &str) -> Vec<Vec<String>> {
    fs::read_to_string(file)
        .unwrap()
        .lines()
        .skip(1)
        .map(|l| l.split('\t').map(String::from).collect())
        .collect()
}
fn n(s: &str) -> f64 {
    s.parse().unwrap()
}
fn rotate([x, y, z]: P) -> P {
    let (s, c) = 10.0_f64.to_radians().sin_cos();
    [
        x - CENTER,
        -0.8 + (y - MID) * c - z * s,
        8.85 + (y - MID) * s + z * c,
    ]
}
struct Base(Vec<f64>);
impl Base {
    fn new(tri: &[P]) -> Self {
        let mut m = Self(vec![-100.; W * 860]);
        // Vertical rays at quarter millimetre intervals. Above all upward and downward
        // surfaces represents the conservative free space outside overhangs.
        for t in tri.chunks_exact(3) {
            let [a, b, c]: [P; 3] = t.try_into().unwrap();
            let range = |i: usize| {
                ((a[i].min(b[i]).min(c[i]) * SCALE).ceil() as i32)
                    ..=((a[i].max(b[i]).max(c[i]) * SCALE).floor() as i32)
            };
            let cross = |u: P, v: P| (u[0] - a[0]) * (v[1] - a[1]) - (u[1] - a[1]) * (v[0] - a[0]);
            let d = cross(b, c);
            if d.abs() < 1e-8 {
                continue;
            }
            for i in range(0) {
                for j in range(1) {
                    let p = [i as f64 / SCALE, j as f64 / SCALE, 0.];
                    let u = cross(p, c) / d;
                    let v = cross(b, p) / d;
                    if u >= -1e-7 && v >= -1e-7 && u + v <= 1.0000001 {
                        let z = a[2] + u * (b[2] - a[2]) + v * (c[2] - a[2]);
                        let q = &mut m.0[Self::index(i, j)];
                        *q = q.max(z);
                    }
                }
            }
        }
        m
    }
    fn index(i: i32, j: i32) -> usize {
        (j + 404) as usize * W + (i + 970) as usize
    }
    fn z(&self, x: f64, y: f64) -> f64 {
        self.0[Self::index((x * SCALE).round() as i32, (y * SCALE).round() as i32)]
    }
}
#[derive(Default)]
struct Gaps(BTreeMap<String, (f64, P)>);
impl Gaps {
    fn add(&mut self, k: &str, p: P, h: f64) {
        let g = p[2] - h;
        if self.0.get(k).is_none_or(|q| q.0 > g) {
            self.0.insert(k.to_owned(), (g, p));
        }
    }
}
#[derive(Clone, Copy)]
struct Part(&'static str, P, P);
impl Part {
    fn range(self, x: f64, y: f64) -> Option<(f64, f64)> {
        let Part(label, [a, b, z], [w, d, h]) = self;
        if !(a..=a + w).contains(&x) || !(b..=b + d).contains(&y) {
            return None;
        }
        match label {
            "speaker" | "cylinder" => {
                let r = (x - a - 25.).hypot(y - b - 25.);
                // SparkFun gives OD, depth and base diameter only. Trial 2 mm
                // rim and conical basket to depth 10. Also test full cylinder.
                let height = if label == "cylinder" || r <= 14. {
                    h
                } else {
                    2. + 8. * (25. - r) / 11.
                };
                (r <= 25.).then_some((z, z + height))
            }
            _ => Some((z, z + h)),
        }
    }
}
fn parts(pairs: [P; 10]) -> Vec<Part> {
    let mut p = vec![
        Part("pad", [11., 47.5, 0.], PAD),
        Part("pack", BAY, PACK),
        Part("lead", [67.5, 43., 2.], [22.5, 12., 9.]),
        Part("boost", [91., 45., 1.], [26., 34., 9.]),
        Part(
            "speaker",
            [SPK[0] - 25., SPK[1] - 25., 0.5],
            [50., 50., 16.],
        ),
        Part("Seed3", [-126.1, 33.90, 2.70], [18.1, 52.5, 8.50]),
        Part("J31", [-91., 52., 2.70], [61., 12., 4.]),
        Part("J32", [-39., 69., 2.70], [11., 11., 14.]),
        Part("J33", [-6., 69., 2.70], [11., 11., 14.]),
        Part("carrier", [-141., 35.43, 1.50], [150., 50., 1.20]),
        Part("tab", [-128., 33.61, 1.50], [22.5, 1.82, 1.20]),
    ];
    for (k, [x, y, z]) in NAMES.into_iter().zip(pairs) {
        p.push(Part(k, [x - 4.5, y - 4.5, z], [9., 9., 2.8]));
    }
    p
}
fn inspect(base: &Base, parts: &[Part], dy: f64, dz: f64) -> Gaps {
    let mut g = Gaps::default();
    let mut lower = base.0.clone();
    for &part @ Part(k, [x, y, _], [w, d, _]) in parts {
        for i in 0..=(w * SCALE).ceil() as i32 {
            for j in 0..=(d * SCALE).ceil() as i32 {
                let a = (x + i as f64 / SCALE).min(x + w);
                let b = (y + j as f64 / SCALE).min(y + d);
                let Some((z, top)) = part.range(a, b) else {
                    continue;
                };
                // Only the actual locating ledges and their two pins may enter the carrier.
                let seat = [-129., -105.]
                    .iter()
                    .any(|u| (a - u).abs() <= 1.6 && (b - 80.33).abs() <= 6.1);
                let clip = (-47.0..=-41.0).contains(&a) && (35.33..=39.33).contains(&b);
                if k != "carrier" || !(seat || clip) {
                    g.add(&format!("base/{k}"), [a, b, z], base.z(a, b));
                }
                let q =
                    &mut lower[Base::index((a * SCALE).round() as i32, (b * SCALE).round() as i32)];
                *q = q.max(top);
            }
        }
    }
    let lower = Base(lower);
    surfaces(|name: &str, [x, y, z]: P| {
        let y = y + dy;
        let z = z + dz;
        g.add(name, [x, y, z], lower.z(x, y));
        for &part in parts {
            if let Some((_, top)) = part.range(x, y) {
                g.add(&format!("above/{}", part.0), [x, y, z], top);
            }
        }
    });
    g
}
fn surfaces(mut check: impl FnMut(&str, P)) {
    for r in rows("fit.tsv") {
        let mid = MID + n(&r[5]).to_radians() * 272.135;
        let (s, c) = n(&r[5]).to_radians().sin_cos();
        for j in 0..=((n(&r[4]) - n(&r[3])) * SCALE).ceil() as usize {
            let u = n(&r[3]) + j as f64 / SCALE - mid;
            // Full-width underside allowance, separate flex and seats checked below.
            for i in -895..=895 {
                let x = i as f64 / SCALE;
                // The outside rear corners are bare above the legs. Route deck J12–J14 wires on top.
                let z = if r[0] != "controller" {
                    -2.5
                } else if x.abs() > 207. && u > 12. {
                    -0.5
                } else {
                    -3.5
                };
                let y = MID + (272.135 - z) * s + u * c;
                let v = 272.135 - (272.135 - z) * c + u * s;
                check(&r[0], rotate([CENTER + x, y, v]));
            }
        }
    }
    let seats = rows("seats.tsv");
    assert_eq!(seats.len(), 62);
    for r in seats {
        let (s, c) = n(&r[8]).to_radians().sin_cos();
        for i in -8..=8 {
            for j in -8..=8 {
                if i * i + j * j <= 64 {
                    check(
                        "frame seats",
                        rotate([
                            n(&r[4]) + i as f64 / SCALE,
                            n(&r[6]) + s * 4. + c * j as f64 / SCALE,
                            n(&r[7]) - c * 4. + s * j as f64 / SCALE,
                        ]),
                    );
                }
            }
        }
    }
    for r in rows("flex-paths.tsv") {
        let k = format!("FFC{}", r[0]);
        for i in -14..=14 {
            check(
                &k,
                rotate([n(&r[1]) + i as f64 / SCALE, n(&r[2]), n(&r[3]) - 0.16]),
            );
        }
    }
}
fn main() {
    assert_eq!(grille::center(), [SPK[0], SPK[1]]);
    if env::args().nth(1).as_deref() == Some("--shield") {
        let pairs = rows("case/mounts.tsv");
        assert_eq!(pairs.len(), 10);
        let motors = std::array::from_fn(|i| {
            let r = &pairs[i];
            assert_eq!(r[0], NAMES[i]);
            [n(&r[4]), n(&r[5]), n(&r[6])]
        });
        shield::run(motors, placement::sensors());
        response::printed(motors, shield::mass_kg());
        if let Some(dir) = env::args().nth(2) {
            shield::fit(&base_mesh(&dir), motors);
        }
        return;
    }
    let dir = env::args().nth(1).unwrap();
    let t = triangles(&dir);
    let base = Base::new(&t);
    assemble(dir, t, base);
}
fn base_mesh(dir: &str) -> Base {
    Base::new(&triangles(dir))
}
fn triangles(dir: &str) -> Vec<P> {
    let mut t = ascii(&format!("{dir}/ref.stl"));
    t.retain(|p| p[2] > 500.);
    for p in &mut t {
        p[2] -= 1001.62;
    }
    t
}
// Keep the speaker and electronics in place. Compare the previous pack laid
// flat against the 22E at nominal and expanded dimensions on a level pad.
fn flat_fit(base: &Base, parts: &[Part]) {
    let mut log = String::from(
        "trial\tx\ty\tlength\twidth\theight\tpad_mm\tpad_to_shell_mm\tmin_upper_mm\tnearest_xy_mm\n",
    );
    let pack = *parts.iter().find(|p| p.0 == "pack").unwrap();
    for (name, Part(_, p, d)) in [
        ("22E", pack),
        (
            "22E_plus_1mm_each_side_and_top",
            Part(
                "pack",
                [BAY[0] - 1., BAY[1] - 1., BAY[2]],
                [PACK[0] + 2., PACK[1] + 2., PACK[2] + 1.],
            ),
        ),
        (
            "AC307046_flat_control",
            Part("pack", [11., 36.5, 1.], [63., 50.5, 8.]),
        ),
    ] {
        let [x, y, z] = p;
        let [w, h, t] = d;
        let mut overhead = f64::INFINITY;
        let mut floor = f64::INFINITY;
        // Include the pad as occupied volume. The lead starts on the pack edge.
        for dy in [-0.5, 0., 0.5] {
            let study = inspect(base, &[Part("stack", [x, y, 0.], [w, h, z + t])], dy, -0.5);
            overhead = overhead.min(study.0["above/stack"].0);
            floor = floor.min(study.0["base/stack"].0);
        }
        let adjacent = parts
            .iter()
            .filter(|q| !matches!(q.0, "lead" | "pack" | "pad"))
            .map(|&Part(_, [a, b, _], [u, v, _])| {
                (x - a - u).max(a - x - w).max(y - b - v).max(b - y - h)
            })
            .fold(f64::INFINITY, f64::min);
        writeln!(
            log,
            "{name}\t{x}\t{y}\t{w}\t{h}\t{t}\t{z}\t{floor:.3}\t{overhead:.3}\t{adjacent:.3}"
        )
        .unwrap();
        if name.starts_with("22E") {
            assert!(floor >= 0. && overhead > 0. && adjacent > 0., "{log}");
        } else {
            assert!(floor < 0., "{log}");
        }
    }
    fs::write("case/flat.tsv", log).unwrap();
}
fn assemble(dir: String, t: Vec<P>, base: Base) {
    for x in [-129., -105.] {
        assert!((base.z(x, 80.33) - 10.).abs() < 0.06);
    }
    let pairs = placement::search(&base);
    module(&dir, &t);
    let parts = parts(pairs);
    flat_fit(&base, &parts);
    grille::verify(&base, &parts);
    let g = inspect(&base, &parts, 0., 0.);
    qualify(&base, &parts, &g, pairs);
    response::screen(pairs);
    draw(&base, &parts, &g, pairs);
    scene(&dir, &t, &parts);
    let mut s = String::from("item\tmin_vertical_mm\tat_x\tat_y\tunderside_z\n");
    for (k, (d, [x, y, z])) in g.0 {
        writeln!(s, "{k}\t{d:.3}\t{x:.2}\t{y:.2}\t{z:.2}").unwrap();
    }
    println!("{s}");
    fs::write("case/gaps.tsv", s).unwrap();
}

fn qualify(base: &Base, parts: &[Part], g: &Gaps, pairs: [P; 10]) {
    let mut log = String::from("trial\tlimiter\tgap_mm\n");
    for (name, y, z) in [
        ("front_trial", -4.7, 0.),
        ("nominal", 0., 0.),
        ("front_low", -0.5, -0.5),
        ("rear_low", 0.5, -0.5),
        ("front_high", -0.5, 0.5),
        ("rear_high", 0.5, 0.5),
    ] {
        let m = inspect(base, parts, y, z);
        let (label, (d, _)) =
            m.0.iter()
                .filter(|(k, _)| !k.starts_with("base/"))
                .min_by(|a, b| a.1.0.total_cmp(&b.1.0))
                .unwrap();
        writeln!(log, "{name}\t{label}\t{d:.3}").unwrap();
        if name == "front_trial" {
            assert!(*d < 0.)
        } else {
            assert!(*d > 0., "{log} {:?}", m.0[label])
        }
    }
    for (name, label, extra) in [
        ("10.5mm spacer envelope", "above/Seed3", 7.),
        ("extra 16mm vertical pack height", "above/pack", 16.),
    ] {
        let d = g.0[label].0 - extra;
        assert!(d < 0.);
        writeln!(log, "{name}\t{label}\t{d:.3}").unwrap();
    }
    for (name, (gap, point)) in &g.0 {
        assert!(*gap >= 0., "{name} {gap} at {point:?}");
    }
    let mut hall = BTreeMap::new();
    for r in rows("hall.tsv") {
        hall.insert(r[0].clone(), n(&r[1]));
    }
    let mut fields = String::from(
        "sensor\tto_speaker_mm\tto_LRA_mm\tother_keys_wires_speaker_counts\tremaining_mT_for_LRA_and_other_errors\tmax_each_at_10mm_mT\tto_own_motor_mm\tto_old_motor_mm\n",
    );
    let mut routes = String::from(
        "key\trow\tkey_x_mm\tleft_x_mm\tright_x_mm\tzone\tnearest_dx_mm\tsingle_dx_mm\n",
    );
    let mut coupling = format!("sensor\t{}\n", NAMES.join("\t"));
    let mut zones = [255_u8; 100];
    let locations = placement::sensors();
    for i in 1..=5 {
        let rr = rows(&format!("row-{i}/channels.tsv"));
        for r in rr {
            let key = r[3].parse::<usize>().unwrap();
            let p = locations[key - 1];
            let dist = |q: P| (p[0] - q[0]).hypot(p[1] - q[1]).hypot(p[2] - q[2]);
            let a = dist(SPK);
            let ds = pairs.map(|[x, y, z]| dist([x, y, z + 1.4]));
            let left = 2 * (i - 1);
            let x = n(&r[4]) - CENTER;
            let (a0, a1) = (pairs[left][0], pairs[left + 1][0]);
            let zone = left + usize::from((x - a1).abs() < (x - a0).abs());
            let old_side = (x - ORIGINAL[left + 1][0]).abs() < (x - ORIGINAL[left][0]).abs();
            assert_eq!(
                zone,
                left + usize::from(old_side),
                "key {key} switched motors"
            );
            assert_eq!(zones[key - 1], 255);
            zones[key - 1] = zone as u8;
            writeln!(
                routes,
                "{key}\t{i}\t{x:.4}\t{a0}\t{a1}\t{}\t{:.3}\t{:.3}",
                NAMES[zone],
                (x - pairs[zone][0]).abs(),
                (x - MOTORS[i - 1][0]).abs()
            )
            .unwrap();
            let b = ds.into_iter().fold(f64::INFINITY, f64::min);
            let id = format!("HE{}", r[3]);
            write!(coupling, "{id}").unwrap();
            for d in ds {
                write!(coupling, "\t{d:.6}").unwrap();
            }
            coupling.push('\n');
            let gain = 0.02225 * 4095. / 3.3;
            let counts = hall[&id] + gain * (0.01 + 0.5 * (30. / a).powi(3));
            // Worst-aligned fields. A sensitivity budget only, near-field decay
            // and orientation require a measured 3-axis map of the assembly.
            let sum = ds.iter().map(|d| (10. / d).powi(3)).sum::<f64>();
            let residual = (20. - counts) / gain;
            writeln!(
                fields,
                "{id}\t{a:.2}\t{b:.2}\t{counts:.2}\t{residual:.3}\t{:.4}\t{:.2}\t{:.2}",
                residual / sum,
                ds[zone],
                dist([22.5, 73.5, 19.])
            )
            .unwrap();
            assert!(counts < 20.);
        }
    }
    assert_eq!(fields.lines().count(), 101);
    assert!(zones.iter().all(|v| *v < 10));
    fs::write("case/routes.tsv", routes).unwrap();
    fs::write("firmware/src/zones.rs",format!("// Generated by case/check.rs from key centers. Even = left, odd = right.\n#[rustfmt::skip]\npub const ZONE: [u8; 100] = {zones:?};\n")).unwrap();
    fs::write("case/field.tsv", fields).unwrap();
    fs::write("case/coupling-mm.tsv", coupling).unwrap();
    fs::write("case/trials.tsv", log).unwrap();
}
// Local review mesh. Keep imported STEP geometry out of the source repository.
fn scene(dir: &str, tri: &[P], parts: &[Part]) {
    let Some(out) = env::args().nth(2) else {
        return;
    };
    let mut mesh = String::from("# millimetres, rear +Y, lid +Z\nmtllib model-m.mtl\n");
    let mut mtl = String::new();
    let mut i = 1;
    let mut group = |label: &str, color: &str, pts: &[P]| {
        writeln!(mtl, "newmtl {label}\nKd {color}\n").unwrap();
        writeln!(mesh, "o {label}\nusemtl {label}").unwrap();
        for t in pts.chunks_exact(3) {
            if t[0] == t[1] || t[0] == t[2] || t[1] == t[2] {
                continue;
            }
            for [x, y, z] in t {
                writeln!(mesh, "v {x:.5} {y:.5} {z:.5}").unwrap();
            }
            writeln!(mesh, "f {i} {} {}", i + 1, i + 2).unwrap();
            i += 3;
        }
    };
    group("lower_shell_and_legs", "0.78 0.74 0.64", tri);
    let file = fs::read("assembly.stl").unwrap();
    let mut panels = vec![];
    for t in file[84..].chunks_exact(50) {
        for p in t[12..48].chunks_exact(12) {
            panels.push(rotate(std::array::from_fn(|j| {
                f32::from_le_bytes(p[j * 4..j * 4 + 4].try_into().unwrap()) as f64
            })));
        }
    }
    group("deck_and_rows", "0.03 0.42 0.37", &panels);
    let mut card = ascii(&format!("{dir}/7.stl"));
    for p in &mut card {
        *p = [
            p[0] - 64.77 - 141.,
            p[1] + 46.99 + 85.43,
            1.50 + p[2] * 1.20 / 1.11,
        ];
    }
    group("carrier", "0.05 0.24 0.48", &card);
    let mut seed = vec![];
    for t in ascii(&format!("{dir}/a.stl")).chunks_exact(3) {
        // Exclude the carrier solid included by KiCad. Trim only the pin ends.
        if t.iter().any(|p| p[2] < -0.01 || p[2] > 1.21) {
            for [x, y, z] in t {
                seed.push([x - 205.77, y + 132.42, 1.50 + z.max(-0.75)]);
            }
        }
    }
    group("Seed3", "0.36 0.33 0.1", &seed);
    let mut flex = vec![];
    let mut prev: Option<(String, [P; 2])> = None;
    for row in rows("flex-paths.tsv") {
        let edge = [-3.5, 3.5].map(|dx| rotate([n(&row[1]) + dx, n(&row[2]), n(&row[3])]));
        if let Some((ref key, [a, b])) = prev {
            if key == &row[0] {
                flex.extend([a, b, edge[1], a, edge[1], edge[0]]);
            }
        }
        prev = Some((row[0].clone(), edge));
    }
    group("five_FFCs", "0.95 0.57 0.14", &flex);
    let mut posts = vec![];
    for r in rows("seats.tsv") {
        let (s, c) = n(&r[8]).to_radians().sin_cos();
        let point = |j: usize, z: f64| {
            let (u, v) = (j as f64 * std::f64::consts::TAU / 16.).sin_cos();
            rotate([
                n(&r[4]) + 2. * v,
                n(&r[6]) + 2. * u * c - z * s,
                n(&r[7]) + 2. * u * s + z * c,
            ])
        };
        for j in 0..16 {
            let (a, b, c, d) = (
                point(j, -4.),
                point(j + 1, -4.),
                point(j + 1, 0.),
                point(j, 0.),
            );
            posts.extend([a, b, c, a, c, d]);
        }
    }
    group("seat_envelopes", "0.08 0.09 0.10", &posts);
    for &Part(label, p, d) in parts {
        if matches!(label, "carrier" | "tab" | "Seed3") {
            continue;
        }
        if label == "speaker" {
            let mut mesh = vec![];
            let rings = [
                (0., 0.),
                (25., 0.),
                (25., 2.),
                (14., 10.),
                (14., 16.),
                (0., 16.),
            ];
            for pair in rings.windows(2) {
                for j in 0..96 {
                    let pt = |i: usize, k: usize| {
                        let (s, c) = (std::f64::consts::TAU * k as f64 / 96.).sin_cos();
                        let (r, h) = pair[i];
                        [SPK[0] + r * c, SPK[1] + r * s, p[2] + h]
                    };
                    mesh.extend([
                        pt(0, j),
                        pt(0, j + 1),
                        pt(1, j + 1),
                        pt(1, j + 1),
                        pt(1, j),
                        pt(0, j),
                    ]);
                }
            }
            group("COM-09151_trial", "0.03 0.45 0.41", &mesh);
            continue;
        }
        let v = |i: usize| {
            let bit = |j: usize| ((i >> j) & 1) as f64;
            std::array::from_fn(|j| p[j] + d[j] * bit(j))
        };
        let pts = [
            0, 2, 3, 0, 3, 1, 4, 5, 7, 4, 7, 6, 0, 1, 5, 0, 5, 4, 2, 6, 7, 2, 7, 3, 0, 4, 6, 0, 6,
            2, 1, 3, 7, 1, 7, 5,
        ]
        .map(v);
        group(
            label,
            if label == "pack" {
                "0.87 0.43 0.12"
            } else {
                "0.26 0.32 0.46"
            },
            &pts,
        );
    }
    fs::write(format!("{out}/model-m.obj"), mesh).unwrap();
    fs::write(format!("{out}/model-m.mtl"), mtl).unwrap();
}
fn draw(base: &Base, parts: &[Part], g: &Gaps, pairs: [P; 10]) {
    let mut s = String::from(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="1440" height="890" viewBox="0 0 1440 890">
<rect width="1440" height="890" fill="#f7f6f0"/><g font-family="Arial,sans-serif" fill="#142f36">
<text x="62" y="60" font-size="33" font-weight="bold">Keyboard Keyboard  /  V2</text>
<text x="62" y="95" font-size="21">Lower case fit study   ·   Rear edge at top   ·   Millimetres</text>
<text x="1370" y="61" text-anchor="end" fill="#89461b" font-size="22">Lid clearance unverified</text>
<g transform="translate(720 432) scale(2.67 -2.67)">
<rect x="-241" y="-98.3" width="482" height="208" fill="#e6e4db"/>
"##,
    );
    // Height bands from imported STEP, with horizontal run compression.
    for y in -98..110 {
        let mut x = -241;
        let band = |x: i32| {
            let v = base.z(x as f64, y as f64);
            if v > 14. {
                0
            } else if v > 5. {
                1
            } else if v > 0.8 {
                2
            } else {
                3
            }
        };
        while x < 241 {
            let a = x;
            let k = band(x);
            x += 1;
            while x < 241 && band(x) == k {
                x += 1;
            }
            if k < 3 {
                writeln!(
                    s,
                    r#"<rect x="{a}" y="{y}" width="{}" height="1.05" fill="{}"/>"#,
                    x - a,
                    ["#718286", "#a3b1af", "#c3cdca"][k]
                )
                .unwrap();
            }
        }
    }
    for r in rows("fit.tsv") {
        let mid = MID + n(&r[5]).to_radians() * 272.135;
        let (sn, cs) = n(&r[5]).to_radians().sin_cos();
        let y = |u: f64| {
            rotate([
                0.,
                MID + 272.135 * sn + (u - mid) * cs,
                272.135 - 272.135 * cs + (u - mid) * sn,
            ])[1]
        };
        let a = y(n(&r[3]));
        let b = y(n(&r[4]));
        writeln!(s,r##"<rect x="-223.52" y="{a}" width="447.04" height="{}" fill="#048879" fill-opacity=".09" stroke="#357a75" stroke-width=".45"/>"##,b-a).unwrap();
    }
    for &Part(k, [x, y, _], [w, h, _]) in parts.iter().rev() {
        let color = match k {
            "carrier" | "tab" => "#246886",
            "pad" => {
                writeln!(s,r##"<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="1" fill="none" stroke="#b8551e" stroke-dasharray="2 1" stroke-width=".6"/>"##).unwrap();
                continue;
            }
            "pack" | "lead" | "boost" => "#b8551e",
            "speaker" => {
                writeln!(s,r##"<circle cx="{}" cy="{}" r="25" fill="#00786d"/><circle cx="{}" cy="{}" r="14" fill="#045650"/>"##,SPK[0],SPK[1],SPK[0],SPK[1]).unwrap();
                continue;
            }
            _ if NAMES.contains(&k) => "#594987",
            _ => "#15374d",
        };
        writeln!(
            s,
            r#"<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="1" fill="{color}"/>"#
        )
        .unwrap();
    }
    for (name, x, y) in [
        ("Seed3", -117., 59.),
        ("Carrier", -59., 45.),
        ("25 wires", -60., 58.),
        ("5 V", 104., 63.),
        ("22E • FLAT", 40.75, 69.),
        ("53.5 × 34.4 × 11", 40.75, 61.),
        ("J9", SPK[0], SPK[1]),
        ("Ø50", SPK[0], SPK[1] + 18.),
    ]
    .into_iter()
    .chain(
        NAMES
            .into_iter()
            .zip(pairs)
            .map(|(name, [x, y, _])| (name, x, y)),
    ) {
        writeln!(s,r#"<text x="{x}" y="{}" transform="scale(1 -1)" text-anchor="middle" fill="white" font-size="5.6">{name}</text>"#,2.-y).unwrap();
    }
    for r in rows("seats.tsv") {
        let [x, y, _] = rotate([n(&r[4]), n(&r[6]), n(&r[7])]);
        writeln!(s,r##"<circle cx="{x}" cy="{y}" r="1.8" fill="#fffdf8" stroke="#334b53" stroke-width=".55"/>"##).unwrap();
    }
    s.push_str(r##"<text x="159" y="-41" transform="scale(1 -1)" text-anchor="middle" fill="white" font-size="4.3">COM-09151</text>"##);
    for r in rows("ribbons.tsv") {
        let x = n(&r[2]) - CENTER;
        let y = rotate([0., 153., -0.7])[1];
        let z = rotate([0., 153. - n(&r[5]), -0.7])[1];
        writeln!(
            s,
            r##"<rect x="{}" y="{z}" width="6.5" height="{}" fill="#db941c"/>"##,
            x - 3.25,
            y - z
        )
        .unwrap();
    }
    for i in 1..=5 {
        let rr = rows(&format!("row-{i}/channels.tsv"));
        let mid = rr.iter().map(|r| -n(&r[5])).sum::<f64>() / rr.len() as f64;
        let (sn, c) = ((mid - MID) / 272.135).sin_cos();
        for r in rr {
            let [x, y, _] = rotate([n(&r[6]), MID + 272.135 * sn, 272.135 - 272.135 * c]);
            writeln!(
                s,
                r##"<circle cx="{x}" cy="{y}" r="2.15" fill="#07675d"/>"##
            )
            .unwrap();
        }
    }
    s.push_str(r##"</g><text x="76" y="742" font-size="19">Green dots   100 Hall positions            White rings   62 seats            Amber   ribbon lanes            Purple   row haptics</text>"##);
    for (i, (label, k)) in [
        ("Above Seed3", "above/Seed3"),
        ("Above pack", "above/pack"),
        ("Below ribbon 4", "FFC4"),
        ("Above motor 5L", "above/5L"),
    ]
    .iter()
    .enumerate()
    {
        let x = 76 + 329 * i;
        writeln!(s,r##"<text x="{x}" y="798" font-size="21">{label}</text><text x="{x}" y="843" font-size="34" font-weight="bold" fill="#106a5e">{:.2} mm</text>"##,g.0[*k].0).unwrap();
    }
    fs::write("case/plan.svg", s + "</g></svg>\n").unwrap();
}

// Cross-check the actual vendor STEP export on the carrier, including pin tails.
// Sweep a 12 by 7 mm plug gauge from behind the rear wall to the receptacle.
fn module(dir: &str, case: &[P]) {
    let module = ascii(&format!("{dir}/a.stl"));
    let lo = module.iter().map(|p| p[2]).fold(f64::INFINITY, f64::min);
    let hi = module
        .iter()
        .map(|p| p[2])
        .fold(f64::NEG_INFINITY, f64::max);
    assert!((lo + 2.86).abs() < 0.02 && (hi - 9.556).abs() < 0.02);
    let mut usb = [f64::INFINITY, f64::NEG_INFINITY];
    for [x, y, z] in module {
        if y > -46.99 && z > 1.2 {
            assert!((x - 88.77).abs() < 6.);
            usb[0] = usb[0].min(z + 1.5);
            usb[1] = usb[1].max(z + 1.5);
        }
    }
    let axis = (usb[0] + usb[1]) / 2.;
    assert!((axis - 9.475).abs() < 0.05);
    let mut clear = f64::INFINITY;
    // Clip shell triangles to the rectangular footprint of the gauge in XY.
    for t in case.chunks_exact(3) {
        let mut pts = t.to_vec();
        for (k, edge, sign) in [(0, -123., 1.), (0, -111., -1.), (1, 86.4, 1.)] {
            let mut clipped = vec![];
            for i in 0..pts.len() {
                let a = pts[i];
                let b = pts[(i + 1) % pts.len()];
                let inside = |p: P| (p[k] - edge) * sign >= 0.;
                if inside(a) {
                    clipped.push(a);
                }
                if inside(a) != inside(b) {
                    let u = (edge - a[k]) / (b[k] - a[k]);
                    clipped.push(std::array::from_fn(|j| a[j] + u * (b[j] - a[j])));
                }
            }
            pts = clipped;
        }
        if !pts.is_empty() {
            let z0 = pts.iter().map(|p| p[2]).fold(f64::INFINITY, f64::min);
            let z1 = pts.iter().map(|p| p[2]).fold(f64::NEG_INFINITY, f64::max);
            clear = clear.min((z0 - axis - 3.5).max(axis - 3.5 - z1));
        }
    }
    assert!(
        clear.is_finite() && clear > 0.,
        "USB gauge interference {clear}"
    );
    fs::write("case/module.tsv",format!("vendor_tail_mm\tmodule_top_mm\tUSB_axis_z_mm\tUSB_gauge_vertical_gap_mm\n{lo:.3}\t{:.3}\t{axis:.3}\t{clear:.3}\n",hi+1.5)).unwrap();
}
