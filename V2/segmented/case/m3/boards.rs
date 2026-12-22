#[allow(dead_code)]
mod hardware;
use hardware::*;
#[allow(dead_code)]
mod layout {
    include!("axes.rs");
}
use layout::seats;
include!("fill.rs");
use std::fs;
include!("parse.rs");
fn main() {
    let out = std::env::args()
        .nth(1)
        .expect("pass a new output directory");
    assert!(
        !std::path::Path::new(&out).exists(),
        "use a fresh output directory"
    );
    let he = "../../keyboard_keyboard/kicad/lib";
    fs::create_dir_all(format!("{out}/HE60.pretty")).unwrap();
    fs::copy(
        "../switch-envelope.wrl",
        format!("{out}/switch-envelope.wrl"),
    )
    .unwrap();
    for name in ["MX-1U", "MX-1.5U"] {
        let file = format!("HE60.pretty/{name}.kicad_mod");
        // Omit machine-local STEP paths. The placed switches use the project envelope.
        let mut footprint = read(&format!("{he}/{file}"));
        for part in groups(&footprint.clone()) {
            if part.starts_with("(model \"/") {
                footprint = footprint.replace(part, "");
            }
        }
        fs::write(format!("{out}/{file}"), footprint).unwrap();
    }
    for (path, name) in [(he, "HE60"), ("..", "KK2"), (".", "XL")] {
        fs::copy(
            format!("{path}/{name}.kicad_sym"),
            format!("{out}/{name}.kicad_sym"),
        )
        .unwrap();
    }
    let library = format!("{out}/RowMount.pretty");
    fs::create_dir_all(&library).unwrap();
    for i in 1..=5 {
        let dir = format!("row-{i}");
        let input = format!("{dir}/{dir}.kicad_pcb");
        fs::create_dir_all(format!("{out}/{dir}")).unwrap();
        assert_ne!(
            std::fs::canonicalize(&dir).unwrap(),
            std::fs::canonicalize(format!("{out}/{dir}")).unwrap()
        );
        let symbols = read(&format!("{dir}/sym-lib-table"))
            .replace("../../../keyboard_keyboard/kicad/lib/", "../")
            .replace("../../KK2.", "../KK2.");
        fs::write(format!("{out}/{dir}/sym-lib-table"), symbols).unwrap();
        fs::write(format!("{out}/{dir}/fp-lib-table"),r#"(fp_lib_table (version 7)
 (lib (name "HE60")(type "KiCad")(uri "${KIPRJMOD}/../HE60.pretty")(options "")(descr ""))
 (lib (name "RowMount")(type "KiCad")(uri "${KIPRJMOD}/../RowMount.pretty")(options "")(descr "Row mount")))"#).unwrap();
        for ext in ["kicad_pro", "kicad_sch"] {
            let f = format!("{dir}/{dir}.{ext}");
            fs::copy(&f, format!("{out}/{f}")).unwrap();
        }
        let mut board = read(&input).replace("../../switch-envelope.wrl", "../switch-envelope.wrl");
        let original = board.clone();
        let mut count = 0;
        for g in groups(&original) {
            if !g.starts_with("(footprint \"MountingHole:MountingHole_2.2mm_M2\"") {
                continue;
            }
            let h = prop(g, "Reference");
            let (_, _, a, b, x, y) = seats().into_iter().find(|v| v.0 == i && v.1 == h).unwrap();
            assert_eq!(loc(g), (a, b));
            let modified = g
                .replacen(sub(g, "at "), &format!("(at {x} {y})"), 1)
                .replace(
                    "MountingHole:MountingHole_2.2mm_M2",
                    &format!("RowMount:{FOOTPRINT}"),
                )
                .replace("2.2mm M2", &format!("{DRILL}mm {THREAD}"))
                .replace("(end 2.2 0)", &format!("(end {} 0)", RING / 2.))
                .replace("(size 2.2 2.2)", &format!("(size {DRILL} {DRILL})"))
                .replace("(drill 2.2)", &format!("(drill {DRILL})"));
            if i == 1 && count == 0 {
                let mut footprint = format!(
                    "(footprint \"{FOOTPRINT}\" (version 20241229) (generator \"pcbnew\")\n",
                );
                for part in groups(&modified) {
                    if !part.starts_with("(uuid ") && !part.starts_with("(at ") {
                        footprint +=
                            &part.replace("\"Reference\" \"H1\"", "\"Reference\" \"REF**\"");
                        footprint.push('\n');
                    }
                }
                footprint.push(')');
                fs::write(format!("{library}/{FOOTPRINT}.kicad_mod"), footprint).unwrap();
            }
            assert!(modified.contains(&format!("(drill {DRILL})")));
            board = board.replacen(g, &modified, 1);
            count += 1;
        }
        assert_eq!(count, 9);
        fs::write(format!("{out}/{input}"), clear(&board, i)).unwrap();
    }
}
