//! Side elevation in the front-to-rear plane. Both axes use the same scale.
use super::{BTreeMap, MID, Point, RADIUS as R, Write, fs};
pub fn draw(parts: &BTreeMap<String, Point>) {
    let mut svg = String::from(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="1080" height="550" viewBox="0 0 1080 550">
<title>Model M provisional section, front at left, back at right</title>
<rect width="1080" height="550" fill="#f6f7f4"/>
<style>text{font-family:Arial,sans-serif;fill:#183641;font-size:17px}.head{font-size:28px;font-weight:bold}.small{font-size:15px}.label{font-weight:bold;letter-spacing:1px}</style>
<text x="48" y="48" class="head">Keyboard Keyboard V2   /   Model M side profile</text>
<text x="48" y="80">Provisional fit study    ·    272.135 mm PCB radius    ·    4.25 mm standoffs    ·    0.50 mm board</text>
<text x="48" y="131" class="label">01    BENT BOARD</text>
<text x="1032" y="131" text-anchor="end">919 µstrain at each face in pure bending</text>
<text x="48" y="332" class="label">02    FLAT ROWS</text>
<text x="1032" y="332" text-anchor="end">Proposed support angles    /    interconnects omitted</text>
"##,
    );
    let scale = 5.85;
    let x = |a: f64, r: f64| 540. + scale * r * a.sin();
    let y = |a: f64, r: f64, h: f64| h + scale * (r * a.cos() - R);
    let half = 81.407 / R;
    for h in [226., 450.] {
        for (r, c) in [(R + 4.5, "#80909c"), (R, "#ba502b")] {
            if h == 450. && r == R {
                continue;
            }
            writeln!(svg,r#"<path d="M{:.2} {:.2} A{:.2} {:.2} 0 0 0 {:.2} {:.2}" stroke="{c}" fill="none" stroke-width="{}"/>"#,x(-half,r),y(-half,r,h),r*scale,r*scale,x(half,r),y(half,r,h), if r == R { 2.925 } else { 5.85 }).unwrap();
        }
    }
    writeln!(svg,r##"<path d="M71 155 H1009 M540 155 V226" stroke="#5f737a" stroke-dasharray="4 4"/>
<text x="552" y="192">12.09 mm rise</text>
<text x="540" y="281" text-anchor="middle">160.40 mm across the bent board    /    162.814 mm flat</text>"##).unwrap();
    // Center each strip at mean switch Y. The upper control deck needs its own support.
    let mut total = 0;
    for (i, key) in [59, 44, 30, 15, 1, 0].into_iter().enumerate() {
        let (a, label, width, color) = if key == 0 {
            ((177.32 - MID) / R, String::from("Controls"), 48., "#34548a")
        } else {
            let target = parts[&format!("MX{key}")].1;
            let rows: Vec<_> = parts
                .iter()
                .filter(|(r, p)| r.starts_with("MX") && (p.1 - target).abs() < 1.)
                .map(|(_, p)| -p.1)
                .collect();
            total += rows.len();
            let mean = rows.iter().sum::<f64>() / rows.len() as f64;
            ((mean - MID) / R, format!("Row {}", 5 - i), 18.5, "#00766b")
        };
        let cx = x(a, R);
        let cy = y(a, R, 450.);
        let b = width * scale / 2.;
        let deg = a.to_degrees();
        writeln!(svg,r##"<g transform="translate({cx:.2} {cy:.2}) rotate({:.2})"><path d="M-{b:.1} 0 H{b:.1}" stroke="{color}" stroke-width="5.85"/><path d="M0 3 V23" stroke="#80909c" stroke-width="6"/></g>
<text x="{cx:.2}" y="{:.2}" text-anchor="middle" class="small">{label}</text>
<text x="{cx:.2}" y="{:.2}" text-anchor="middle">{deg:+.2}°</text>"##,-deg,cy-42.,cy-20.).unwrap();
    }
    assert_eq!(total, 100);
    svg.push_str(r##"<text x="48" y="519" class="label">FRONT</text>
<text x="540" y="519" text-anchor="middle" class="small">Grey shows the reference steel plate. Supports are schematic.</text>
<text x="1032" y="519" text-anchor="end" class="label">REAR</text></svg>
"##);
    fs::write("mechanical/section.svg", svg).unwrap();
}
