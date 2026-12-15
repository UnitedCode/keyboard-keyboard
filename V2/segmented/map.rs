//! Underside map in developed coordinates, flipped left to right to match the KiCad view.
use super::Geo;
use std::{fmt::Write, fs};

pub(super) fn diagram(boards: &[Geo]) {
    let mut svg = String::from(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="1320" height="660" viewBox="0 0 1320 660">
<title>Keyboard Keyboard V2 mounting and cable map, underside</title>
<rect width="1320" height="660" fill="#f6f5ee"/>
<style>text{font:18px Helvetica,Arial,sans-serif;fill:#1b3440}.title{font-size:32px;font-weight:bold}.id{font-size:16px;font-weight:bold;letter-spacing:1.2px}.key{font-size:14px;font-weight:bold;fill:white;text-anchor:middle}.dim{font-size:16px}</style>
<text x="42" y="51" class="title">V2   /   Screws and row cables</text>
<text x="1278" y="48" text-anchor="end">Underside   •   Rear edge up   •   Encoder at right</text>
<path d="M42 72H1278" stroke="#bbcac6"/>
<text x="42" y="107" class="id">01   /   MATCH THE ROW NUMBERS ON BOTH ENDS</text>
<circle cx="825" cy="101" r="5.6" fill="white" stroke="#1b3440" stroke-width="2"/>
<text x="840" y="107" class="dim">M2 seat</text>
<rect x="946" y="94" width="11" height="14" rx="2" fill="#799998"/>
<text x="968" y="107" class="dim">Hall sensor</text>
<rect x="1098" y="94" width="29" height="14" rx="3" fill="#1b3440"/>
<text x="1139" y="107" class="dim">12-pin socket</text>
"##,
    );
    let x = |a: f64| 132. + 2.55 * (411.82427 - a);
    let y = |a: f64| 138. + 2.55 * (202.638855 + a);
    for (n, b) in boards.iter().enumerate() {
        let title = if n == 0 {
            "DECK".to_string()
        } else {
            format!("ROW {n}")
        };
        let start = y(b.rear);
        let h = y(b.front) - start;
        let color = if n == 0 { "#d2e0e5" } else { "#dce9e5" };
        writeln!(svg,r##"<rect x="132" y="{start}" width="1139.95" height="{h}" rx="3" fill="{color}" stroke="#729292"/>
<text x="42" y="{}" class="id">{title}</text>"##,start+0.5*h+5.).unwrap();
        for &(u, v) in &b.keys {
            writeln!(
                svg,
                r##"<rect x="{:.2}" y="{:.2}" width="9" height="10" rx="2" fill="#799998"/>"##,
                x(u) - 4.5,
                y(v) - 5.
            )
            .unwrap();
        }
        for &(u, v) in &b.holes {
            writeln!(svg,r##"<circle cx="{:.2}" cy="{:.2}" r="5" stroke="#1b3440" stroke-width="1.6" fill="white"><title>{title}   /   X {u}   Y {v} mm</title></circle>"##,x(u),y(v)).unwrap();
        }
    }
    for (n, b) in boards.iter().enumerate().skip(1) {
        let (u, v) = b.sockets[0].1;
        let (_, (_, rear)) = boards[0]
            .sockets
            .iter()
            .find(|(r, _)| *r == format!("J{}", 20 + n))
            .unwrap();
        let px = x(u);
        let c = ["", "#176596", "#9d4c0c", "#764da0", "#03745b", "#af384d"][n];
        writeln!(
            svg,
            r##"<path d="M{px} {} V{}" stroke="{c}" stroke-width="17" opacity=".82"/>
<path d="M{px} {} V{}" stroke="#fff" stroke-width="1.6" stroke-dasharray="5 4" opacity=".8"/>"##,
            y(*rear),
            y(v),
            y(*rear),
            y(v)
        )
        .unwrap();
        for cy in [y(*rear), y(v)] {
            writeln!(
                svg,
                r##"<rect x="{}" y="{}" width="25" height="19" rx="3" fill="#193441"/>
<text class="key" x="{px}" y="{}">R{n}</text>"##,
                px - 12.5,
                cy - 9.5,
                cy + 5.
            )
            .unwrap();
        }
    }
    svg.push_str(r##"<path d="M42 578H1278" stroke="#bbcac6"/>
<text x="42" y="611" class="id">02   /   ASSEMBLE ON THE FRAME</text>
<text x="42" y="639" class="dim">9 seats per strip   •   17 on deck   •   2.2 mm unplated holes   •   4 mm maximum head and post diameter</text>
<text x="1278" y="611" text-anchor="end" class="id">FIVE DIRECT LINKS</text>
<text x="1278" y="639" text-anchor="end" class="dim">Allow 6 mm below the PCB along each cable lane.</text>
</svg>
"##);
    fs::write("segmented/mounts.svg", svg).unwrap();
}
