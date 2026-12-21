use std::{fmt::Write, fs};
fn value<'a>(s: &'a str, k: &str) -> &'a str {
    s.split_once(k).unwrap().1.split_once(')').unwrap().0
}
fn main() {
    let board = fs::read_to_string("sidecar/sidecar.kicad_pcb").unwrap();
    let fab = fs::read_to_string(std::env::args().nth(1).unwrap())
        .unwrap()
        .replace("#AFAFAF", "#536577")
        .replace("#F2EDA1", "#3c5668")
        .replace("#D0D2CD", "#253950");
    let fab = &fab[fab.find("<g ").unwrap()..fab.rfind("</svg>").unwrap()];
    let mut svg = String::from(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="1568" height="832" viewBox="0 0 196 104"><rect width="196" height="104" fill="#f7f9fb"/>
<g font-family="Helvetica" fill="#14283c">
<text x="10" y="9" font-size="4.4" font-weight="bold">Keyboard Keyboard V2   /   Seed3 service access</text>
<text x="186" y="8.8" text-anchor="end" font-size="2.2">KiCad   ·   Two layers overlaid   ·   Top view</text>
<g transform="translate(30.78 23.05)"><path d="M2.22 3.95 H16.72 V2.0032 H35.92 V3.95 H145.22 V54.3032 H2.22Z" stroke="#627789" fill="#e6edf1" stroke-width=".2"/>"##,
    );
    write!(
        svg,
        r#"<g transform="translate(-23.95 -42)" stroke-linecap="round"><g opacity=".8">{fab}</g>"#
    )
    .unwrap();
    for seg in board
        .lines()
        .map(str::trim)
        .filter(|s| s.starts_with("(segment("))
    {
        let net = value(seg, "(net ").parse::<usize>().unwrap();
        let color = match net {
            38 | 39 => "#007064",
            56 | 61 => "#c84900",
            66 => "#b02a62",
            3 => "#1651b9",
            _ => continue,
        };
        let w = value(seg, "(width ").parse::<f32>().unwrap().max(0.28);
        write!(
            svg,
            r#"<path d="M{} L{}" stroke="{}" stroke-width="{}"/>"#,
            value(seg, "(start "),
            value(seg, "(end "),
            color,
            w
        )
        .unwrap();
    }
    svg.push_str("</g></g>");
    svg.push_str(r##"<g stroke-width=".24">
<rect x="25.1" y="39.5" width="2" height="14.67" rx=".4" fill="#ad6053"/>
<rect x="10" y="55.27" width="22" height="12" rx="1" fill="#d6ede8" stroke="#007064"/>
<rect x="32" y="56.8" width="7.5" height="8.94" rx=".4" fill="#007064"/>
<text x="21" y="60.8" text-anchor="middle" font-weight="bold" font-size="2.65">USB test</text>
<text x="21" y="64.2" text-anchor="middle" font-size="2.5">22 × 12 mm</text>
<text x="22.9" y="48.1" text-anchor="end" fill="#8e473a" font-size="2.55">Case rib</text>
<path d="M32.5 65.7 V74 H15" stroke="#007064" fill="none"/><text x="15" y="78" font-size="2.65" fill="#007064" font-weight="bold">1.00 mm lip</text>
</g>"##);
    for (x, y, lx, ly, txt, c) in [
        (50.27, 47.1, 57., 18.8, "USB-C   J60", "#c84900"),
        (97., 75.5, 102., 18.8, "eFuse   U60", "#b02a62"),
        (148.2, 52.8, 152., 18.8, "Deck regulator   U32", "#1651b9"),
        (30.42, 72.66, 43., 85.6, "Seed VIN   A1.39", "#1651b9"),
        (52., 92., 73., 85.6, "To deck   J31", "#34485e"),
        (85.27, 89.9, 95., 85.6, "Shunt   J32", "#1651b9"),
        (98., 90.5, 128., 85.6, "Haptic supply   J62", "#b02a62"),
    ] {
        let (px, py) = (x + 6.83, y - 18.95);
        let d = if ly < 20. { 1. } else { -1. };
        write!(svg,r##"<path d="M{lx} {} L{px} {py}" fill="none" stroke="#31465a" stroke-width=".19"/><circle cx="{px}" cy="{py}" r="1.06" fill="{c}" stroke="white" stroke-width=".38"/><text x="{lx}" y="{ly}" text-anchor="middle" fill="{c}" font-size="2.52" font-weight="bold">{txt}</text>"##,ly+if d>0. {1.}else{-3.}).unwrap();
    }
    for (x, c, txt) in [
        (10, "#c84900", "USB input and fused bus"),
        (53, "#007064", "USB data"),
        (88, "#b02a62", "Protected output"),
        (127, "#1651b9", "Isolated Seed leg"),
    ] {
        write!(svg,r#"<rect x="{x}" y="92" width="5" height="1.6" fill="{c}"/><text x="{}" y="93.8" font-size="2.5">{txt}</text>"#,x+7).unwrap();
    }
    svg.push_str(r##"<text x="10" y="100" font-size="2.2" fill="#476279">Selected copper only. J60 powers the carrier. Fit J32 for play. J62 feeds the haptic converter only. Disconnect J60 before service.</text></g></svg>"##);
    fs::write(
        "review/carrier.svg",
        svg.lines()
            .map(str::trim_end)
            .collect::<Vec<_>>()
            .join("\n"),
    )
    .unwrap();
}
