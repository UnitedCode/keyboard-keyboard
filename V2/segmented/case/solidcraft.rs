//! Assemble native KiCad 9 exports in a STEP product tree for placement in SolidCraft.
mod recess;
mod solids;
use solids::*;
use std::{env, fs, path::Path, process::Command};
#[allow(dead_code)]
#[path = "../review/layout.rs"]
mod layout;
mod population;
#[path = "../../analysis/stack.rs"]
mod stack;
use population::{fan, grille};
const POLOLU: &str = "5v-2a-step-up-step-down-voltage-regulator-s13v20f5.step";
fn component(
    pcb: &mut String,
    needle: &str,
    path: &Path,
    offset: &str,
    angles: &str,
    count: usize,
) {
    assert!(path.is_file(), "missing {}", path.display());
    let records: Vec<_> = layout::records(pcb, "(model ")
        .filter(|m| m.contains(needle))
        .map(str::to_owned)
        .collect();
    assert_eq!(records.len(), count, "{needle}");
    for m in records {
        let replacement = format!(
            r#"(model "{}" (offset (xyz {offset})) (scale (xyz 1 1 1)) (rotate (xyz {angles})))"#,
            path.display()
        );
        *pcb = pcb.replacen(&m, &replacement, 1);
    }
}
fn boards(tmp: &Path, parts: &Path) {
    let models = env::var("SEED3_MODELS").unwrap();
    assert!(
        Path::new(&models)
            .join("ES_Daisy_Seed3_Rev5.step")
            .is_file()
    );
    let local = [
        ("../../", "switch-envelope", "../switch-envelope.wrl"),
        ("../../", "pot-envelope", "../pot-envelope.wrl"),
        ("../seed/", "SIU0008A", "seed/SIU0008A.wrl"),
    ];
    for (_, name, f) in local {
        save(parts, name, vrml(f));
    }
    for d in [
        "row-1",
        "row-2",
        "row-3",
        "row-4",
        "row-5",
        "controller",
        "sidecar",
    ] {
        let mut pcb = fs::read_to_string(format!("{d}/{d}.kicad_pcb")).unwrap();
        let vendor = Path::new(&models);
        if d == "sidecar" {
            save(parts, "A1-posts", population::pins());
            let module = layout::records(&pcb, "(model ")
                .find(|m| m.contains("ES_Daisy_Seed3_Rev5.step"))
                .unwrap();
            pcb = pcb.replace(
                module,
                &format!(
                    r#"{module}
(model "{}/A1-posts.step" (offset (xyz 0 0 0))(scale (xyz 1 1 1))(rotate (xyz 0 0 0)))"#,
                    parts.display()
                ),
            );

            component(
                &mut pcb,
                "Texas_RUN0010A_WQFN-10_2x2mm_P0.5mm.step",
                &vendor.join("C3662793.stp"),
                "0 0 0.05",
                "0 0 0",
                1,
            );
            component(
                &mut pcb,
                "PH2.wrl",
                &vendor.join("C160352.stp"),
                "0 1.5 0",
                "0 0 0",
                1,
            );
            pcb = pcb.replace(
                "${KIPRJMOD}/../ports/PJ320E.step",
                fs::canonicalize("ports/PJ320E.step")
                    .unwrap()
                    .to_str()
                    .unwrap(),
            );
        }
        for (prefix, name, _) in local {
            pcb = pcb.replace(
                &format!("${{KIPRJMOD}}/{prefix}{name}.wrl"),
                &format!("{}/{name}.step", parts.display()),
            );
        }
        // Only the sidecar carries the module.
        if d == "controller" {
            component(
                &mut pcb,
                "VSSOP-10_3x3mm_P0.5mm.step",
                &vendor.join("C527464.stp"),
                "0 0 0.149084",
                "0 0 0",
                10,
            );
            component(
                &mut pcb,
                "encoder.wrl",
                &vendor.join("EC11E-05SW.STEP"),
                "7.500071 -2.289924 -11.991621",
                "0 0 90",
                1,
            );
            if fan() {
                // Refuse unrelated population changes in future board revisions.
                let mut options: Vec<_> = layout::records(&pcb, "(footprint \"")
                    .filter(|p| p.contains("(attr smd dnp)"))
                    .map(|p| {
                        p.split_once("\"Reference\" \"")
                            .unwrap()
                            .1
                            .split('"')
                            .next()
                            .unwrap()
                    })
                    .collect();
                options.sort_unstable();
                assert_eq!(
                    options,
                    [
                        "C490", "C491", "C492", "J90", "R490", "R491", "U90", "U91", "U92"
                    ]
                );
                pcb = pcb.replace("(attr smd dnp)", "(attr smd)");
                let j9 = layout::records(&pcb, "(footprint \"")
                    .find(|f| f.contains("\"Reference\" \"J9\""))
                    .unwrap();
                assert!(j9.contains("(attr through_hole)"));
                pcb = pcb.replace(
                    j9,
                    &j9.replace("(attr through_hole)", "(attr through_hole dnp)"),
                );
            }
            assert!(!pcb.contains("(property \"Reference\" \"A1\""));
            for group in ["Control", "Analog", "Audio"] {
                assert!(pcb.contains(&format!("KK2:Loom_{group}")));
            }
        }
        let path = tmp.join(format!("{d}.kicad_pcb"));
        fs::write(&path, pcb).unwrap();
        let out = parts.join(format!("{d}.step"));
        let log = Command::new(env::var("KICAD_CLI").unwrap())
            .args([
                "pcb",
                "export",
                "step",
                "--force",
                "--no-dnp",
                "--cut-vias-in-body",
                "-o",
            ])
            .arg(&out)
            .arg(&path)
            .output()
            .unwrap();
        let s = format!(
            "{}{}",
            String::from_utf8_lossy(&log.stdout),
            String::from_utf8_lossy(&log.stderr)
        );
        fs::write(tmp.join(format!("{d}.report")), &s).unwrap();
        println!(
            "{d} {:?} {} missing models",
            log.status.code(),
            s.matches("Could not add").count()
        );
        assert!(
            log.status.success()
                && !s.contains("Could not add")
                && out.exists()
                && !s.contains("Cannot load any VRML")
                && !s.contains("** Error writing STEP")
        );
    }
}
fn main() {
    let args: Vec<_> = env::args().collect();
    assert!(
        args.len() >= 4
            && args[4..]
                .iter()
                .all(|a| matches!(a.as_str(), "--reuse" | "--recess" | "--fan")),
        "solidcraft shell.step scratch-directory delivery-directory [--reuse] [--recess] [--fan]"
    );
    let tmp = Path::new(&args[2]);
    assert!(tmp.is_absolute() && tmp.is_dir());
    let dest = Path::new(&args[3]);
    let parts = dest.join("Parts");
    assert!(parts.is_absolute() && !parts.to_str().unwrap().contains(['"', '\\', '\n']));
    fs::create_dir_all(&parts).unwrap();
    let marker = parts.join("rear-population.txt");
    let population = if fan() {
        "thermal V2 fan"
    } else {
        "thermal V2 speaker"
    };
    if !args.iter().any(|a| a == "--reuse") {
        boards(tmp, &parts);
        fs::write(marker, population).unwrap();
    } else {
        let previous = fs::read_to_string(marker).unwrap_or_else(|_| "board jacks".into());
        assert_eq!(
            previous, population,
            "re-export the boards for this jack population"
        );
    }
    assemble(Path::new(&args[1]), dest, &parts, tmp);
}

