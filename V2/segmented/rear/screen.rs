// Run from V2/segmented. Trace the current USB-C revision and model paired returns.
use std::{f64::consts::PI, fmt::Write, fs};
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
    let dz = if !back {
        0.
    } else if b == "sidecar" {
        -1.2
    } else {
        -1.0
    };
    match b {
        "sidecar" => [x - 167.27, 133.22 - y, 5.25 + dz],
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
    let mut routes = String::from("design\tpath\tcopper_um\tmohm\tvia_mohm\tmV_at_1.6A\n");
    paths(
        &fs::read_to_string("sidecar/sidecar.kicad_pcb").unwrap(),
        &mut routes,
        "sidecar",
    );
    fs::write("case/recess/routes.tsv", routes).unwrap();
    let mut table = String::from(
        "design\tboard\tnet\tlength_mm\tmin_mm\tmax_mm\tvias\tall_series_mohm\tstress_A\tall_series_mV\tall_series_mW\n",
    );
    for (b, n, name, i) in [
        ("sidecar", 56, "VBUS", 1.6),
        ("sidecar", 61, "BUS", 1.6),
        ("sidecar", 66, "RUN", 1.6),
        ("sidecar", 3, "VIN", 0.85),
        ("sidecar", 54, "DECK_REG", 0.45),
        ("controller", 302, "HAP_5V", 0.46),
    ] {
        let file = format!("{b}/{b}.kicad_pcb");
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
            r += 0.022 * l / (w * if b == "sidecar" { 0.060 } else { 0.035 });
            {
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
            {
                let pt = xy(via, "(at ");
                for (k, &p) in keys.iter().enumerate() {
                    let f = norm(wire(p, place(b, pt, true), place(b, pt, false), i));
                    pickup[k] += f;
                    bare[k] += f;
                }
            }
        }
        assert!(r > 0.);
        let design = "usb";
        writeln!(table,"{design}\t{b}\t{name}\t{len:.2}\t{min:.2}\t{max:.2}\t{vias}\t{r:.2}\t{i:.2}\t{:.2}\t{:.2}",i*r,i*i*r).unwrap();
    }
    fs::write("case/recess/traces.tsv", table).unwrap();
    fields(&keys, &pickup, &bare);
    fan(&keys);
}
// Evaluate the optional fan separately so its field never contaminates the
// default speaker report. Field strength at 10 mm is an input, not a rating.
fn fan(keys: &[P]) {
    let depth = fs::read_to_string("case/basket.tsv").unwrap();
    let r = (12.5_f64.hypot(12.5)).ceil() as usize;
    let available = depth
        .lines()
        .nth(r)
        .unwrap()
        .split_once('\t')
        .unwrap()
        .1
        .parse::<f64>()
        .unwrap();
    assert!(available >= 10. + 1.6 + 0.3 + 2.); // fan + seating allowance + inlet gauge
    let board = fs::read_to_string("controller/controller.kicad_pcb").unwrap();
    let jack = records(&board, "(footprint ")
        .find(|s| s.contains("\"Reference\" \"J90\""))
        .unwrap();
    let plug = place("controller", xy(jack, "(at "), false);
    let center = [159., 60., 7.4];
    let mut rows = String::from(
        "key\tdistance_mm\tlead_uT\tdeck_uT\tadded_counts_at_0.2mT\tadded_counts_at_1mT\tcombined_counts_at_1mT\n",
    );
    let stray = fs::read_to_string("case/recess/stray.tsv").unwrap();
    let orig = fs::read_to_string("shield/combined.tsv").unwrap();
    let nets = ["VIN", "FAN_5V"].map(|name| {
        records(&board, "(net ")
            .filter_map(|n| field(n, "(net ").split_once(' '))
            .find_map(|(id, label)| (label.trim_matches('"') == name).then_some(id))
            .unwrap_or_else(|| panic!("missing fan power net {name}"))
    });
    let tracks: Vec<_> = records(&board, "(segment")
        .filter(|g| nets.contains(&field(g, "(net ")))
        .map(|g| {
            ["(start ", "(end "]
                .map(|k| place("controller", xy(g, k), field(g, "(layer ") == "\"B.Cu\""))
        })
        .collect();
    for (i, &p) in keys.iter().enumerate() {
        let distance = norm(sub(p, center));
        let lead = (0..3)
            .flat_map(|axis| [-1.5, 1.5].map(move |gap| paired(p, plug, center, 0.080, axis, gap)))
            .fold(0., f64::max);
        // Pessimistic series sum on the entire VIN tree, no cancellation credit.
        let deck = tracks
            .iter()
            .map(|&[a, b]| norm(wire(p, a, b, 0.081)))
            .sum::<f64>();
        let key = format!("HE{}\t", i + 1);
        for table in [&stray, &orig] {
            assert!(table.lines().nth(i + 1).unwrap().starts_with(&key));
        }
        let prev: f64 = stray
            .lines()
            .nth(i + 1)
            .unwrap()
            .split_whitespace()
            .last()
            .unwrap()
            .parse()
            .unwrap();
        let speaker: f64 = orig
            .lines()
            .nth(i + 1)
            .unwrap()
            .split_whitespace()
            .nth(1)
            .unwrap()
            .parse()
            .unwrap();
        let added =
            |ut: f64| (lead + deck + ut * (10. / distance).powi(3)) * 0.02225 * 4095. / 3300.;
        writeln!(
            rows,
            "HE{}\t{distance:.2}\t{lead:.4}\t{deck:.4}\t{:.4}\t{:.4}\t{:.4}",
            i + 1,
            added(200.),
            added(1000.),
            prev - speaker + added(1000.)
        )
        .unwrap();
    }
    assert_eq!(rows.lines().count(), 101);
    fs::write("rear/fan-field.tsv", rows).unwrap();
}
fn fields(keys: &[P], pickup: &[f64], bare: &[f64]) {
    let mut t = String::from(
        "key\tpaired_PCB_uT\tno_return_PCB_uT\tpaired_leads_uT\tloose_leads_uT\tconverter_uT\tadditional_counts\tcombined_counts\n",
    );
    let old = fs::read_to_string("shield/combined.tsv").unwrap();
    // Coordinates of routing corridors, not measured harness paths. DC-DC magnetic moment is a test input.
    let cables = [
        ([-69.27, 42.72, 5.25], [102., 45., 6.], 1.6),
        ([102., 45., 6.], [-39.57, 73.62, 5.25], 0.85),
        ([-6.57, 73.62, 5.25], [25., 62., 17.], 0.45),
        ([102., 45., 6.], [-56., 75., 30.], 0.46),
    ];
    let inductors = [[102., 45., 6.], [-19.07, 80.42, 5.25]];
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
    fs::write("case/recess/stray.tsv", t).unwrap();
    let mut e = String::from(
        "source\tHz\tpeak_uT\tradius_mm\tR_mohm\tL_nH\tpeak_emf_mV\tpeak_mA\tmean_mW\taxis_at_5mm_uT\tskin_um\tcopper_um\n",
    );
    // One closed copper annulus of 1 mm radial width, across both stacks. Free-space inductance.
    let mu = 4e-7 * PI;
    let rho = 1.72e-8;
    for thickness in [35., 60., 70.] {
        for (src, f, b) in [
            ("haptic", 240., 200.),
            ("audio", 20000., 10.),
            ("PWM", 250000., 10.),
            ("buck", 2e6, 10.),
        ] {
            for radius in [0.003f64, 0.005, 0.01] {
                let area: f64 = 0.001 * thickness * 1e-6;
                let r = rho * 2. * PI * radius / area;
                let l = mu * radius * ((8. * radius / (area / PI).sqrt()).ln() - 2.);
                let omega = 2. * PI * f;
                let emf = omega * b * 1e-6 * PI * radius * radius;
                let i = emf / r.hypot(omega * l);
                let back = mu * i * radius.powi(2) / (2. * radius.hypot(0.005).powi(3));
                writeln!(
                e,
                "{src}\t{f}\t{b}\t{}\t{:.3}\t{:.3}\t{:.5}\t{:.4}\t{:.6}\t{:.4}\t{:.1}\t{thickness}",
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
    }
    fs::write("rear/eddy.tsv", e).unwrap();
}
#[test]
fn cancellation() {
    let p = [1., 1., 1.];
    assert_eq!(paired(p, [0.; 3], [1., 0., 0.], 1., 1, 0.), 0.);
    assert!((norm(wire([0., 10., 0.], [-1000., 0., 0.], [1000., 0., 0.], 1.)) - 20.).abs() < 0.01);
}

// Trace only the selected high-current paths, splitting at T junctions.
// Explicit layer matching prevents a crossing being mistaken for a via.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Node(i32, i32, u8);
fn node(xy: [f64; 2], l: u8) -> Node {
    Node(
        (xy[0] * 1000.).round() as i32,
        (xy[1] * 1000.).round() as i32,
        l,
    )
}
fn paths(s: &str, out: &mut String, design: &str) {
    use std::collections::{BTreeMap, BTreeSet};
    let mut paths = [
        (56, "J60-left-F60", [47.87, 50.8032], [45.87, 55.7032]),
        (56, "J60-right-F60", [52.67, 50.8032], [45.87, 55.7032]),
        (61, "F60-U60", [43.07, 55.7032], [96.8, 74.4]),
        (66, "U60-J62", [97.3, 76.6], [98., 90.5]),
        (66, "J62-J32", [98., 90.5], [86.54, 89.9]),
        (66, "J62-U32", [98., 90.5], [147.3, 52.2]),
        (3, "J32-Seed", [84., 89.9], [30.42, 72.66]),
    ];
    for (id, name, a, b) in &mut paths {
        let mut points = BTreeSet::new();
        let mut traces = vec![];
        let mut holes = vec![];
        for t in records(s, "(segment").filter(|t| field(t, "(net ") == id.to_string()) {
            let layer = match field(t, "(layer ") {
                "\"F.Cu\"" => 0,
                "\"B.Cu\"" => 1,
                _ => panic!(),
            };
            let p = node(xy(t, "(start "), layer);
            let q = node(xy(t, "(end "), layer);
            points.extend([p, q]);
            traces.push((p, q, field(t, "(width ").parse::<f64>().unwrap()));
        }
        for v in records(s, "(via(")
            .chain(records(s, "(via\n"))
            .filter(|v| field(v, "(net ") == id.to_string())
        {
            let at = xy(v, "(at ");
            let d = field(v, "(drill ").parse::<f64>().unwrap();
            let barrel = [0, 1].map(|l| node(at, l));
            points.extend(barrel);
            holes.push((barrel, 0.022 * 1.2 / (PI * d * 0.020)));
        }
        let mut edges = vec![];
        for (barrel, r) in holes {
            for i in 0..2 {
                for j in 0..i {
                    edges.push((barrel[i], barrel[j], 0., r))
                }
            }
        }
        for (p, q, w) in traces {
            let mut pts = vec![];
            for &t in &points {
                if t.2 != p.2 {
                    continue;
                }
                let (u, v) = ((q.0 - p.0) as i64, (q.1 - p.1) as i64);
                let (x, y) = ((t.0 - p.0) as i64, (t.1 - p.1) as i64);
                if u * y == v * x && (0..=u * u + v * v).contains(&(x * u + y * v)) {
                    pts.push(t)
                }
            }
            for z in pts.windows(2) {
                let [u, v] = [z[0], z[1]];
                let len = ((u.0 - v.0) as f64).hypot((u.1 - v.1) as f64) / 1000.;
                edges.push((u, v, len / w, 0.))
            }
        }
        for thickness in [0.035, 0.060] {
            let mut best = BTreeMap::new();
            best.insert(node(*a, 0), (0., 0.));
            for _ in 0..points.len() {
                let mut change = false;
                for &(u, v, sq, h) in &edges {
                    for (x, y) in [(u, v), (v, u)] {
                        if let Some(&(d, l)) = best.get(&x) {
                            let r = d + 0.022 * sq / thickness + h;
                            if !best.contains_key(&y) || best[&y].0 > r {
                                best.insert(y, (r, l + h));
                                change = true
                            }
                        }
                    }
                }
                if !change {
                    break;
                }
            }
            let &(r, via) = best
                .get(&node(*b, 0))
                .unwrap_or_else(|| panic!("missing path {name}"));
            writeln!(
                out,
                "{design}\t{name}\t{:.0}\t{r:.3}\t{via:.3}\t{:.2}",
                1000. * thickness,
                r * 1.60
            )
            .unwrap();
        }
    }
}
