//! Pose actual KiCad bare-board exports with six rigid transforms. All dimensions in mm.
#[path = "../analysis/rigid.rs"]
mod rigid;
#[path = "../analysis/stack.rs"]
mod stack;
use stack::{MID, RADIUS as R};
use std::{
    collections::{BTreeMap, BTreeSet},
    env,
    fmt::Write,
    fs,
};
type Pt = (f64, f64);
type Points = BTreeMap<String, Pt>;
fn num(s: &str) -> f64 {
    s.parse().unwrap()
}
fn field<'a>(s: &'a str, tag: &str) -> &'a str {
    s.split_once(tag).unwrap().1.split('"').next().unwrap()
}
fn at(s: &str, tag: &str) -> Pt {
    let mut a = s
        .split_once(tag)
        .unwrap()
        .1
        .split(')')
        .next()
        .unwrap()
        .split_whitespace();
    (num(a.next().unwrap()), num(a.next().unwrap()))
}
fn locations(s: &str) -> Points {
    let mut out = Points::new();
    for fp in s.split("(footprint \"").skip(1) {
        let r = field(fp, "(property \"Reference\" \"");
        assert!(out.insert(r.to_owned(), at(fp, "(at ")).is_none());
    }
    out
}
fn pose(y: f64, mid: f64, z: f64) -> Pt {
    let (s, c) = ((mid - MID) / R).sin_cos();
    (
        MID + (R - z) * s + (y - mid) * c,
        R - (R - z) * c + (y - mid) * s,
    )
}
fn main() {
    let dir = env::args().nth(1).unwrap();
    let base = locations(&fs::read_to_string("keyboard-v2.kicad_pcb").unwrap());
    let mut all = Points::new();
    let mut seats = String::from(
        "board\thole\tx_from_left_mm\ty_from_board_rear_mm\tcad_x_mm\tcad_y_mm\tseat_y_mm\tseat_z_mm\ttilt_deg\n",
    );
    let mut mids = BTreeMap::new();
    let mut sockets = Points::new();
    let mut out = vec![0; 84];
    let mut fit = String::from(
        "board\tkeys\tmounts\tfront_mm\trear_mm\tangle_deg\tgap_to_rear_board_mm\tmax_tangent_error_mm\n",
    );
    let mut prev: Option<Pt> = None;
    let mut svg = String::from(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="1280" height="790" viewBox="0 0 1280 790">
<rect width="1280" height="790" fill="#f7f7f2"/>
<style>text{font:18px Helvetica,Arial,sans-serif;fill:#182e40}.title{font-weight:bold;font-size:31px}.small{font-size:15px}.b{font-weight:bold;letter-spacing:2px;font-size:15px}</style>
<text x="52" y="55" class="title">Keyboard Keyboard   /   Segmented V2</text>
<text x="1228" y="53" text-anchor="end">100 Hall sensors    •    12 pots + encoder    •    5 ribbons</text>
<path d="M52 79H1228 M52 287H1228" stroke="#c1ccca"/>
<text x="52" y="113" class="b">01    RIGID BOARDS ON THE MODEL M ARC</text>
<text x="1228" y="113" text-anchor="end">272.135 mm provisional radius   /   1 mm boards</text>
<text x="52" y="263" class="small">FRONT</text><text x="1228" y="263" text-anchor="end" class="small">REAR</text>
<text x="52" y="323" class="b">02    LOOKING THROUGH THE KEYS</text>
<text x="1228" y="323" text-anchor="end">Ribbon centerlines on the underside   /   J21–J25</text>
"##,
    );
    let sx = |x: f64| 140. + (x + 35.21573) * 2.39;
    let sy = |y: f64| 353. + (202.638855 + y) * 2.39;
    let mut lines = String::new();
    for i in [6, 1, 2, 3, 4, 5] {
        let d = if i == 6 {
            "controller".to_string()
        } else {
            format!("row-{i}")
        };
        let root = "segmented";
        let path = format!("{root}/{d}");
        let pcb = fs::read_to_string(format!("{path}/{d}.kicad_pcb")).unwrap();
        assert!(
            pcb.contains("(general\n\t\t(thickness 1)")
                && pcb.matches("(filled_polygon").count() >= 2
        );
        let pts = locations(&pcb);
        let stl = fs::read_to_string(format!("{dir}/{i}.stl")).unwrap();
        let mut lo = f64::MAX;
        let mut hi = f64::MIN;
        let mut left = f64::MAX;
        let mut right = f64::MIN;
        for v in stl.lines().filter_map(|l| l.trim().strip_prefix("vertex ")) {
            let mut a = v.split_whitespace().map(num);
            let x = a.next().unwrap();
            let y = a.next().unwrap();
            lo = lo.min(y);
            hi = hi.max(y);
            left = left.min(x);
            right = right.max(x);
        }
        assert!((left + 35.21573).abs() < 0.001 && (right - 411.82427).abs() < 0.001);
        if i == 6 {
            assert!((hi - 202.638855).abs() < 0.001)
        }
        if i == 5 {
            assert!((lo - 39.824855).abs() < 0.001)
        }
        let keys: BTreeSet<_> = pts.keys().filter(|k| k.starts_with("MX")).collect();
        let mid = if i == 6 {
            (lo + hi) / 2.
        } else {
            let tsv = fs::read_to_string(format!("{path}/channels.tsv")).unwrap();
            let mut used = BTreeSet::new();
            for line in tsv.lines().skip(1) {
                let a: Vec<_> = line.split_whitespace().collect();
                let k = a[3];
                assert!(used.insert(k));
                assert_eq!(pts[&format!("MX{k}")], (num(a[4]), num(a[5])));
                assert_eq!(pts[&format!("HE{k}")], (num(a[6]), num(a[7])));
            }
            assert_eq!(keys.len(), used.len());
            -keys.iter().map(|k| pts[*k].1).sum::<f64>() / keys.len() as f64
        };
        let mut holes = 0;
        let color = if i == 6 { "#245475" } else { "#11786d" };
        writeln!(svg,r##"<rect x="140" y="{}" width="1068.43" height="{}" fill="{color}" fill-opacity=".13" stroke="{color}"/><text x="52" y="{}" class="b">{}</text>"##,sy(-hi),2.39*(hi-lo),sy(-mid)+5.,if i==6{"CTRL".into()}else{format!("ROW {i}")}).unwrap();
        let mut ordered: Vec<_> = pts.iter().collect();
        ordered.sort_by_key(|(k, _)| {
            k.strip_prefix('H')
                .and_then(|v| v.parse::<usize>().ok())
                .unwrap_or(0)
        });
        for (k, &(x, y)) in ordered {
            let hole = k
                .strip_prefix('H')
                .is_some_and(|s| s.parse::<usize>().is_ok());
            if hole {
                holes += 1;
                let (a, b) = pose(-y, mid, -0.5);
                let tilt = ((mid - MID) / R).to_degrees();
                writeln!(
                    seats,
                    "{d}\t{k}\t{:.6}\t{:.6}\t{x}\t{y}\t{a:.5}\t{b:.5}\t{tilt:.4}",
                    x + 35.21573,
                    y + hi
                )
                .unwrap();
            }
            if i == 6 && matches!(k.as_str(), "J4" | "J5") {
                // New solder pad group origin is at the midpoint (DIN pin 3).
                assert_eq!(base[k], (x + 4., y), "{k}");
                assert!(all.insert(k.clone(), (x, y)).is_none());
                mids.insert(k.clone(), mid);
            }
            if k.starts_with("MX")
                || k.starts_with("HE")
                || k.starts_with("RV")
                || (i == 6 && k == "J3")
            {
                assert_eq!(base[k], (x, y), "{k}");
                assert!(all.insert(k.clone(), (x, y)).is_none());
                mids.insert(k.clone(), mid);
            }
            if k.starts_with("MX") || k.starts_with("RV") || hole {
                let (radius, fill) = if hole {
                    (4.2, "#ffffff")
                } else if k.starts_with("RV") {
                    (12., "#245475")
                } else {
                    (8., "#11786d")
                };
                writeln!(
                    svg,
                    r##"<circle cx="{}" cy="{}" r="{radius}" fill="{fill}" stroke="{color}"/>"##,
                    sx(x),
                    sy(y)
                )
                .unwrap();
            }
        }
        assert_eq!(holes, if i == 6 { 17 } else { 9 });
        if i == 6 {
            // The Mod Mmm datum is independent of the revised mounting pattern.
            let (a, b) = pts["SW1"];
            let (x, y) = (a + 2.5, b - 7.5);
            let (u, v) = base["H1"];
            assert!((x - u - (57.15 - 47.62)).abs() < 1e-5);
            assert!((y - v - (51.400055 - 44.73)).abs() < 1e-5);
            for h in 1..=holes {
                let (u, v) = pts[&format!("H{h}")];
                assert!((x - u).hypot(y - v) > 7.5 + 2.2);
            }
            for name in ["W1", "W2"] {
                let (w, z) = pts[name];
                assert!((x - w).hypot(y - z) > 7.5 + 1.5);
                writeln!(
                    svg,
                    r#"<circle cx="{}" cy="{}" r="3.585" fill="white" stroke="{color}"/>"#,
                    sx(w),
                    sy(z)
                )
                .unwrap();
            }
            writeln!(svg,r##"<circle cx="{}" cy="{}" r="17.925" fill="#233644" stroke="#e49934" stroke-width="3"/>"##,sx(x),sy(y)).unwrap();
            sockets = pts.clone();
        } else {
            let (x, y) = pts["J1"];
            let (x2, y2) = sockets[&format!("J{}", 20 + i)];
            assert_eq!(x, x2);
            let x = sx(x);
            writeln!(lines,r##"<path d="M{x} {}V{}" stroke="#d47828" stroke-width="16" opacity=".72"/><text x="{x}" y="{}" text-anchor="middle" class="small">J{}</text>"##,sy(y2),sy(y),sy(y2)-9.,20+i).unwrap();
        }
        rigid::mesh(&stl, mid, &mut out);
        let (u, v) = pose(hi, mid, 0.5);
        let gap = if let Some((a, b)) = prev {
            let g = (u - a).hypot(v - b);
            assert!(u < a && g > 1.2);
            format!("{g:.3}")
        } else {
            "—".to_string()
        };
        prev = Some(pose(lo, mid, 0.5));
        let tilt = ((mid - MID) / R).to_degrees();
        let err = R.hypot((hi - mid).max(mid - lo)) - R;
        writeln!(
            fit,
            "{d}\t{}\t{holes}\t{lo:.4}\t{hi:.4}\t{tilt:.3}\t{gap}\t{err:.3}",
            keys.len()
        )
        .unwrap();
        let (a, b) = pose(lo, mid, 0.);
        let (c, e) = pose(hi, mid, 0.);
        let px = |y: f64| 640. + 6.95 * (y - MID);
        writeln!(svg,r##"<path stroke="{color}" stroke-width="6.95" d="M{} {}L{} {}"/><text x="{}" y="157" text-anchor="middle" class="small">{tilt:.2}°</text>"##,px(a),242.-b*6.95,px(c),242.-e*6.95,px((a+c)/2.)).unwrap();
    }
    assert_eq!(all.len(), 215); // 100 keys, 100 sensors, 12 pots, display and two MIDI groups.
    fs::write("segmented/seats.tsv", seats).unwrap();
    let faces = ((out.len() - 84) / 50) as u32;
    out[80..84].copy_from_slice(&faces.to_le_bytes());
    fs::write("segmented/assembly.stl", out).unwrap();
    fs::write("segmented/assembly.svg", svg + &lines + "</svg>\n").unwrap();
    fs::write("segmented/fit.tsv", &fit).unwrap();
    println!("{fit}");
    pickup(&all, &mids);
}
fn pickup(pts: &Points, mids: &BTreeMap<String, f64>) {
    let mut report =
        String::from("sensor\tother_99_counts\twith_wiring_and_speaker_100mm_counts\n");
    let mut max = 0_f64;
    for i in 1..=100 {
        let h = format!("HE{i}");
        let (x, y) = pts[&h];
        let mid = mids[&h];
        let (y, z) = pose(-y, mid, 0.);
        let (sn, cs) = ((mid - MID) / R).sin_cos();
        let mut total = 0.;
        for j in 1..=100 {
            if i == j {
                continue;
            }
            let key = format!("MX{j}");
            let (a, b) = pts[&key];
            let m = mids[&key];
            let (s, c) = ((m - MID) / R).sin_cos();
            let dipole = |travel: f64| {
                let (u, v) = pose(-b, m, travel);
                let d2 = (a - x).powi(2) + (u - y).powi(2) + (v - z).powi(2);
                (3. * ((v - z) * c - (u - y) * s) * ((v - z) * cs - (u - y) * sn)
                    - d2 * (s * sn + c * cs))
                    / d2.powf(2.5)
            };
            total += 20. * (dipole(3.5) - dipole(7.)).abs()
                / (2. / 3.5_f64.powi(3) - 2. / 7_f64.powi(3));
        }
        let counts = 0.02225 * 4095. / 3.3;
        let sum = counts * (total + 0.01 + 0.5 * 0.3_f64.powi(3));
        max = max.max(sum);
        writeln!(report, "HE{i}\t{:.2}\t{:.2}", total * counts, sum).unwrap();
    }
    println!("Max modeled pickup {max:.2} counts");
    assert!(max < 20.);
    fs::write("segmented/hall.tsv", report).unwrap();
}
