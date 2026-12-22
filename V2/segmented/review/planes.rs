//! Two-layer ground review. Run from V2/segmented against saved KiCad polygons.
use std::{fmt::Write, fs};
type P = [f64; 2];
const NAMES: [&str; 7] = [
    "row-1",
    "row-2",
    "row-3",
    "row-4",
    "row-5",
    "controller",
    "sidecar",
];
#[path = "layout.rs"]
#[allow(dead_code)]
mod layout;
use layout::{field, records, xy};
fn d([x, y]: P, [a, b]: P) -> f64 {
    (x - a).hypot(y - b)
}
fn near(p: P, list: &[P]) -> f64 {
    list.iter().map(|q| d(p, *q)).fold(f64::INFINITY, f64::min)
}
const STITCH: &str = "6e839002-580c-4eaf-a76";
fn vias(s: &str) -> impl Iterator<Item = &str> {
    records(s, "(via(")
        .chain(records(s, "(via\n"))
        .chain(records(s, "(via "))
}
fn plated(s: &str, new_stitches: bool) -> (Vec<P>, Vec<P>) {
    let mut g = vec![];
    let mut rest = vec![];
    for v in vias(s).filter(|v| new_stitches || !v.contains(STITCH)) {
        let p = xy(v, "(at ");
        if field(v, "(net ") == "1" {
            g.push(p)
        } else {
            rest.push(p)
        }
    }
    for fp in records(s, "(footprint \"") {
        let [x, y] = xy(fp, "(at ");
        let angle = field(fp, "(at ")
            .split_whitespace()
            .nth(2)
            .unwrap_or("0")
            .parse::<f64>()
            .unwrap()
            .to_radians();
        let (sn, cs) = angle.sin_cos();
        for pad in records(fp, "(pad \"") {
            let [a, b] = xy(pad, "(at ");
            let p = [x + a * cs + b * sn, y - a * sn + b * cs];

            if pad.contains(" thru_hole ") && pad.contains("(net 1 \"GND\")") {
                g.push(p)
            }
        }
    }
    (g, rest)
}
fn polygons(s: &str, layer: &str) -> Vec<Vec<P>> {
    records(s, "(zone(")
        .filter(|z| field(z, "(net_name ") == "\"GND\"")
        .flat_map(|z| records(z, "(filled_polygon"))
        .filter(|p| field(p, "(layer ").trim_matches('"') == layer)
        .map(|p| records(p, "(xy ").map(|pt| xy(pt, "(xy ")).collect())
        .collect()
}
fn area(p: &[P]) -> f64 {
    let mut last = p[p.len() - 1];
    let mut sum = 0.;
    for &[x, y] in p {
        sum += x * last[1] - y * last[0];
        last = [x, y]
    }
    sum.abs() * 0.5
}
fn main() {
    let mut table = String::from(
        "board\tfront_mm2\tback_mm2\tstitches\tsignal_and_supply_vias\tmean_before_mm\tmean_after_mm\tp95_before_mm\tp95_after_mm\tmax_before_mm\tmax_after_mm\tgt7_before\tgt7_after\n",
    );
    let mut drawing = String::from(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="2100" height="1176" viewBox="0 0 500 280">
<rect width="500" height="280" fill="#101e26"/>
<g font-family="Helvetica,Arial,sans-serif" fill="#edf4ef">
<text x="12" y="13" font-size="7" font-weight="bold">Keyboard Keyboard  /  V2 ground pours</text>
<text x="12" y="22" font-size="4">Front in green   ·   Back in blue   ·   New ground stitches in gold   ·   Both faces viewed from above</text>
<text x="12" y="29" font-size="3.4">KiCad filled polygons only. Tracks, pad lands and drill clearances inside ground pads are omitted.</text>
"##,
    );
    let mut top = 39.;
    for n in NAMES {
        let s = fs::read_to_string(format!("{n}/{n}.kicad_pcb")).unwrap();
        assert!(s.contains("(net 1 \"GND\")"));
        let (g, other) = plated(&s, true);
        let (base, check) = plated(&s, false);
        assert_eq!(other, check);
        let stats = |list: &[P]| {
            let mut a = other.iter().map(|p| near(*p, list)).collect::<Vec<_>>();
            a.sort_by(f64::total_cmp);
            (
                a.iter().sum::<f64>() / a.len() as f64,
                a[(a.len() * 95).div_ceil(100) - 1],
                a[a.len() - 1],
                a.iter().filter(|&&x| x > 7.).count(),
            )
        };
        let (m0, p0, r0, h0) = stats(&base);
        let (m, p, r, h) = stats(&g);
        let mut depth: f64 = 0.;
        writeln!(
            drawing,
            r#"<text x="12" y="{}" font-size="4.2" font-weight="bold">{}   /   +{} vias</text>"#,
            top,
            n.to_uppercase(),
            g.len() - base.len()
        )
        .unwrap();
        let [f, b] = ["F.Cu", "B.Cu"].map(|layer| {
            let shapes = polygons(&s, layer);
            assert!(!shapes.is_empty());
            let (left,right,front,back)=shapes.iter().flatten().fold((1e4_f64,-1e4_f64,1e4_f64,-1e4_f64),|(a,b,c,d),&[x,y]|(a.min(x),b.max(x),c.min(y),d.max(y)));
            let scale=230./(right-left);
            depth=depth.max((back-front)*scale);
            let (offset,color)=if layer=="F.Cu"{(12.,"#5bc8a2")}else{(258.,"#6cb3da")};
            writeln!(drawing,r#"<g transform="translate({offset} {}) scale({scale}) translate({} {})" fill="{color}">"#,top+3.,-left,-front).unwrap();
            for poly in &shapes{
                drawing.push_str("<path d=\"M");
                for &[x,y] in poly{write!(drawing,"{x:.2},{y:.2} ").unwrap()}
                drawing.push_str("Z\"/>\n");
            }
            let fill = shapes.iter().map(|p| area(p)).sum::<f64>();
            // Check the annulus center and radial samples touch both native ground pours.
            for v in vias(&s).filter(|v| v.contains(STITCH)) {
                let [x, y] = xy(v, "(at ");
                writeln!(drawing,r##"<circle cx="{x}" cy="{y}" r="{}" fill="#ffc746" stroke="#182732" stroke-width="{}"/>"##,1.45/scale,0.35/scale).unwrap();
                for (dx, dy) in [(0., 0.), (0.28, 0.), (-0.28, 0.), (0., 0.28), (0., -0.28)] {
                    assert!(
                        shapes.iter().any(|pts| inside(pts, [x + dx, y + dy])),
                        "{n} {layer} {x} {y}"
                    );
                }
            }
            drawing.push_str("</g>\n");
            fill
        });
        top += depth + 11.;
        assert!(m < m0 && h < h0 && r <= r0);
        writeln!(table,"{n}\t{f:.2}\t{b:.2}\t{}\t{}\t{m0:.2}\t{m:.2}\t{p0:.2}\t{p:.2}\t{r0:.2}\t{r:.2}\t{h0}\t{h}",g.len()-base.len(),other.len()).unwrap();
    }
    drawing.push_str("</g></svg>\n");
    assert!(top < 288., "{top}");
    fs::write("review/views/ground.svg", drawing).unwrap();
    print!("{table}");
    fs::write("review/planes.tsv", table).unwrap();
}
fn inside(pts: &[P], [x, y]: P) -> bool {
    let mut last = *pts.last().unwrap();
    let mut odd = false;
    for &[u, v] in pts {
        if (v > y) != (last[1] > y) && x < u + (last[0] - u) * (y - v) / (last[1] - v) {
            odd = !odd
        }
        last = [u, v]
    }
    odd
}
