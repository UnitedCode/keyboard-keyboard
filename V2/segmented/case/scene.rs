//! Generate SolidCraft actions from the actual occurrence tree, never from old numeric IDs.
//! Usage: scene <scratch dir> <delivery dir>. Requires jq.
use std::{collections::BTreeMap, env, fs, path::Path, process::Command};
fn main() {
    let dir = env::args().nth(1).unwrap();
    let output = env::args().nth(2).unwrap();
    let tmp = Path::new(&dir);
    let tree = Command::new("jq")
        .args([
            "-r",
            r#".[-1].components[]|select(.parent==1)|.occurrences[]|[.name,.id,.grounded]|@tsv"#,
        ])
        .arg(tmp.join("index.json"))
        .output()
        .unwrap();
    assert!(tree.status.success());
    let tree = String::from_utf8(tree.stdout).unwrap();
    let mut ids = BTreeMap::new();
    for row in tree.lines() {
        let mut col = row.split('\t');
        let name = col.next().unwrap();
        let id = col.next().unwrap().parse::<u32>().unwrap();
        assert_eq!(col.next(), Some("false"));
        assert!(ids.insert(name, id).is_none());
    }
    let placement = fs::read_to_string(Path::new(&output).join("Placement.tsv")).unwrap();
    let mut moves = Vec::new();
    let mut hide = Vec::new();
    let mut cover = Vec::new();
    let mut log = String::from("part\toccurrence\tinterior_hidden\n");
    assert_eq!(ids.len(), placement.lines().count() - 1);
    for row in placement.lines().skip(1) {
        let name = row.split('\t').next().unwrap();
        let id = ids.remove(name).unwrap();
        let upper = name.starts_with("row-")
            || name.starts_with("FFC-")
            || matches!(name, "controller" | "Upper frame" | "Curved tray");
        if matches!(name, "Upper frame" | "Curved tray") {
            cover.push(format!("[2,{id}]"));
        }
        if upper {
            hide.push(format!("[2,{id}]"));
        }
        log.push_str(&format!("{name}\t{id}\t{upper}\n"));
        if name == "Base" {
            continue;
        }
        for z in [12, -12] {
            moves.push(format!(r#"{{"command":"occurrence.drag","params":{{"path":[2,{id}],"at":[0,0,0],"point":[0,0,{z}]}}}}"#));
        }
    }
    assert!(ids.is_empty());
    assert_eq!(hide.len(), 13);
    moves.push(r#"{"command":"component.list","params":{"compact":true}}"#.into());
    fs::write(
        tmp.join("motion.json"),
        format!("{{\"commands\":[{}]}}", moves.join(",\n")),
    )
    .unwrap();
    assert_eq!(cover.len(), 2);
    for (file, paths) in [("interior.json", hide), ("deck.json", cover)] {
        let selection = paths.join(",");
        let commands = format!(
            r#"{{"commands":[{{"command":"browser.visibility","params":{{"visible":false,"paths":[{selection}]}}}}]}}"#
        );
        fs::write(tmp.join(file), commands).unwrap();
    }
    fs::write(Path::new(&output).join("Occurrences.tsv"), log).unwrap();
}
