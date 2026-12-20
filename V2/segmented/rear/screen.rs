//! Run from V2/segmented. Optional first argument holds earlier rear.pcb,
//! seed.pcb and controller.pcb. No geometry is guessed for plane returns.
use std::{env, f64::consts::PI, fmt::Write, fs};
type P = [f64; 3];
fn sub(a: P, b: P) -> P {
    std::array::from_fn(|i| a[i] - b[i])
}
fn norm(a: P) -> f64 {
    a[0].hypot(a[1]).hypot(a[2])
}
fn records<'a>(s: &'a str, key: &'a str) -> impl Iterator<Item = &'a str> {
    s.match_indices(key).map(move |(i, _)| {
        let mut d = 0;
        for (j, b) in s[i..].bytes().enumerate() {
            match b {
                b'(' => d += 1,
                b')' => d -= 1,
                _ => {}
            }
            if d == 0 {
                return &s[i..=i + j];
            }
        }
        panic!("unterminated {key}")
    })
}
fn field<'a>(s: &'a str, key: &str) -> &'a str {
    s.split_once(key)
        .unwrap()
        .1
        .split(')')
        .next()
        .unwrap()
        .trim()
}
fn xy(s: &str, k: &str) -> [f64; 2] {
    let mut it = field(s, k).split_whitespace().map(|n| n.parse().unwrap());
    [it.next().unwrap(), it.next().unwrap()]
}
fn keys() -> Vec<P> {
    let mut keys = vec![[0.; 3]; 100];
    for row in 1..=5 {
        let file = fs::read_to_string(format!("row-{row}/channels.tsv")).unwrap();
        let v: Vec<Vec<f64>> = file
            .lines()
            .skip(1)
            .map(|l| l.split_whitespace().map(|s| s.parse().unwrap()).collect())
            .collect();
        let mid = v.iter().map(|r| -r[5]).sum::<f64>() / v.len() as f64;
        let (s, c) = ((mid - 121.231855) / 272.135).sin_cos();
        let (u, w) = 10f64.to_radians().sin_cos();
        for r in v {
            let off = -r[7] - mid;
            let y = 273.135 * s + off * c;
            let z = 272.135 - 273.135 * c + off * s;
            keys[r[3] as usize - 1] =
                [r[6] - 188.30427, -0.8 + y * w - z * u, 8.85 + y * u + z * w];
        }
    }
    assert!(keys.iter().all(|p| p[2] > 0.));
    keys
}
fn place(b: &str, [x, y]: [f64; 2], back: bool) -> P {
    let dz = if back { -1.2 } else { 0. };
    match b {
        "rear" => [84. + x, 103. - y, 8. + dz],
        "seed" => [x - 205.77, 132.42 - y, 1.5 + dz],
        _ => {
            let (s, c) = 21.850889f64.to_radians().sin_cos();
            [
                x - 188.30427,
                -111.36551 - c * y - s * dz,
                -42.226664 - s * y + c * dz,
            ]
        }
    }
}
// Finite straight segment, mm, amps, microtesla. Midpoint integration in <=1 mm elements.
fn wire(p: P, a: P, b: P, i: f64) -> P {
    let d = sub(b, a);
    let n = norm(d).ceil().max(1.);
    let mut out = [0.; 3];
    for j in 0..n as usize {
        let r = sub(
            p,
            std::array::from_fn(|k| a[k] + d[k] * (j as f64 + 0.5) / n),
        );
        let k = 100. * i / (n * norm(r).powi(3));
        for t in 0..3 {
            let (u, v) = ((t + 1) % 3, (t + 2) % 3);
            out[t] += k * (d[u] * r[v] - d[v] * r[u])
        }
    }
    out
}
fn shift(mut p: P, t: usize, h: f64) -> P {
    p[t] += h;
    p
}
fn paired(p: P, a: P, b: P, i: f64, t: usize, gap: f64) -> f64 {
    norm(sub(
        wire(p, a, b, i),
        wire(p, shift(a, t, gap), shift(b, t, gap), i),
    ))
}
fn main() {
    let keys = keys();
    let mut pickup = [0.; 100];
    let mut bare = [0.; 100];
    let old = env::args().nth(1);
    let mut table=String::from("design\tboard\tnet\tlength_mm\tmin_mm\tmax_mm\tvias\tall_series_mohm\tstress_A\tall_series_mV\tall_series_mW\n");
    for (b, n, name, i) in [
        ("rear", 2, "VBUS", 1.6),
        ("rear", 14, "PACK", 1.6),
        ("rear", 22, "BAT", 1.6),
        ("rear", 13, "SYS", 1.6),
        ("rear", 16, "RUN", 1.6),
        ("seed", 53, "PACK_5V", 0.85),
        ("seed", 3, "VIN", 0.85),
        ("seed", 54, "DECK_REG", 0.45),
        ("controller", 302, "HAP_BAT", 0.46),
    ] {
        let mut prior = f64::INFINITY;
        for before in [true, false] {
            let file = if before {
                if let Some(dir) = &old {
                    format!("{dir}/{b}.pcb")
                } else {
                    continue;
                }
            } else {
                format!("{b}/{b}.kicad_pcb")
            };
            let s = fs::read_to_string(file).unwrap();
            assert!(s.contains(&format!("(net {n} \"{name}\")")));
            let selected = |seg: &&str| field(seg, "(net ") == n.to_string();
            let mut len = 0.;
            let (mut min, mut max) = (10f64, 0f64);
            let mut r = 0.;
            for seg in records(&s, "(segment").filter(selected) {
                let w: f64 = field(seg, "(width ").parse().unwrap();
                let back = field(seg, "(layer ") == "\"B.Cu\"";
                let [a, c] = ["(start ", "(end "].map(|key| place(b, xy(seg, key), back));
                let l = norm(sub(a, c));
                len += l;
                min = min.min(w);
                max = max.max(w);
                r += 0.022 * l / (w * 0.035);
                if !before {
                    for (k, &p) in keys.iter().enumerate() {
                        pickup[k] += paired(p, a, c, i, 2, if back { 1.2 } else { -1.2 });
                        bare[k] += norm(wire(p, a, c, i));
                    }
                }
            }
            let mut vias = 0;
            for via in records(&s, "(via(")
                .chain(records(&s, "(via\n"))
                .filter(selected)
            {
                let d: f64 = field(via, "(drill ").parse().unwrap();
                vias += 1;
                r += 0.022 * 1.2 / (PI * d * 0.020);
                if !before {
                    let pt = xy(via, "(at ");
                    for (k, &p) in keys.iter().enumerate() {
                        let f = norm(wire(p, place(b, pt, true), place(b, pt, false), i));
                        pickup[k] += f;
                        bare[k] += f;
                    }
                }
            }
            assert!(r > 0. && r < prior);
            prior = r;
            let design = if before { "original" } else { "wide" };
            writeln!(table,"{design}\t{b}\t{name}\t{len:.2}\t{min:.2}\t{max:.2}\t{vias}\t{r:.2}\t{i:.2}\t{:.2}\t{:.2}",i*r,i*i*r).unwrap();
        }
    }
    fs::write("rear/traces.tsv", table).unwrap();
    fields(&keys, &pickup, &bare);
}

