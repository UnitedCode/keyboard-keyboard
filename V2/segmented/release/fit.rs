// KiCad Y increases toward the player. Row-local +Y points toward the rear.
use super::*;
pub type Frame = [[f64; 4]; 4];
pub struct Seat {
    pub id: String,
    pub board: String,
    pub frame: Frame,
    pub pose: Frame,
    pub jack: String,
}
pub const H: f64 = 3.052;
pub const LAND: f64 = 5.25; // motor envelope bottom above the local row datum
pub fn seats() -> Vec<Seat> {
    let frames: BTreeMap<String, Frame> =
        serde_json::from_str(include_str!("frames.json")).unwrap();
    let mut seats = vec![];
    for (i, line) in include_str!("registration.tsv").lines().skip(1).enumerate() {
        let [id, board, xx, yy, jack]: [&str; 5] =
            line.split('\t').collect::<Vec<_>>().try_into().unwrap();
        assert_eq!(
            id,
            format!("{}{}", i / 2 + 1, if i % 2 == 0 { "L" } else { "R" })
        );
        assert_eq!(jack, format!("J{}", i + 41));
        assert_eq!(board, format!("row-{}", i / 2 + 1));
        let x: f64 = xx.parse().unwrap();
        let y: f64 = yy.parse().unwrap();
        let frame = frames[board];
        let [_, oy, oz, _] = frame[3];
        let c = frame[1][1];
        let s = frame[1][2];
        let mount = |x: f64, v: f64, z: f64| {
            let mut t = frame;
            t[3] = [x, oy - v * c - z * s, oz - v * s + z * c, 1.];
            t
        };
        let pose = mount(x, y, LAND);
        seats.push(Seat {
            id: id.into(),
            board: board.into(),
            frame,
            pose,
            jack: jack.into(),
        });
    }
    assert_eq!(seats.len(), 10);
    seats
}
fn net<'a>(fp: &'a str, pin: usize) -> &'a str {
    let pad = sub(fp, &format!("pad \"{pin}\" "));
    sub(pad, "net ").split('"').nth(1).unwrap()
}
fn drawings(a: &Seat) -> String {
    let mut art = String::new();
    let u = a.pose[3][0] - a.frame[3][0];
    let v = -(a.pose[3][1] - a.frame[3][1]) * a.frame[1][1]
        - (a.pose[3][2] - a.frame[3][2]) * a.frame[1][2];
    let points = [
        (-4.5, -4.5),
        (-1.5, -4.5),
        (-1.5, -6.),
        (1.5, -6.),
        (1.5, -4.5),
        (4.5, -4.5),
        (4.5, 4.5),
        (-4.5, 4.5),
        (-4.5, -4.5),
    ];
    let id = |n: usize| {
        format!(
            "cd0179df-762a-46e8-a712-{}ac43{n:04x}",
            &a.jack[1..]
                .parse::<usize>()
                .map(|x| format!("{x:04}"))
                .unwrap()
        )
    };
    for (n, p) in points.windows(2).enumerate() {
        art+=&format!("(gr_line (start {:.6} {:.6}) (end {:.6} {:.6}) (stroke (width 0.12) (type default)) (layer \"Dwgs.User\") (uuid \"{}\"))\n",u+p[0].0,v+p[0].1,u+p[1].0,v+p[1].1,id(n));
    }
    art+=&format!("(gr_text \"{} {}\" (at {u:.6} {v:.6}) (layer \"Dwgs.User\") (uuid \"{}\") (effects (font (size 0.75 0.75) (thickness 0.12))))\n",a.id,a.jack,id(99));
    art
}
pub fn interfaces(dir: &str, write: bool) {
    let deck = read(&format!("{dir}/controller/controller.kicad_pcb"));
    let connectors = groups(&deck);
    let mut schedule =
        String::from("zone\tcontroller\tpin1\tpin2\tx_mm\ty_mm\tcenter_z_mm\tlead_exit\n");
    let mut art = BTreeMap::<String, String>::new();
    for a in seats() {
        let fp = connectors
            .iter()
            .find(|s| s.starts_with("(footprint ") && prop(s, "Reference") == a.jack)
            .unwrap();
        assert_eq!(prop(fp, "Value"), a.id);
        for (n, suffix) in [(1, "P"), (2, "M")] {
            assert_eq!(net(fp, n), format!("H{}_{suffix}", a.id));
        }
        let [x, y, z, _] = a.pose[3];
        schedule += &format!(
            "{}\t{}\t{}\t{}\t{x:.3}\t{:.3}\t{:.3}\trear\n",
            a.id,
            a.jack,
            net(fp, 1),
            net(fp, 2),
            y - H * a.pose[1][2] / 2.,
            z + H * a.pose[1][1] / 2.
        );
        art.entry(a.board.clone())
            .or_default()
            .push_str(&drawings(&a));
    }
    let schedule_path = format!("{dir}/controller/haptics.tsv");
    if write {
        fs::write(&schedule_path, &schedule).unwrap();
    }
    assert_eq!(read(&schedule_path), schedule);
    for (board, expected) in art {
        let p = format!("{dir}/{board}/{board}.kicad_pcb");
        let mut src = read(&p);
        let tagged = |s: &str| s.contains("cd0179df-762a-46e8-a712-");
        if write {
            let old: Vec<_> = groups(&src)
                .into_iter()
                .filter(|s| tagged(s))
                .map(str::to_owned)
                .collect();
            for g in old {
                let line = g.clone() + "\n";
                src = src.replacen(if src.contains(&line) { &line } else { &g }, "", 1);
            }
            let last = src.rfind(')').unwrap();
            src.insert_str(last, &expected);
            fs::write(&p, &src).unwrap();
        }
        let got: Vec<_> = groups(&src).into_iter().filter(|s| tagged(s)).collect();
        assert_eq!(got.len(), expected.lines().count(), "drawing count {board}");
        for line in expected.lines() {
            assert!(
                got.contains(&line),
                "assembly overlay changed on {board}: {line}"
            )
        }
    }
    println!("Five row overlays and ten controller wire pairs J41-J50 verified.");
}
pub fn prepare(path: &str) {
    let mut doc = load(path);
    for a in seats() {
        let row = doc["occurrences"]
            .as_array_mut()
            .unwrap()
            .iter_mut()
            .find(|o| o["name"] == format!("Haptic {}", a.id) && o["parent"] == 3)
            .unwrap();
        row["transform"] = json!(a.pose);
    }
    fs::write("posed.json", doc.to_string()).unwrap();
}
pub fn native(doc: &Value, asm: &Value, native: &str) {
    let occ = doc["occurrences"].as_array().unwrap();
    let bodies = asm["bodies"].as_array().unwrap();
    let pose = |name: &str| -> Frame {
        let found: Vec<_> = occ
            .iter()
            .filter(|o| o["name"] == name && o["parent"] == 3)
            .collect();
        assert_eq!(found.len(), 1, "{name}");
        serde_json::from_value(found[0]["transform"].clone()).unwrap()
    };
    let close = |a: f64, b: f64| assert!((a - b).abs() < 0.002, "{a} vs {b}");
    for a in seats() {
        let label = format!("Haptic {}", a.id);
        let motor = if a.id == "1L" {
            "Haptic".to_string()
        } else {
            format!("Haptic (merged:1/Keyboard-Keyboard-V2:1/{label})")
        };
        for (name, frame) in [(&label, a.pose), (&a.board, a.frame)] {
            for (actual, chosen) in pose(name).iter().flatten().zip(frame.iter().flatten()) {
                assert!((actual - chosen).abs() < 1e-6, "frame drift: {name}")
            }
        }
        let [x, y, z, _] = a.pose[3];
        let c = a.pose[1][1];
        let s = a.pose[1][2];
        let center = [x, y - H * s / 2., z + H * c / 2.];
        let half = [4.5, 4.5 * c + H * s.abs() / 2., H * c / 2. + 4.5 * s.abs()];
        let b = bodies
            .iter()
            .find(|b| b["name"] == motor)
            .expect("missing LRA");
        assert_eq!(b["closed"], true);
        close(b["volume_mm3"].as_f64().unwrap(), 81. * H);
        for i in 0..3 {
            for (k, d) in [("min", -1.), ("max", 1.)] {
                close(b["bbox"][k][i].as_f64().unwrap(), center[i] + d * half[i]);
            }
        }
    }
    // Compare the original mesh bytes, even if an import was renamed.
    for line in include_str!("plastic.sha256").lines() {
        let (sha, name) = line.split_once("  ").unwrap();
        let f = doc["features"]
            .as_array()
            .unwrap()
            .iter()
            .find(|f| f["file"] == name && f["type"] == "mesh_import")
            .unwrap();
        let path = f["meshes"][0]["mesh_blob"].as_str().unwrap();
        let out = Command::new("unzip")
            .args(["-p", native, path])
            .output()
            .unwrap();
        assert!(out.status.success());
        assert_eq!(
            format!("{:x}", Sha256::digest(out.stdout)),
            sha,
            "changed {name}"
        );
    }
    assert_eq!(pose("COM-09151 grille")[3], [159., 60., 0.5, 1.]);
    println!(
        "Checked ten motor poses and original plastic hashes. Speaker unchanged and unresolved."
    );
}
