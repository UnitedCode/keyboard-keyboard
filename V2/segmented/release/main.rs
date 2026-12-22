use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, fs, path::Path, process::Command};
include!("parse.rs");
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
    let raw = Command::new("unzip")
        .args(["-p", &args[1], "document.json"])
        .output()
        .unwrap();
    assert!(raw.status.success());
    let doc: Value = serde_json::from_slice(&raw.stdout).unwrap();
    let mut bom = String::from("Board,Reference,Value,Footprint,Side,X_mm,Y_mm,Degrees,Assembly\n");
    let mut pin = BTreeMap::new();
    let mut total = 0;
    let mut missing = 0;
    let mut bad = 0;
    for (name, id) in [
        ("controller", 29),
        ("sidecar", 724),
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
                ("controller", "J9" | "U4" | "J12") | ("sidecar", "J31")
            ) {
                assert_eq!(status, "matched", "{name} {r}");
            }
            if r == "J31" || r == "J12" {
                for p in groups(fp).into_iter().filter(|s| s.starts_with("(pad ")) {
                    let k = p.split('"').nth(1).unwrap();
                    if let Ok(n) = k.parse::<usize>() {
                        pin.insert(
                            (r.to_string(), n),
                            sub(p, "net ").split('"').nth(1).unwrap().to_string(),
                        );
                    }
                }
            }
            bom += &format!(
                "{name},{r},\"{}\",\"{item}\",{side},{x},{y},{angle},{status}\n",
                prop(fp, "Value").replace('"', "\"\"")
            );
        }
        println!("{name} {matched} coordinates and sides matched");
        total += matched;
    }
    let mut wires = 0;
    for l in read(&args[3]).lines().skip(1) {
        let f: Vec<_> = l.split('\t').collect();
        let n: usize = f[0].parse().unwrap();
        assert_eq!(f[1], format!("J12.{}", 31 - n));
        for (r, k) in [("J31", n), ("J12", 31 - n)] {
            assert_eq!(pin[&(r.into(), k)], f[3], "{r}.{k}");
        }
        wires += 1;
    }
    assert_eq!((wires, pin.len()), (30, 60));
    println!("30 mapped FFC nets passed. {total} matched. {missing} without occurrence. {bad} different.");
    fs::write("BOM.csv", bom).unwrap();
    assert_eq!(bad, 0);
    assert_eq!(
        (total, missing),
        (611, 99),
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
        &["run", native, "--json-out", "reopened.json", "--quiet"],
    );
    for name in [
        "controller",
        "sidecar",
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
        if name == "sidecar" {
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
