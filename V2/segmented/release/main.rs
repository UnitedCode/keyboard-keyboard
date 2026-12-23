use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, fs, path::Path, process::Command};
include!("parse.rs");
mod fit;
mod surfaces;
fn load(p: &str) -> Value {
    serde_json::from_str(&read(p)).unwrap()
}
fn hash(p: &Path) -> String {
    format!("{:x}", Sha256::digest(fs::read(p).unwrap()))
}
fn files(d: &Path, out: &mut BTreeMap<String, String>) {
    for item in fs::read_dir(d).unwrap() {
        let p = item.unwrap().path();
        let n = p.strip_prefix(".").unwrap().to_str().unwrap();
        if n == "manifest.json" || n.contains("target/") || n.ends_with(".DS_Store") {
            continue;
        }
        if p.is_dir() {
            files(&p, out)
        } else {
            out.insert(n.to_string(), hash(&p));
        }
    }
}
fn main() {
    let args: Vec<_> = std::env::args().collect();
    if args[1] == "prepare-seats" {
        fit::prepare(&args[2]);
        return;
    }
    if args[1] == "drawings" {
        fit::interfaces(&args[2], true);
        return;
    }
    if args[1] == "interfaces" {
        interfaces(&args[2]);
        return;
    }
    if args[1] == "verify" {
        let m = load("manifest.json");
        for (name, expected) in m["sha256"].as_object().unwrap() {
            assert_eq!(hash(Path::new(name)), *expected, "changed {name}");
        }
        println!(
            "Verified {} pinned files",
            m["sha256"].as_object().unwrap().len()
        );
        return;
    }
    if args[1] == "seal" {
        let mut all = BTreeMap::new();
        files(Path::new("."), &mut all);
        assert!(!Path::new("manifest.json").exists());
        let v = json!({"version":args[2],"source_commit":args[3],"parent_assembly_sha256":args[4],"sha256":all});
        fs::write("manifest.json", serde_json::to_vec_pretty(&v).unwrap()).unwrap();
        return;
    }
    if !args.iter().any(|s| s == "--reuse") {
        cli_check(&args[1], &args[2]);
    }
    let asm = load("reopened.json");
    interfaces(&args[2]);
    stack(&asm);
    let raw = Command::new("unzip")
        .args(["-p", &args[1], "document.json"])
        .output()
        .unwrap();
    assert!(raw.status.success());
    let doc: Value = serde_json::from_slice(&raw.stdout).unwrap();
    fit::native(&doc, &asm, &args[1]);
    surfaces::main();
    let mut bom = String::from("Board,Reference,Value,Footprint,Side,X_mm,Y_mm,Degrees,Assembly\n");
    let mut total = 0;
    let mut missing = 0;
    let mut bad = 0;
    for (name, id) in [
        ("controller", 29),
        ("sidecar", 724),
        ("io", 1091),
        ("row-1", 190),
        ("row-2", 296),
        ("row-3", 406),
        ("row-4", 500),
        ("row-5", 602),
    ] {
        geometry(&doc, &asm, name, id);
        let board = read(&format!("{}/{name}/{name}.kicad_pcb", args[2]));
        let mut matched = 0;
        for fp in groups(&board)
            .into_iter()
            .filter(|s| s.starts_with("(footprint "))
        {
            let r = prop(fp, "Reference");
            let item = fp.split('"').nth(1).unwrap();
            let side = sub(fp, "layer ").split('"').nth(1).unwrap();
            let (x, y) = loc(fp);
            let angle = nums(sub(fp, "at ")).get(2).copied().unwrap_or(0.);
            let parent = match (name, r) {
                ("sidecar", "J31") => 1059,
                ("controller", "J12") => 1073,
                _ => id,
            };
            let occ = doc["occurrences"].as_array().unwrap().iter().find(|o| {
                o["parent"] == parent && o["name"].as_str().unwrap().split(" (").next() == Some(r)
            });
            let mut status = "no separate body";
            if let Some(o) = occ {
                let t = &o["transform"];
                // KiCad A1 model offset and the J33 vendor STEP datum from case/solidcraft.rs.
                let (x, y) = match (name, r) {
                    ("sidecar", "A1") => {
                        assert!(fp.contains("16.66875 1.42875 3.1"));
                        (x - 1.42875, y - 16.66875)
                    }
                    ("sidecar", "J33") => (x + 1.5, y),
                    _ => (x, y),
                };
                let rot = t[0][1]
                    .as_f64()
                    .unwrap()
                    .atan2(t[0][0].as_f64().unwrap())
                    .to_degrees();
                let offset = if name == "sidecar" && r == "A1" {
                    assert!(fp.contains("0 0 180"));
                    180.
                } else {
                    0.
                };
                let delta = (rot - angle - offset + 180.).rem_euclid(360.) - 180.;
                assert!(delta.abs() < 0.02, "Angle {name} {r} {angle} {rot:.3}");
                let a = t[3][0].as_f64().unwrap();
                let b = t[3][1].as_f64().unwrap();
                let z = t[3][2].as_f64().unwrap();
                if (x - a).abs() > 0.005 || (y + b).abs() > 0.005 || ((side == "B.Cu") != (z < 0.))
                {
                    println!("Mismatch {name} {r} {x} {y} {side} vs {a} {b} {z}");
                    bad += 1;
                    status = "mismatch";
                } else {
                    matched += 1;
                    status = "matched";
                }
            } else {
                missing += 1;
            }
            if matches!(
                (name, r),
                ("controller", "J9" | "U4" | "J12")
                    | ("sidecar", "J31" | "J90" | "A1")
                    | (
                        "io",
                        "J90" | "J60" | "J80" | "J81" | "D61" | "D63" | "D65" | "F60"
                    )
            ) {
                assert_eq!(status, "matched", "{name} {r}");
            }
            bom += &format!(
                "{name},{r},\"{}\",\"{item}\",{side},{x},{y},{angle},{status}\n",
                prop(fp, "Value").replace('"', "\"\"")
            );
        }
        println!("{name} {matched} coordinates and sides matched");
        total += matched;
    }
    assert_eq!(
        read(&args[3]),
        read(&format!("{}/sidecar/harness.tsv", args[2])),
        "Use the matching harness"
    );
    println!("30 mapped FFC nets passed. {total} matched. {missing} without occurrence. {bad} different.");
    fs::write("BOM.csv", bom).unwrap();
    assert_eq!(bad, 0);
    assert_eq!(
        (total, missing),
        (613, 107),
        "Review component coverage before accepting a new baseline"
    );
}
fn run(app: &str, args: &[&str]) {
    let o = Command::new(app)
        .args(args)
        .output()
        .expect("missing CAD CLI");
    assert!(
        o.status.success(),
        "{app} {args:?} {}",
        String::from_utf8_lossy(&o.stderr)
    );
}
fn geometry(doc: &Value, asm: &Value, name: &str, id: i32) {
    let key = format!("{name}_PCB");
    let body = asm["bodies"]
        .as_array()
        .unwrap()
        .iter()
        .find(|o| o["name"].as_str().unwrap().starts_with(&key))
        .unwrap();
    let pcb = &load(&format!("{name}.json"))["bodies"][0];
    let t = &doc["occurrences"]
        .as_array()
        .unwrap()
        .iter()
        .find(|o| o["component"] == id)
        .unwrap()["transform"];
    let mut error: f64 = 0.;
    for i in 0..3 {
        let v = (0..3)
            .map(|j| pcb["center_of_mass"][j].as_f64().unwrap() * t[j][i].as_f64().unwrap())
            .sum::<f64>()
            + t[3][i].as_f64().unwrap();
        error = error.max((v - body["center_of_mass"][i].as_f64().unwrap()).abs());
    }
    assert!(error < 0.005, "{name} centroid error {error}");
    for k in ["area_mm2", "volume_mm3"] {
        assert!(
            (body[k].as_f64().unwrap() - pcb[k].as_f64().unwrap()).abs() < 0.01,
            "{name} {k}"
        );
    }
    for k in ["closed", "face_types"] {
        assert_eq!(body[k], pcb[k], "{name} {k}");
    }
    println!(
        "{} substrate area, volume, face counts and centroid verified within {:.6} mm",
        name, error
    );
}
fn cli_check(native: &str, dir: &str) {
    let k = std::env::var("KICAD_CLI").unwrap_or("kicad-cli".into());
    let c = std::env::var("SOLIDCRAFT_CLI").unwrap_or("solidcraft-cli".into());
    fs::create_dir_all("checks").unwrap();
    run(
        &c,
        &[
            "run",
            native,
            "--json-out",
            "reopened.json",
            "--out",
            "stack.obj",
            "--chord",
            "0.045",
            "--flat-faces",
            "compact",
            "--curved-faces",
            "chord",
            "--quiet",
        ],
    );
    for name in [
        "controller",
        "sidecar",
        "io",
        "row-1",
        "row-2",
        "row-3",
        "row-4",
        "row-5",
    ] {
        let base = format!("{dir}/{name}/{name}");
        let pcb = format!("{base}.kicad_pcb");
        let s = format!("{name}.step");
        for (kind, ext, cmd) in [("pcb", "pcb", "drc"), ("sch", "sch", "erc")] {
            let p = format!("{base}.kicad_{ext}");
            let out = format!("checks/{name}-{cmd}.json");
            let mut a = vec![
                kind,
                cmd,
                "--severity-error",
                "--exit-code-violations",
                "--format",
                "json",
                "-o",
                &out,
            ];
            if kind == "pcb" {
                a.extend(["--schematic-parity", "--all-track-errors"]);
            }
            a.push(&p);
            run(&k, &a);
        }
        let mut a = vec!["pcb", "export", "step", "--force", "--board-only", "-o", &s];
        if matches!(name, "sidecar" | "io") {
            a.push("--cut-vias-in-body");
        }
        a.push(&pcb);
        run(&k, &a);
        run(
            &c,
            &["run", &s, "--json-out", &format!("{name}.json"), "--quiet"],
        );
    }
}
fn j90(dir: &str) {
    let csv = read(&format!("{dir}/io/Interface.csv"));
    assert_eq!(csv.lines().count(), 31);
    for (file, side, row, part) in [("sidecar", "F", 1.54, "30DS"), ("io", "B", 1.355, "30DP")] {
        let board = read(&format!("{dir}/{file}/{file}.kicad_pcb"));
        let fp: Vec<_> = groups(&board)
            .into_iter()
            .filter(|g| g.starts_with("(footprint ") && prop(g, "Reference") == "J90")
            .collect();
        assert_eq!(fp.len(), 1);
        let f = fp[0];
        for (label, x, y) in [
            ("70", 42.67, 49.5032),
            ("71", 57.87, 49.5032),
            ("80", 38.02, 63.0032),
            ("81", 62.52, 63.0032),
            ("38", 38.27, if file == "io" { 52.89 } else { 52.24 }),
            ("62", 62.27, if file == "io" { 52.89 } else { 52.24 }),
        ] {
            let prefix = if label == "38" || label == "62" {
                "G"
            } else if file == "io" {
                "H"
            } else {
                "S"
            };
            let key = format!("{prefix}{label}");
            let part = groups(&board)
                .into_iter()
                .find(|g| g.starts_with("(footprint ") && prop(g, "Reference") == key)
                .expect("missing mechanical feature");
            let (a, b) = loc(part);
            assert!(
                (a - x).abs() < 0.001 && (b - y).abs() < 0.001,
                "mechanical datum {file} {key}"
            );
            if prefix == "G" {
                let pad = sub(part, "pad ");
                assert_eq!(
                    nums(sub(pad, "drill ")),
                    if file == "io" {
                        vec![3.9]
                    } else {
                        vec![3.9, 5.2]
                    }
                );
            }
        }
        assert!(prop(f, "Value").contains(part));
        assert_eq!(loc(f), (50.27, 62.3));
        assert!(sub(f, "layer ").contains(&format!("{side}.Cu")));
        let mut seen = [false; 30];
        for p in groups(f).into_iter().filter(|g| g.starts_with("(pad ")) {
            let key = p.split('"').nth(1).unwrap();
            if key == "MP" {
                continue;
            }
            let n = key.parse::<usize>().unwrap();
            assert!(!seen[n - 1]);
            seen[n - 1] = true;
            let (x, y) = loc(p);
            assert!((x - (((n - 1) / 2) as f64 - 7.) * 0.4).abs() < 1e-6);
            assert_eq!(y, if n % 2 == 1 { row } else { -row });
            assert!(sub(p, "layers ").contains(&format!("{side}.Cu")));
            let net = sub(p, "net ").split('"').nth(1).unwrap();
            let expected = match n {
                1 => "Audio_out_1",
                3 => "Audio_out_2",
                5 => "Audio_in_1",
                7 => "Audio_in_2",
                11 => "USB_DP",
                13 => "USB_DM",
                17 => "CC1",
                19 => "CC2",
                21..=30 => "BUS",
                _ => "GND",
            };
            assert_eq!(net, expected);
            assert_eq!(csv.lines().nth(n).unwrap(), format!("{n},{expected}"));
        }
        assert!(seen.into_iter().all(|x| x));
        println!("{file} J90 {part} {side}.Cu: 30/30 positions, pitch, row polarity and pad nets pass. 8 signals, 10 BUS, 12 GND.");
    }
}
fn stack(asm: &Value) {
    let body = |name: &str| {
        asm["bodies"]
            .as_array()
            .unwrap()
            .iter()
            .find(|v| v["name"] == name)
            .unwrap()
    };
    let at = |s: &str, k: &str, i: usize| body(s)["bbox"][k][i].as_f64().unwrap();
    let close = |a: f64, b: f64| assert!((a - b).abs() < 0.005, "expected {b} got {a}");
    let bottom = at("sidecar_PCB", "min", 2) - 0.08;
    let top = at("sidecar_PCB", "max", 2) + 0.08;
    let io = at("io_PCB", "min", 2) - 0.08;
    close(bottom, -0.12);
    close(top, 1.08);
    close(io - top, 3.);
    let plug = "DF40C 30 plug";
    let socket = "DF40HC 30 socket";
    close(at(plug, "max", 2), io);
    close(at(socket, "min", 2), top);
    for n in [plug, socket] {
        for (i, v) in [-117., 70.92].into_iter().enumerate() {
            close((at(n, "min", i) + at(n, "max", i)) / 2., v);
        }
    }
    for (n, x, y) in [
        (70, -124.6, 83.7168),
        (71, -109.4, 83.7168),
        (80, -129.25, 70.2168),
        (81, -104.75, 70.2168),
    ] {
        let p = format!("Post{n}");
        close(at(&p, "min", 2), top);
        close(at(&p, "max", 2), io);
        for name in [p, format!("IO M2 {n}")] {
            close(body(&name)["center_of_mass"][0].as_f64().unwrap(), x);
            close(body(&name)["center_of_mass"][1].as_f64().unwrap(), y);
        }
    }
    let f = "Corrected Ribbon";
    assert_eq!(body(f)["closed"], true);
    close(at(f, "min", 2), 1.605);
    close(at("STDC14 socket", "min", 2), 7.051);
    println!("Hook datum, 3 mm finished stack, both J90 bodies, spacer and screw axes and cable datums passed.");
}
fn interfaces(dir: &str) {
    fit::interfaces(dir, false);
    let mut pin = BTreeMap::new();
    j90(dir);
    for (name, reference, datum) in [
        ("sidecar", "J31", (148.0, 92.0)),
        ("controller", "J12", (169.034, -182.102)),
    ] {
        let pcb = read(&format!("{dir}/{name}/{name}.kicad_pcb"));
        let fp = groups(&pcb)
            .into_iter()
            .find(|g| g.starts_with("(footprint ") && prop(g, "Reference") == reference)
            .expect("missing FFC connector");
        assert!(fp.contains("FH12-30S"));
        let (x, y) = loc(fp);
        assert!(
            (x - datum.0).abs() < 0.001 && (y - datum.1).abs() < 0.001,
            "{reference} moved to {x} {y}"
        );
        for pad in groups(fp).into_iter().filter(|p| p.starts_with("(pad ")) {
            if let Ok(id) = pad.split('"').nth(1).unwrap().parse::<usize>() {
                assert!(pin
                    .insert(
                        (reference, id),
                        sub(pad, "net ").split('"').nth(1).unwrap().to_owned()
                    )
                    .is_none());
            }
        }
    }
    let harness = read(&format!("{dir}/sidecar/harness.tsv"));
    let mut seen = std::collections::BTreeSet::new();
    for line in harness.lines().skip(1) {
        let fields: Vec<_> = line.split('\t').collect();
        let id: usize = fields[0].parse().unwrap();
        assert!((1..=30).contains(&id) && seen.insert(id));
        assert_eq!(fields[1], format!("J12.{}", 31 - id));
        for (r, n) in [("J31", id), ("J12", 31 - id)] {
            assert_eq!(pin[&(r, n)], fields[3], "{r}.{n}");
        }
    }
    assert_eq!((seen.len(), pin.len()), (30, 60));
    println!("30 unique FFC contacts map from J31 to J12 in reverse order.");
}