use stack::{MID, RADIUS as R};
use std::{collections::BTreeMap, fmt::Write};
fn rows(file: &str) -> Vec<Vec<String>> {
    fs::read_to_string(file)
        .unwrap()
        .lines()
        .skip(1)
        .map(|l| l.split('\t').map(String::from).collect())
        .collect()
}
fn n(s: &str) -> f64 {
    s.parse().unwrap()
}

struct Part {
    file: String,
    label: String,
    at: P,
    tilt: f64,
    upper: bool,
}
fn pose(x: f64, y: f64, z: f64) -> P {
    let (s, c) = 10f64.to_radians().sin_cos();
    [
        x - 188.30427,
        -0.8 + (y - MID) * c - z * s,
        8.85 + (y - MID) * s + z * c,
    ]
}
// Keep the 0.91 mm KiCad dielectric centered about the 1 mm neutral plane.
fn board(mid: f64) -> (P, f64) {
    let a = (mid - MID) / R;
    let (s, c) = a.sin_cos();
    (
        pose(
            0.,
            MID + (R + 0.455) * s - mid * c,
            R - (R + 0.455) * c - mid * s,
        ),
        10. + a.to_degrees(),
    )
}
fn cable(path: &[P]) -> Solid {
    let mut rings = vec![];
    for (j, p) in path.iter().enumerate() {
        let a = path[j.saturating_sub(1)];
        let b = path[(j + 1).min(path.len() - 1)];
        let dy = b[1] - a[1];
        let dz = b[2] - a[2];
        let d = dy.hypot(dz);
        assert!(d > 0.);
        rings.push(
            [(-3.5, -0.15), (3.5, -0.15), (3.5, 0.15), (-3.5, 0.15)]
                .map(|(x, t)| {
                    [
                        p[0] - path[0][0] + x,
                        p[1] - path[0][1] + t * dz / d,
                        p[2] - path[0][2] - t * dy / d,
                    ]
                })
                .to_vec(),
        );
    }
    loft(rings)
}
// Rear view reverses assembly X. Heights reference the outer seam at 15.18 mm.
const MIDI_CENTERS: [(&str, P); 2] = [
    ("MIDI OUT", [25.4, 111.2, 24.9]),
    ("MIDI IN", [-25.4, 111.2, 24.9]),
];

