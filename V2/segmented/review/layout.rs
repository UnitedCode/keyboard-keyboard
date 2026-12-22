//! Read seven KiCad 9 boards from V2/segmented. Run from V2/segmented. Writes the two-layer review tables.
use std::{fmt::Write, fs};
pub(crate) fn records<'a>(s: &'a str, key: &'a str) -> impl Iterator<Item = &'a str> {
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
pub(crate) fn field<'a>(s: &'a str, key: &str) -> &'a str {
    s.split_once(key)
        .unwrap()
        .1
        .split(')')
        .next()
        .unwrap()
        .trim()
}
pub(crate) fn xy(s: &str, k: &str) -> [f64; 2] {
    let mut it = field(s, k).split_whitespace().map(|n| n.parse().unwrap());
    [it.next().unwrap(), it.next().unwrap()]
}
use std::collections::BTreeMap as Map;
struct Line<'a> {
    net: &'a str,
    layer: &'a str,
    x: f64,
    y: f64,
    dx: f64,
    dy: f64,
    len: f64,
    w: f64,
}
fn main() {
    let mut data = String::from(
        "board\tlayers\twidth_mm\theight_mm\tbounding_m2_per_100\tvias\ttrack_mm\tinner_tracks_mm\ttracks_on_NC\tsegments\n",
    );
    let mut coupling =
        String::from("board\tlayer\tnet_a\tnet_b\tparallel_mm\tgap_mm\tstart_X_mm\tstart_Y_mm\n");
    let mut unmated = String::from("board\tnet\tpad\ttrace_segments\n");
    let mut stats = String::from(
        "board\tnet\tpins\ttrack_mm\tvias\tmin_width_mm\tend_distance_mm_for_two_pad_nets\n",
    );
    for name in [
        "row-1",
        "row-2",
        "row-3",
        "row-4",
        "row-5",
        "controller",
        "sidecar",
    ] {
        let s = fs::read_to_string(format!("{name}/{name}.kicad_pcb")).unwrap();
        let mut nets = Map::new();
        for net in records(&s, "(net ") {
            if let Some((a, b)) = net.trim_start_matches("(net ").split_once(" \"") {
                nets.insert(a, b.split('"').next().unwrap());
            }
        }
        let mut pads = Map::new();
        for fp in records(&s, "(footprint \"") {
            let rf = fp
                .split_once("(property \"Reference\" \"")
                .unwrap()
                .1
                .split('"')
                .next()
                .unwrap();
            let [x, y] = xy(fp, "(at ");
            let (sn, cs) = field(fp, "(at ")
                .split_whitespace()
                .nth(2)
                .unwrap_or("0")
                .parse::<f64>()
                .unwrap()
                .to_radians()
                .sin_cos();
            for p in records(fp, "(pad \"") {
                if p.contains("(net ") {
                    let k = field(p, "(net ").split_whitespace().next().unwrap();
                    let [a, b] = xy(p, "(at ");
                    pads.entry(k).or_insert_with(Vec::new).push((
                        format!("{}.{}", rf, p.split('"').nth(1).unwrap()),
                        x + cs * a + sn * b,
                        y - sn * a + cs * b,
                    ));
                }
            }
        }
        let mut seg = Vec::new();
        let mut inner = 0.;
        let mut nc = 0;
        for a in records(&s, "(segment") {
            let id = field(a, "(net ");
            let net = nets[id];
            let [x, y] = xy(a, "(start ");
            let [x1, y1] = xy(a, "(end ");
            let (dx, dy) = (x1 - x, y1 - y);
            let len = dx.hypot(dy);
            let w = field(a, "(width ").parse::<f64>().unwrap();
            let layer = field(a, "(layer ").trim_matches('"');
            if layer.starts_with("In") {
                inner += len
            }
            if net.starts_with("unconnected-") {
                nc += 1;
            }
            seg.push(Line {
                net,
                x,
                y,
                dx,
                dy,
                len,
                w,
                layer,
            });
        }
        let mut vias = Map::new();
        for via in records(&s, "(via(")
            .chain(records(&s, "(via\n"))
            .chain(records(&s, "(via "))
        {
            *vias.entry(field(via, "(net ")).or_insert(0usize) += 1;
        }
        for (id, net) in nets {
            let pts = pads.entry(id).or_default();
            let traces: Vec<_> = seg.iter().filter(|l| l.net == net).collect();
            if pts.len() == 1 {
                assert!(
                    net.starts_with("unconnected-") && traces.is_empty() && !vias.contains_key(id),
                    "Single pad with routing or no NC flag on {name} {net}"
                );
                writeln!(unmated, "{name}\t{net}\t{}\t{}", pts[0].0, traces.len()).unwrap();
            }
            if !traces.is_empty() {
                let dist = if pts.len() == 2 {
                    format!("{:.2}", (pts[0].1 - pts[1].1).hypot(pts[0].2 - pts[1].2))
                } else {
                    "-".into()
                };
                writeln!(
                    stats,
                    "{name}\t{net}\t{}\t{:.2}\t{}\t{:.3}\t{dist}",
                    pts.len(),
                    traces.iter().map(|l| l.len).sum::<f64>(),
                    vias.get(id).unwrap_or(&0),
                    traces.iter().map(|l| l.w).fold(100., f64::min)
                )
                .unwrap();
            }
        }
        let mut min = [999f64; 2];
        let mut max = [-999f64; 2];
        for e in ["(gr_rect", "(gr_line", "(gr_arc"]
            .into_iter()
            .flat_map(|k| records(&s, k))
            .filter(|e| e.contains("Edge.Cuts"))
        {
            for p in ["(start ", "(end "] {
                let v = xy(e, p);
                for i in 0..2 {
                    min[i] = min[i].min(v[i]);
                    max[i] = max[i].max(v[i]);
                }
            }
        }
        let w = max[0] - min[0];
        let h = max[1] - min[1];
        let count = s
            .split_once("(layers")
            .unwrap()
            .1
            .split_once("(setup")
            .unwrap()
            .0
            .matches(".Cu\"")
            .count();
        assert_eq!(count, 2, "Unexpected copper stack on {name}");
        assert_eq!(inner, 0.);
        assert_eq!(nc, 0, "Trace on disconnected pad in {name}");
        writeln!(
            data,
            "{name}\t{count}\t{w:.3}\t{h:.3}\t{:.5}\t{}\t{:.2}\t{inner:.2}\t{nc}\t{}",
            w * h / 10000.,
            vias.values().sum::<usize>(),
            seg.iter().map(|l| l.len).sum::<f64>(),
            seg.len()
        )
        .unwrap();
        for (i, a) in seg.iter().enumerate().filter(|(_, l)| l.len >= 3.) {
            for b in seg[i + 1..]
                .iter()
                .filter(|l| l.len >= 3. && l.net != a.net && l.layer == a.layer)
            {
                let (u, v) = (a.dx / a.len, a.dy / a.len);
                if (u * b.dy - v * b.dx).abs() > 0.001 {
                    continue;
                }
                let (dx, dy) = (b.x - a.x, b.y - a.y);
                let gap = (u * dy - v * dx).abs() - (a.w + b.w) / 2.;
                if gap > 1.0001 {
                    continue;
                }
                let l = u * dx + v * dy;
                let r = l + u * b.dx + v * b.dy;
                let lo = l.min(r).max(0.);
                let parallel = l.max(r).min(a.len) - lo;
                if parallel >= 3. {
                    writeln!(
                        coupling,
                        "{name}\t{}\t{}\t{}\t{parallel:.3}\t{gap:.3}\t{:.3}\t{:.3}",
                        a.layer,
                        a.net,
                        b.net,
                        a.x + lo * u,
                        a.y + lo * v
                    )
                    .unwrap();
                }
            }
        }
    }
    for (n, s) in [
        ("parallel", coupling),
        ("boards", data),
        ("single", unmated),
        ("nets", stats),
    ] {
        fs::write(format!("review/{n}.tsv"), s).unwrap();
    }
}
