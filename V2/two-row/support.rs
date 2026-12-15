//! Insulating support concept. Coordinates match pair-fit.stl for CAD import.
use super::{MID, Points, R, pose, triangles};
use std::fmt::Write;
pub fn start() -> String {
    let mut s = String::from(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1280 655" width="1280" height="655">
<title>Two rigid keyboard rows on interrupted insulating rails</title>
<style>text{font:18px Arial,sans-serif;fill:#173644}.h{font-size:32px;font-weight:bold}.l{font-weight:bold;letter-spacing:1px;font-size:16px}.s{font-size:15px}</style>
<rect width="1280" height="655" fill="#f7f6f0"/>
<text x="50" y="54" class="h">Keyboard Keyboard   /   Two-row fit</text>
<text x="1230" y="50" text-anchor="end" class="l">V2     •     MODEL M     /     40 KEYS</text>
<path d="M50 80H1230 M50 402H1230" stroke="#a7b8ba"/>
<text x="50" y="115" class="l">01    SIDE SECTION</text>
<text x="1230" y="115" text-anchor="end">4.327° between rows     /     1.32 mm minimum gap</text>
<text x="50" y="258" class="l">FRONT</text><text x="1230" y="258" class="l" text-anchor="end">REAR</text>
<text x="50" y="443" class="l">02    SUPPORT LOCATIONS</text>
<text x="1230" y="443" text-anchor="end">Plan view from above   /   447.04 × 19.20 mm per strip</text>
<g transform="translate(57 625)">
<circle r="7" fill="#147467"/><text x="16" y="6">PCB</text>
<circle cx="155" r="7" fill="#cf752a"/><text x="171" y="6">Insulating rail</text>
<circle cx="390" r="7" fill="#526b78"/><text x="406" y="6">Steel backplate</text>
<circle cx="640" r="7" fill="#87549c"/><text x="656" y="6">Flex cable corridor</text>
<circle cx="950" r="7" fill="#f7f6f0" stroke="#173644" stroke-width="2"/><text x="966" y="6">Existing mounting hole</text>
</g>"##,
    );
    let center = 640. + (MID - 110.527) * 22.;
    let sr = (R + 5.) * 22.;
    write!(s,r##"<path d="M{:.2} {:.2} A{sr} {sr} 0 0 0 {:.2} {:.2}" stroke="#526b78" stroke-width="22" fill="none"/>"##,center-34.*22.,245.+(R+5.)*(34./(R+5.)).cos()*22.-R*22.,center+13.*22.,245.+(R+5.)*(13./(R+5.)).cos()*22.-R*22.).unwrap();
    s
}
pub fn add(row: usize, mid: f64, fp: &Points, out: &mut Vec<u8>, svg: &mut String) {
    let (sn, cs) = ((mid - MID) / R).sin_cos();
    let cx = 640. + (MID - 110.527 + R * sn) * 22.;
    let cy = 245. - R * (1. - cs) * 22.;
    let deg = ((mid - MID) / R).to_degrees();
    let y = if row == 2 { 488. } else { 554. };
    let x = |u: f64| 125. + (u + 35.21573) * 2.46;
    writeln!(svg,r##"<text x="{cx:.1}" y="164" text-anchor="middle" class="l">ROW {row}    /    {deg:.2}°</text>
<g transform="translate({cx:.2} {cy:.2}) rotate({:.4})">
<rect x="-211.2" y="-11" width="422.4" height="22" fill="#147467"/>
<rect x="-26" y="11" width="52" height="23" rx="4" fill="#173644"/>
<text x="0" y="57" text-anchor="middle" class="s">Hall sensor</text>
<path d="M0 -20V-42" stroke="#173644" stroke-width="2"/>
<rect x="-19" y="-52" width="38" height="11" rx="2" fill="#526b78"/>
</g>
<text x="50" y="{}" class="l">R{row}</text>
<rect x="125" y="{}" width="1099.72" height="47.232" fill="#d6e9e3" stroke="#147467"/>"##,-deg,y+5.,y-23.616).unwrap();
    for (k, &(u, v)) in fp {
        if k.starts_with("MX") {
            writeln!(svg,r##"<rect x="{:.2}" y="{}" width="31" height="25" rx="4" fill="#147467" opacity=".5"/>"##,x(u)-15.5,y-12.5).unwrap()
        }
        if k.starts_with('H') && !k.starts_with("HE") {
            writeln!(svg,r##"<circle cx="{:.2}" cy="{:.2}" r="3.69" stroke="#173644" stroke-width="1.6" fill="#f7f6f0"/>"##,x(u),y+2.46*(v+mid)).unwrap()
        }
    }
    // Rear edge interrupted at mount hardware and cable exits. R3 passes below R2.
    for sign in [-1., 1.] {
        let mut cuts = vec![];
        if sign > 0. {
            for (k, &(u, _)) in fp {
                if k.starts_with('H') && !k.starts_with("HE") {
                    cuts.push((u - 3.6, u + 3.6))
                }
            }
            let u = fp["J1"].0;
            cuts.push((u - 7., u + 7.));
        }
        if row == 2 {
            cuts.push((284. - 6., 284. + 6.))
        }
        cuts.push((411.3, 412.));
        cuts.sort_by(|a, b| a.0.total_cmp(&b.0));
        let (a, b) = if sign > 0. { (7.3, 9.3) } else { (-9.3, -7.3) };
        let bottom = |t: f64| R - ((R + 4.5).powi(2) - t * t).sqrt();
        let mut left = -34.7;
        for (right, next) in cuts {
            if right - left > 2. {
                let corners: [_; 8] = std::array::from_fn(|i| {
                    let t = if i & 2 == 0 { a } else { b };
                    let z = if i & 4 == 0 { bottom(t) } else { -0.5 };
                    pose(
                        [
                            if i & 1 == 0 { left } else { right },
                            mid + t,
                            (z + 0.5) * 0.91,
                        ],
                        mid,
                    )
                });
                let mut faces = vec![];
                for [i, j, k, l] in [
                    [0, 2, 3, 1],
                    [4, 5, 7, 6],
                    [0, 1, 5, 4],
                    [2, 6, 7, 3],
                    [0, 4, 6, 2],
                    [1, 3, 7, 5],
                ] {
                    for p in [i, j, k, i, k, l] {
                        faces.push(corners[p])
                    }
                }
                triangles(&faces, out);
                writeln!(
                    svg,
                    r##"<rect x="{:.2}" y="{:.2}" width="{:.2}" height="4.92" fill="#cf752a"/>"##,
                    x(left),
                    y - 2.46 * b,
                    x(right) - x(left)
                )
                .unwrap();
            }
            left = next;
        }
        writeln!(svg,r##"<polygon transform="translate({cx:.2} {cy:.2}) rotate({:.4})" points="{},11 {},11 {},{} {},{}" fill="#cf752a"/>"##,-deg,a*22.,b*22.,b*22.,-bottom(b)*22.,a*22.,-bottom(a)*22.).unwrap();
    }
    writeln!(
        svg,
        r##"<path d="M{:.1} {} V458" stroke="#87549c" stroke-width="15" stroke-opacity=".72"/>"##,
        x(fp["J1"].0),
        y - 8.
    )
    .unwrap();
}