fn parts_list(parts: &Path) -> Vec<Part> {
    let mut list = Vec::new();
    let mut add = |file: &str, label: &str, at: P, tilt: f64, upper: bool| {
        list.push(Part {
            file: file.into(),
            label: label.into(),
            at,
            tilt,
            upper,
        })
    };
    for name in ["Base", "LeftLeg", "RightLeg"] {
        add("Shell", name, [0., 0., -1.62], 0., false);
    }
    add(
        "sidecar",
        "Unified Seed3 audio USB-C and power",
        [-205.77, 132.42, 1.5],
        0.,
        false,
    );
    fs::copy(
        Path::new(&env::var("SEED3_MODELS").unwrap()).join(POLOLU),
        parts.join("S13V20F5.step"),
    )
    .unwrap();
    add(
        "S13V20F5",
        "Pololu S13V20F5",
        [108.065, 40., 3.35],
        0.,
        false,
    );
    grille(parts, &mut add);
    save(parts, "DIN-180", din());
    for (name, center) in MIDI_CENTERS.into_iter().rev() {
        add("DIN-180", name, center, -90., false);
    }
    save(parts, "Carrier-pad", vec![population::pad()]);
    add(
        "Carrier-pad",
        "Carrier floor pad",
        [-123.27, 48.22, -1.62],
        0.,
        false,
    );
    save(parts, "Haptic", vec![population::shield()]);
    let mounts = rows("shield/windows.tsv");
    assert_eq!(mounts.len(), 10);
    for r in mounts {
        add(
            "Haptic",
            &format!("Haptic {}", r[0]),
            [n(&r[1]), n(&r[2]), n(&r[3])],
            0.,
            false,
        );
    }
    for r in rows("fit.tsv") {
        let name = &r[0];
        let mid = if name == "controller" {
            (n(&r[3]) + n(&r[4])) * 0.5
        } else {
            let keys = rows(&format!("{name}/channels.tsv"));
            assert_eq!(keys.len(), r[1].parse::<usize>().unwrap());
            -keys.iter().map(|k| n(&k[5])).sum::<f64>() / keys.len() as f64
        };
        let (p, t) = board(mid);
        assert!((t - 10. - n(&r[5])).abs() < 0.001);
        add(name, name, p, t, true);
    }
    let mut paths = BTreeMap::<String, Vec<P>>::new();
    for r in rows("flex-paths.tsv") {
        paths
            .entry(format!("FFC-{}", r[0]))
            .or_default()
            .push(pose(n(&r[1]), n(&r[2]), n(&r[3])));
    }
    for (key, path) in paths {
        save(parts, &key, vec![cable(&path)]);
        add(&key, &key, path[0], 0., true);
    }
    // Take only the fitted solids from the earlier assembly. They already use
    // the lower-shell datum and include the 0.07 mm tray adjustment.
    let source = env::var("COVER_MODELS")
        .expect("set COVER_MODELS to the cover-export.json output directory");
    for (file, name) in [("Cover", "Upper frame"), ("Tray", "Curved tray")] {
        let step = format!("{file}.step");
        fs::copy(Path::new(&source).join(&step), parts.join(&step)).unwrap();
        add(file, name, [0.; 3], 0., true);
    }
    assert_eq!(list.len(), if fan() { 33 } else { 32 });
    list
}
fn assemble(case: &Path, dest: &Path, parts: &Path, tmp: &Path) {
    let mut list = parts_list(parts);
    recess::layout(&mut list);
    fs::copy(case, parts.join("Shell.step")).unwrap();
    write_assembly(&list, dest, parts);
    fixtures(&list, parts, tmp);
    // Keep the optional seating envelopes separate from the mounted hardware.
    let mut seats = vec![];
    let mut table = String::from("board\thole\tx_mm\ty_mm\tz_mm\trotate_x_deg\n");
    for row in rows("seats.tsv") {
        let tilt = n(&row[8]);
        let (s, c) = tilt.to_radians().sin_cos();
        let point = |u: f64, z: f64| {
            pose(
                n(&row[4]),
                n(&row[6]) + u * c - z * s,
                n(&row[7]) + u * s + z * c,
            )
        };
        let [x, y, z] = point(0., 0.);
        writeln!(
            table,
            "{}\t{}\t{x:.6}\t{y:.6}\t{z:.6}\t{:.5}",
            row[0],
            row[1],
            tilt + 10.
        )
        .unwrap();
        seats.push(loft(
            [-4., 0.]
                .map(|h| {
                    (0..16)
                        .map(|j| {
                            let (a, b) = (std::f64::consts::TAU * j as f64 / 16.).sin_cos();
                            let mut p = point(2. * a, h);
                            p[0] += 2. * b;
                            p
                        })
                        .collect()
                })
                .to_vec(),
        ));
    }
    assert_eq!(seats.len(), 62);
    save(dest, "Seat-reference", seats);
    fs::write(dest.join("Seat-centers.tsv"), table).unwrap();
}

