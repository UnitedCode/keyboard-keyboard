//! A2 scale check and dry-fit sheet in developed coordinates, viewed from the keys.
use super::{groups, loc, nums, prop, sub};
use std::fmt::Write;
pub fn start() -> String {
    String::from(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="594mm" height="420mm" viewBox="0 0 594 420">
<rect width="594" height="420" fill="white"/>
<style>text{font:4px Helvetica,Arial,sans-serif;fill:#15364b}.title{font-weight:bold;font-size:8px}.key{font-size:2.4px;text-anchor:middle}.label{font-size:3.5px;font-weight:bold;letter-spacing:.4px}</style>
<text x="65" y="35" class="title">Keyboard Keyboard    /    V2 dry fit</text>
<text x="65" y="47">From the keys, rear edge up    •    Flat dimensions in mm    •    Print A2 landscape at actual size or tile at 100%</text>
<path d="M65 61v6M65 64h100M165 61v6M530 90h6M533 90v100M530 190h6" fill="none" stroke="#15364b" stroke-width=".2"/>
<text x="108" y="60">100 mm</text><text x="538" y="140">100 mm</text>
<text x="65" y="81" class="label">01    CHECK BOTH RULERS BEFORE CUTTING</text>
<text x="65" y="276" class="label">02    SIX SEPARATE PIECES</text>
<text x="65" y="287">Black outlines follow Edge.Cuts. Teal crosses are switch centers. Open circles show holes. Orange rings allow fastener clearance.</text>
<text x="65" y="296">The dashed purple outlines are underside socket envelopes. Shaded paths allow 7 mm for ribbons before bends and strain relief.</text>
<text x="65" y="305">Keep the five lanes open below the sensors. Mate R1 to R1, R2 to R2 and so on. Test latch access and bend clearance.</text>
<text x="65" y="329" class="label">03    MODEL M     /     PROVISIONAL TANGENT SEATS</text>
<text x="65" y="340">Cut each board separately. Use nine M2 seats per strip and 17 on the deck. All seats must meet the corresponding rigid plane.</text>
<text x="65" y="349">Rear to front angles     +11.85°   /   +4.24°   /   −0.09°   /   −4.42°   /   −8.75°   /   −13.08°</text>
<text x="65" y="365">Fit check only. Verify on the real shell, custom frame, switches, controls and wiring before committing to hardware. Do not drill from this sheet.</text>
<g transform="translate(100.21573 292.638855)" fill="none" stroke="#132734" stroke-width=".14">
"##,
    )
}
fn xy(s: &str, tag: &str) -> (f64, f64) {
    let a = nums(sub(s, tag));
    (a[0], a[1])
}
pub fn add(svg: &mut String, pcb: &str, row: usize) {
    for g in groups(pcb) {
        if g.starts_with("(gr_") && sub(g, "layer ").contains("Edge.Cuts") {
            let (x, y) = xy(g, "start ");
            let (a, b) = xy(g, "end ");
            let cmd = if g.starts_with("(gr_arc") {
                "A2.032 2.032 0 0 1"
            } else {
                "L"
            };
            if g.starts_with("(gr_rect") {
                writeln!(
                    svg,
                    r#"<rect x="{x}" y="{y}" width="{}" height="{}"/>"#,
                    a - x,
                    b - y
                )
                .unwrap();
            } else {
                writeln!(svg, r#"<path d="M{x} {y} {cmd} {a} {b}"/>"#).unwrap();
            }
        }
        if !g.starts_with("(footprint ") {
            continue;
        }
        let (x, y) = loc(g);
        let name = prop(g, "Reference");
        let angle = nums(sub(g, "at ")).get(2).copied().unwrap_or(0.);
        writeln!(
            svg,
            r#"<g transform="translate({x} {y}) rotate({})">"#,
            -angle
        )
        .unwrap();
        for p in groups(g).into_iter().filter(|p| p.starts_with("(pad ")) {
            let drill = nums(sub(p, "drill "));
            if let Some(&d) = drill.first() {
                let (a, b) = loc(p);
                let w = *drill.get(1).unwrap_or(&d);
                let r = d.min(w) * 0.5;
                let pa = nums(sub(p, "at ")).get(2).copied().unwrap_or(0.);
                writeln!(svg,r#"<rect transform="translate({a} {b}) rotate({})" x="{}" y="{}" width="{d}" height="{w}" rx="{r}"/>"#,angle-pa,-d/2.,-w/2.).unwrap();
            }
        }
        if name == "SW1" {
            assert_eq!(angle, 90.);
            svg.push_str(r##"<circle cx="7.5" cy="2.5" r="7.5" stroke="#c2640c" stroke-dasharray=".6 .4"/><path d="M5.5 2.5h4M7.5 .5v4" stroke="#c2640c" stroke-width=".3"/><text x="0" y="5.5" class="key" stroke="none" transform="translate(7.5 2.5) rotate(90)">ENC</text>"##);
        } else if name == "W1" || name == "W2" {
            let pad = sub(g, "pad ");
            assert!(pad.contains("np_thru_hole") && sub(pad, "net ").is_empty());
            assert_eq!(nums(sub(pad, "drill ")), [3.]);
            writeln!(
                svg,
                r#"<text x="4.5" y="1" class="key" stroke="none">{name}</text>"#
            )
            .unwrap();
        } else if let Some(k) = name.strip_prefix("MX") {
            writeln!(svg,r##"<path d="M-2 0H2M0 -2V2" stroke="#11786d" stroke-width=".3"/><text transform="rotate({angle})" x="0" y="6.5" class="key" stroke="none">{k}</text>"##).unwrap();
        } else if name
            .strip_prefix('H')
            .and_then(|a| a.parse::<usize>().ok())
            .is_some()
        {
            let radius = 2.0;
            writeln!(
                svg,
                r##"<circle r="{radius}" stroke="#c2640c" stroke-dasharray=".6 .4"/>"##
            )
            .unwrap();
        } else if g.starts_with("(footprint \"Connector_FFC-FPC:") {
            writeln!(svg,r##"<rect x="-5.8" y="-4.6" width="11.6" height="7.4" stroke="#764083" stroke-dasharray=".75 .45"/>"##).unwrap();
        }
        svg.push_str("</g>\n");
        if name == "J1" && row != 6 {
            writeln!(svg,r##"<path d="M{x} -157.25V{y}" stroke="#764083" stroke-width="7" opacity=".18"/><text stroke="none" x="-50" y="{}" class="label">R{row}</text>"##,y+6.).unwrap();
        }
        if row == 6 && name.starts_with("J2") && name.len() == 3 {
            writeln!(
                svg,
                r##"<text x="{x}" y="{}" stroke="none" class="key">{name}</text>"##,
                y - 4.
            )
            .unwrap();
        }
    }
}

/// Crop the same CAD paths as the A2 sheet so a local test fits US Letter and A4.
pub fn corner(controller: &str) {
    let drawing = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" width="190mm" height="244mm" viewBox="0 0 190 244">
<title>Keyboard Keyboard V2 — top-left fit check</title>
<defs>
<clipPath id="paper"><rect x="8" y="47" width="163" height="56"/></clipPath>
<clipPath id="detail"><rect x="8" y="122" width="96" height="83"/></clipPath>
<g id="deck" transform="translate(35.21573 202.638855)" fill="none" stroke="#132734" stroke-width=".14">
{controller}
</g>
</defs>
<rect width="190" height="244" fill="white"/>
<style>text{{font:3.4px Helvetica,Arial,sans-serif;fill:#173644}}.title{{font-size:6.5px;font-weight:bold}}.label{{font-size:3.6px;font-weight:bold}}.key{{font-size:2.4px;text-anchor:middle}}.sec{{fill:#11786d;font-weight:bold;letter-spacing:.4px}}</style>
<text x="10" y="12" class="sec">KEYBOARD KEYBOARD    /    V2    •    TOP LEFT</text>
<text x="10" y="23" class="title">Encoder or power switch</text>
<text x="10" y="31">Print at 100% on Letter or A4. Check both rulers before cutting. Viewed from above with rear edge up.</text>
<path d="M10 37v5M10 39.5h100M110 37v5M175 50h5M177.5 50v50M175 100h5" fill="none" stroke="#173644" stroke-width=".22"/>
<text x="55" y="38">100 mm</text><text transform="translate(182 80) rotate(-90)">50 mm</text>
<text x="170" y="41" text-anchor="end" class="sec">ACTUAL SIZE</text>
<g clip-path="url(#paper)"><use xlink:href="#deck" x="10" y="50"/></g>
<path d="M171 50v50.239" stroke="#8297a0" stroke-dasharray="1 1" stroke-width=".2"/>
<text x="10" y="108">Align the rounded corner and mount holes. The dashed right edge is a crop. Check clearance with the lid closed.</text>
<text x="10" y="118" class="sec">DETAIL   /   2.5×</text>
<g clip-path="url(#detail)"><g transform="translate(10 125) scale(2.5)"><use xlink:href="#deck"/></g></g>
<text x="110" y="130" class="label">Encoder fitted</text>
<text x="110" y="138">Place a 15 mm knob on the cross.</text>
<text x="110" y="144">Turn and push through the full stroke.</text>
<text x="110" y="150">Check both nearby M2 heads.</text>
<text x="110" y="162" class="label">Power switch fitted</text>
<text x="110" y="170">Leave the encoder off the PCB.</text>
<text x="110" y="176">Try the switch in a plate adapter.</text>
<text x="110" y="182">Route insulated wires through W1 and</text>
<text x="110" y="188">W2. Both holes are 3 mm across and</text>
<text x="110" y="194">7 mm apart, center to center.</text>
<path d="M10 211H180" stroke="#b6cacf" stroke-width=".3"/>
<text x="10" y="220" class="label">Shaft center from the top-left bounding corner</text>
<text x="10" y="227">14.478 mm right   /   20.158 mm toward the player   •   Orange dashed circle shows the knob envelope.</text>
<text x="10" y="236">Paper fit only. Do not drill from this drawing. Keep supply wiring separate from all encoder contacts.</text>
</svg>
"##
    );
    std::fs::write("segmented/corner.svg", drawing).unwrap();
}

// Left-hand intersection at the service connector, in board coordinates.
pub fn left_edge(pcb: &str, y: f64) -> f64 {
    groups(pcb)
        .into_iter()
        .filter(|g| g.starts_with("(gr_line") && sub(g, "layer ").contains("Edge.Cuts"))
        .filter_map(|g| {
            let (x, a) = xy(g, "start ");
            let (u, b) = xy(g, "end ");
            ((a > y) != (b > y)).then(|| x + (y - a) * (u - x) / (b - a))
        })
        .reduce(f64::min)
        .expect("open carrier outline")
}
pub fn seed(pcb: &str) {
    let a1 = groups(pcb)
        .into_iter()
        .find(|g| g.starts_with("(footprint ") && prop(g, "Reference") == "A1")
        .unwrap();
    let at = nums(sub(a1, "at "));
    assert_eq!(at, [27.88, 87.90, 90.]);
    // Pin 1 to mating face of the fitted Rev5 STEP at 90 degrees.
    let face = at[0] - 2.70875;
    let y = at[1] - 7.66875;
    let left = left_edge(pcb, y);
    let overhang = left - face;
    assert!((0.95..=1.10).contains(&overhang));
    for k in -60..=60 {
        assert!((left_edge(pcb, y + k as f64 / 10.) - left).abs() < 0.001);
    }
    if let Some(path) = std::env::var_os("SEED_STL") {
        // Native KiCad STL, board plus A1 only, no origin override.
        let stl = std::fs::read_to_string(path).unwrap();
        let measured = stl
            .lines()
            .filter_map(|line| line.trim().strip_prefix("vertex "))
            .map(nums)
            .filter(|p| p[2] > 2. && (p[1] + y).abs() < 6.)
            .map(|p| p[0])
            .reduce(f64::min)
            .unwrap();
        assert!((measured - face).abs() < 0.005, "Seed mouth at {measured}");
    }
    println!("Rev5 Seed service face {face:.5}, board edge {left:.5}, overhang {overhang:.5} mm");
    let mut drawing = String::from(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="210mm" height="148mm" viewBox="0 0 210 148">
<rect width="210" height="148" fill="white"/>
<style>text{font-family:Helvetica,Arial,sans-serif;font-size:3.4px;fill:#173644}.h{font-size:5.2px;font-weight:bold}</style>
<text x="20" y="15" class="h">Keyboard Keyboard   /   V2 Seed3</text>
<text x="20" y="22">Two-layer unified carrier   •   1.2 mm FR-4   •   Component side up   •   Rear edge and USB at top</text>
<text x="105" y="34" text-anchor="middle">143.000 mm</text>

<g transform="translate(-15.47 -6.99)" fill="none" stroke="#18384a" stroke-width=".16">
<rect x="25.17125" y="75.76125" width="7" height="8.94" fill="#9bc9da"/>
<rect x="26.05" y="70.96" width="51.4" height="18.64" fill="#d0ebe5" stroke="none"/>
<rect x="138.45" y="87.60" width="19.1" height="6.4" fill="#e2e5ef" stroke="none"/>"##,
    );
    let mut edges = 0;
    let mut holes = 0;
    for g in groups(pcb) {
        if g.starts_with("(gr_") && sub(g, "layer ").contains("Edge.Cuts") {
            if g.starts_with("(gr_circle") {
                let (x, y) = xy(g, "center ");
                let (a, b) = xy(g, "end ");
                let r = (x - a).hypot(y - b);
                writeln!(drawing, r#"<circle cx="{x}" cy="{y}" r="{r}"/>"#).unwrap();
                holes += 1;
                continue;
            }
            let (x, y) = xy(g, "start ");
            let (a, b) = xy(g, "end ");
            let cmd = if g.starts_with("(gr_arc") {
                let (u, v) = xy(g, "mid ");
                let direction = usize::from((u - x) * (b - y) > (v - y) * (a - x));
                let r = if y > 97. || b > 97. { 0.762 } else { 3. };
                format!("A{r} {r} 0 0 {direction}")
            } else {
                "L".into()
            };
            writeln!(drawing, r#"<path d="M{x} {y} {cmd} {a} {b}"/>"#).unwrap();
            edges += 1;
        }
        if !g.starts_with("(footprint ") {
            continue;
        }
        let (x, y) = loc(g);
        let angle = nums(sub(g, "at ")).get(2).copied().unwrap_or(0.);
        for p in groups(g).into_iter().filter(|s| s.starts_with("(pad ")) {
            let (u, v) = loc(p);
            if p.contains(" smd ") {
                let size = nums(sub(p, "size "));
                let (w, h) = (size[0], size[1]);
                let (a, b) = (u - w * 0.5, v - h * 0.5);
                writeln!(drawing,r##"<rect transform="translate({x} {y}) rotate({})" x="{a}" y="{b}" width="{w}" height="{h}" fill="#c78c47"/>"##,-angle).unwrap();
                continue;
            }
            let r = nums(sub(p, "drill "))[0] / 2.;
            writeln!(
                drawing,
                r#"<circle transform="translate({x} {y}) rotate({})" cx="{u}" cy="{v}" r="{r}"/>"#,
                -angle
            )
            .unwrap();
            holes += 1;
        }
    }
    assert_eq!((edges, holes), (8, 79));
    drawing += r##"</g>
<text x="37" y="74" text-anchor="middle">Seed3</text><text x="132.53" y="96" text-anchor="middle">J31   /   30-contact deck ribbon</text>
<text x="20" y="102">52.300 mm deep   •   J81 OUT, J60 USB-C and J80 IN from left to right when viewed from above</text>
<text x="20" y="110">Print at 100% and check the scale line. Shaded areas are approximate. Dry fit only.</text>
<path d="M20 120v6M20 123h100M120 120v6" stroke="#173644" fill="none" stroke-width=".2"/>
<text x="70" y="130" text-anchor="middle">100 mm</text></svg>
"##;
    std::fs::write("segmented/sidecar/fit.svg", drawing).unwrap()
}