fn fields(keys: &[P], pickup: &[f64], bare: &[f64]) {
    let mut t=String::from("key\tpaired_PCB_uT\tno_return_PCB_uT\tpaired_leads_uT\tloose_leads_uT\tconverter_uT\tadditional_counts\tcombined_counts\n");
    let old = fs::read_to_string("shield/combined.tsv").unwrap();
    // Coordinates of routing corridors, not measured harness paths. DC-DC magnetic moment is a test input.
    let cables = [
        ([67., 51., 5.], [88., 62., 9.], 1.6),
        ([110., 57., 9.], [102., 45., 6.], 1.2),
        ([102., 45., 6.], [-35., 74., 4.], 0.85),
        ([-2., 74., 4.], [25., 62., 17.], 0.45),
        ([120., 57., 9.], [-56., 75., 30.], 0.46),
    ];
    let inductors = [[102., 45., 6.], [-14., 79., 3.]];
    for ((k, &p), line) in keys.iter().enumerate().zip(old.lines().skip(1)) {
        let prev: f64 = line.split_whitespace().last().unwrap().parse().unwrap();
        let harness = |gap| {
            cables
                .iter()
                .map(|&(a, b, i)| {
                    (0..3)
                        .map(|axis| {
                            paired(p, a, b, i, axis, gap).max(paired(p, a, b, i, axis, -gap))
                        })
                        .fold(0., f64::max)
                })
                .sum::<f64>()
        };
        let near = harness(1.5);
        let far = harness(10.);
        let converters = inductors
            .iter()
            .map(|&a| 200. * (10. / norm(sub(p, a))).powi(3))
            .sum::<f64>();
        let delta = (near + pickup[k] + converters) * 0.02225 * 4095. / 3300.;
        writeln!(
            t,
            "HE{}\t{:.4}\t{:.4}\t{near:.4}\t{far:.4}\t{converters:.4}\t{delta:.4}\t{:.4}",
            k + 1,
            pickup[k],
            bare[k],
            prev + delta
        )
        .unwrap();
    }
    assert_eq!(t.lines().count(), 101);
    fs::write("rear/stray.tsv", t).unwrap();
    let mut e=String::from("source\tHz\tpeak_uT\tradius_mm\tR_mohm\tL_nH\tpeak_emf_mV\tpeak_mA\tmean_mW\taxis_at_5mm_uT\tskin_um\n");
    // One closed copper annulus of 1 mm radial width, 35 um thickness. Free-space inductance.
    let mu = 4e-7 * PI;
    let rho = 1.72e-8;
    for (src, f, b) in [
        ("haptic", 240., 200.),
        ("audio", 20000., 10.),
        ("PWM", 250000., 10.),
        ("buck", 2e6, 10.),
    ] {
        for radius in [0.003f64, 0.005, 0.01] {
            let area = 0.001 * 35e-6;
            let r = rho * 2. * PI * radius / area;
            let l = mu * radius * ((8. * radius / (area / PI).sqrt()).ln() - 2.);
            let omega = 2. * PI * f;
            let emf = omega * b * 1e-6 * PI * radius * radius;
            let i = emf / r.hypot(omega * l);
            let back = mu * i * radius.powi(2) / (2. * radius.hypot(0.005).powi(3));
            writeln!(
                e,
                "{src}\t{f}\t{b}\t{}\t{:.3}\t{:.3}\t{:.5}\t{:.4}\t{:.6}\t{:.4}\t{:.1}",
                radius * 1e3,
                r * 1e3,
                l * 1e9,
                emf * 1e3,
                i * 1e3,
                500. * i * i * r,
                back * 1e6,
                1e6 * (2. * rho / (omega * mu)).sqrt()
            )
            .unwrap();
        }
    }
    fs::write("rear/eddy.tsv", e).unwrap();
}
#[test]
fn cancellation() {
    let p = [1., 1., 1.];
    assert_eq!(paired(p, [0.; 3], [1., 0., 0.], 1., 1, 0.), 0.);
    assert!((norm(wire([0., 10., 0.], [-1000., 0., 0.], [1000., 0., 0.], 1.)) - 20.).abs() < 0.01);
}