// Shift only Part 21 references. Preserve numbers in strings such as "Context #1".
fn append(out: &mut String, text: &str, base: usize) -> usize {
    let mut last = base;
    let body = text
        .split_once("\nDATA;")
        .unwrap()
        .1
        .split_once("ENDSEC;")
        .unwrap()
        .0;
    let mut quoted = false;
    let mut chars = body.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\'' {
            quoted = !quoted
        }
        if c == '#' && !quoted && chars.peek().is_some_and(char::is_ascii_digit) {
            let mut id = 0;
            while let Some(x) = chars.next_if(char::is_ascii_digit) {
                id = id * 10 + (x as usize - '0' as usize);
            }
            last = last.max(base + id);
            write!(out, "#{}", base + id).unwrap();
        } else {
            out.push(c)
        }
    }
    assert!(!quoted);
    last + 1
}
fn write_assembly(list: &[Part], dest: &Path, parts: &Path) {
    let mut defs = BTreeMap::new();
    let mut body = String::new();
    let mut offset = 1000;
    let mut doc = Doc::new("Keyboard Keyboard V2");
    let mut manifest = String::from(
        "occurrence\tpart\tx_mm\ty_mm\tz_mm\trotate_x_deg\trotate_y_deg\trotate_z_deg\n",
    );
    for (id, i) in list.iter().enumerate() {
        let [x, y, z] = i.at;
        let inverted = i.file == "ports";
        writeln!(
            manifest,
            "{}\t{}.step\t{x:.6}\t{y:.6}\t{z:.6}\t{:.6}\t{}\t{}",
            i.label,
            i.file,
            i.tilt,
            if inverted { 180 } else { 0 },
            if i.file == "S13V20F5" { 90 } else { 0 }
        )
        .unwrap();
        if !defs.contains_key(&i.file) {
            let src = fs::read_to_string(parts.join(format!("{}.step", i.file))).unwrap();
            if i.file == "Shell" {
                for (num, key) in [(7765, "RightLeg"), (7766, "Base"), (7767, "LeftLeg")] {
                    assert!(
                        src.contains(&format!("#{num}=SHAPE_REPRESENTATION('{key}'")),
                        "Requires the documented Part Studio 1 export"
                    );
                }
            } else if matches!(i.file.as_str(), "Cover" | "Tray") {
                assert_eq!(src.matches("MANIFOLD_SOLID_BREP(").count(), 1);
                assert!(
                    src.contains(&format!("MANIFOLD_SOLID_BREP('{}',", i.label))
                        && src.contains("#16=PRODUCT_DEFINITION(")
                        && src.contains("#13=AXIS2_PLACEMENT_3D(")
                        && src
                            .contains(&format!("#18=SHAPE_REPRESENTATION('{}',(#13),#9);", i.file))
                );
            } else if i.file == "S13V20F5" {
                assert!(
                    src.contains("#31194 = ADVANCED_BREP_SHAPE_REPRESENTATION")
                        && src.contains("#7404 = PRODUCT_DEFINITION")
                );
            } else {
                assert!(
                    src.contains("MANIFOLD_SOLID_BREP")
                        && (src.contains("#5 = PRODUCT_DEFINITION(")
                            || src.contains("#5=PRODUCT_DEFINITION("))
                );
            }
            defs.insert(i.file.clone(), offset);
            offset = append(&mut body, &src, offset);
        }
        // This exact Onshape export contains three independent products.
        // KiCad 9 and our local parts use the same definition, shape and datum IDs.
        let (pd, rep, axis) = match i.label.as_str() {
            "Base" => (13322, 7766, 7787),
            "LeftLeg" => (13323, 7767, 8353),
            "RightLeg" => (13321, 7765, 7768),
            "Upper frame" | "Curved tray" => (16, 18, 13),
            "Pololu S13V20F5" => (7404, 31194, 2762),
            _ => (5, 10, 11),
        };
        let base = defs[&i.file];
        let (s, c) = i.tilt.to_radians().sin_cos();
        let origin = doc.push(format!("CARTESIAN_POINT('',({x:.10},{y:.10},{z:.10}))"));
        let (normal, ref_x) = if i.file == "S13V20F5" {
            (
                doc.push("DIRECTION('',(0.,0.,1.))".into()),
                doc.push("DIRECTION('',(0.,1.,0.))".into()),
            )
        } else if inverted {
            assert_eq!(i.tilt, 0.);
            (
                doc.push("DIRECTION('',(0.,0.,-1.))".into()),
                doc.push("DIRECTION('',(-1.,0.,0.))".into()),
            )
        } else {
            (
                doc.push(format!("DIRECTION('',(0.,{:.12},{c:.12}))", -s)),
                14,
            )
        };
        let ax = doc.item(format!(
            "AXIS2_PLACEMENT_3D('',#{origin},#{normal},#{ref_x})"
        ));
        let usage = doc.push(format!(
            "NEXT_ASSEMBLY_USAGE_OCCURRENCE('{id}','{}','',#5,#{},$)",
            i.label,
            pd + base
        ));
        let rel = doc.push(format!("PRODUCT_DEFINITION_SHAPE('Placement','',#{usage})"));
        let tr = doc.push(format!(
            "ITEM_DEFINED_TRANSFORMATION('','',#{},#{ax})",
            axis + base
        ));
        let rr=doc.push(format!("(REPRESENTATION_RELATIONSHIP('','',#{},#10) REPRESENTATION_RELATIONSHIP_WITH_TRANSFORMATION(#{tr}) SHAPE_REPRESENTATION_RELATIONSHIP())",rep+base));
        doc.push(format!(
            "CONTEXT_DEPENDENT_SHAPE_REPRESENTATION(#{rr},#{rel})"
        ));
    }
    fs::write(dest.join("Placement.tsv"), manifest).unwrap();
    for id in 1..=100 {
        for key in ["HE", "MX"] {
            assert_eq!(body.matches(&format!(",'{key}{id}','',")).count(), 1);
        }
    }
    for id in 40..50 {
        assert_eq!(body.matches(&format!(",'U{id}','',")).count(), 1);
    }
    assert_eq!(body.matches("PRODUCT('ES_Daisy_Seed3_Rev5'").count(), 1);
    doc.data.push_str(&body);
    fs::write(dest.join("Keyboard-Keyboard-V2.step"), doc.finish("")).unwrap();
}
// Submillimetre view registration marks set KiCad's camera framing only.
// They are never included in the assembly or its component files.
fn fixtures(list: &[Part], parts: &Path, tmp: &Path) {
    for view in ["Assembled", "Lower", "Separated", "Deck", "Import"] {
        let mut models = String::new();
        for i in list {
            let mut path = parts.join(format!("{}.step", i.file));
            let [x, y, z] = i.at;
            let z = z + match (view, i.upper) {
                ("Separated", true) => 92.,
                ("Separated", false) => -88.,
                _ => 0.,
            };
            if i.label == "LeftLeg"
                || i.label == "RightLeg"
                || (view == "Lower" && i.upper)
                || (view == "Deck" && !i.upper)
            {
                continue;
            }
            if view == "Import" {
                path = parts.parent().unwrap().join("Keyboard-Keyboard-V2.step");
                writeln!(
                    models,
                    r#"(model "{}" (offset (xyz 0 0 0))(scale (xyz 1 1 1))(rotate (xyz 0 0 0)))"#,
                    path.display()
                )
                .unwrap();
                break;
            }
            writeln!(models,r#"(model "{}" (offset (xyz {x} {y} {z}))(scale (xyz 1 1 1))(rotate (xyz {} {} {})))"#,path.display(),-i.tilt,if i.file=="ports"{180}else{0},if i.file=="S13V20F5"{-90}else{0}).unwrap();
        }
        let txt = format!(
            r#"(kicad_pcb (version 20241229)(generator "pcbnew")(general(thickness 1))
(layers (0 "F.Cu" signal)(31 "B.Cu" signal)(44 "Edge.Cuts" user))
(footprint "View" (layer "F.Cu") (at 0 0)
(property "Reference" "CAD" (at 0 0)(layer "F.Fab"))
{models})
(gr_rect (start -232 -6)(end -231.8 -5.8)(stroke(width 0.05)(type solid))(fill no)(layer "Edge.Cuts"))
(gr_rect (start 231.8 -6)(end 232 -5.8)(stroke(width 0.05)(type solid))(fill no)(layer "Edge.Cuts")))"#
        );
        fs::write(tmp.join(format!("{view}.kicad_pcb")), txt).unwrap();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn carrier_posts_follow_current_holes() {
        let pcb = include_str!("../sidecar/sidecar.kicad_pcb");
        let script = include_str!("recess/fit.json")
            .split_whitespace()
            .collect::<String>();
        for i in [1, 2, 4] {
            let marker = format!("\"Reference\" \"H{i}\"");
            let fp = layout::records(pcb, "(footprint \"")
                .find(|fp| fp.contains(&marker))
                .unwrap();
            let [u, v] = layout::xy(fp, "(at ");
            let x = u - 167.27;
            let y = 133.22 - v;
            let loc = format!(
                "{},{}",
                (x * 100.).round() / 100.,
                (y * 100.).round() / 100.
            );
            assert!(
                script.contains(&format!("[{loc},-1.42]"))
                    && script.contains(&format!("[{loc},-1.6]")),
                "H{i}: {loc}"
            );
        }
    }
    #[test]
    fn debug_and_thermal_geometry() {
        let pins = population::pins();
        assert_eq!(pins.len(), 21);
        let top = pins
            .iter()
            .flat_map(|part| &part.points)
            .map(|p| p[2] + 5.245)
            .fold(f64::NEG_INFINITY, f64::max);
        assert!((top - 14.266).abs() < 1e-6);
        let pad = population::pad();
        let face = &pad.points[..10];
        let area: f64 = face
            .iter()
            .zip(face.iter().cycle().skip(1))
            .map(|(a, b)| a[0] * b[1] - b[0] * a[1])
            .sum();
        assert_eq!(area / 2., 1675.);
    }
    #[test]
    fn midi_mounts_follow_donor_photo_above_seam() {
        let [(out, left), (input, right)] = MIDI_CENTERS;
        assert_eq!((out, input), ("MIDI OUT", "MIDI IN"));
        let scale = (1275.3 - 1057.0) / 50.8;
        assert!((left[0] - right[0] - 50.8).abs() < 0.01);
        for ([x, y, z], center, seam) in [(left, 964.4, 1005.5), (right, 969.4, 1011.5)] {
            assert!((z - 15.18 - (seam - center) / scale).abs() < 0.25);
            assert!(z - 8.55 > 15.38 && z + 8.55 < 34.68);
            assert!((y - 1.5 - 109.7).abs() < 0.01);
            for (source, depth) in [
                (include_str!("../rear/panels.json"), "108"),
                (include_str!("../rear/donor.json"), "105.9"),
                (include_str!("../rear/check-fit.json"), "112.3"),
            ] {
                let compact: String = source.split_whitespace().collect();
                assert!(compact.contains(&format!("[{x},{depth},{z}]")));
            }
        }
    }
    #[test]
    fn references_leave_quoted_text_intact() {
        let mut out = String::new();
        assert_eq!(
            append(
                &mut out,
                "\nDATA;\n#1=PRODUCT('Jack #12','it''s #2',#3);\nENDSEC;",
                50
            ),
            54
        );
        assert_eq!(out, "\n#51=PRODUCT('Jack #12','it''s #2',#53);\n");
    }
    #[test]
    fn rigid_boards_follow_the_tangent_arc() {
        for mid in [59., 121.231855, 177.] {
            let (p, t) = board(mid);
            let (s, c) = t.to_radians().sin_cos();
            let (a, b) = ((mid - MID) / R).sin_cos();
            let center = pose(0., MID + R * a, R * (1. - b));
            let placed = [p[0], p[1] + mid * c - 0.455 * s, p[2] + mid * s + 0.455 * c];
            for i in 0..3 {
                assert!((placed[i] - center[i]).abs() < 1e-8);
            }
        }
    }
}
