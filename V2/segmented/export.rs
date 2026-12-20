//! Run KiCad 9 from V2. Keep project-local references separate across the six core netlists, carrier and rear board.
use std::{env, fmt::Write, fs, path::Path, process::Command};
fn cli(args: &[&str]) {
    let result = Command::new(env::var_os("KICAD_CLI").unwrap_or_else(|| "kicad-cli".into()))
        .args(args)
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{args:?}: {} {}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
}
fn main() {
    let tmp = env::args().nth(1).expect("fresh KiCad output directory");
    let recessed = env::args().any(|a| a == "--recess");
    let mut report = String::from(
        "board\terc_errors\tdrc_errors\topen\tparity\tsymbol_warnings\tfootprint_warnings\n",
    );
    for i in 1..=9 {
        let root = "segmented";
        let d = if i == 9 {
            (if recessed { "ports" } else { "inlet" }).to_string()
        } else if i == 8 {
            "rear".to_string()
        } else if i == 7 {
            (if recessed { "sidecar" } else { "seed" }).to_string()
        } else if i == 6 {
            "controller".to_string()
        } else {
            format!("row-{i}")
        };
        let schematic = format!("{root}/{d}/{d}.kicad_sch");
        let pcb = format!("{root}/{d}/{d}.kicad_pcb");
        let erc = format!("{tmp}/e{i}.json");
        let drc = format!("{tmp}/d{i}.json");
        let net = format!("{tmp}/n{i}.xml");
        let mesh = format!("{tmp}/{i}.stl");
        for path in [&erc, &drc, &net, &mesh] {
            assert!(!Path::new(path).exists(), "use an empty scratch directory");
        }
        cli(&["sch", "erc", "--format", "json", "-o", &erc, &schematic]);
        cli(&[
            "pcb",
            "drc",
            "--all-track-errors",
            "--schematic-parity",
            "--format",
            "json",
            "-o",
            &drc,
            &pcb,
        ]);
        let e = fs::read_to_string(erc).unwrap();
        let dcheck = fs::read_to_string(drc).unwrap();
        // Fail closed on changes to KiCad's JSON spelling or unreviewed warning types.
        assert!(
            dcheck.contains("\"schematic_parity\": []")
                && dcheck.contains("\"unconnected_items\": []")
        );
        for data in [&dcheck, &e] {
            assert!(
                data.contains("\"violations\": [") && !data.contains("\"severity\": \"error\""),
                "{d} has errors"
            );
        }
        let warnings = |s: &str| s.matches("\"severity\": \"warning\"").count();
        assert_eq!(
            warnings(&dcheck),
            dcheck
                .matches("\"type\": \"lib_footprint_mismatch\"")
                .count()
        );
        assert_eq!(
            warnings(&e),
            e.matches("\"type\": \"lib_symbol_mismatch\"").count()
        );
        writeln!(
            report,
            "{d}\t0\t0\t0\t0\t{}\t{}",
            warnings(&e),
            warnings(&dcheck)
        )
        .unwrap();
        cli(&[
            "sch", "export", "netlist", "--format", "kicadxml", "-o", &net, &schematic,
        ]);
        cli(&["pcb", "export", "stl", "--board-only", "-o", &mesh, &pcb]);
        assert!(fs::metadata(mesh).unwrap().len() > 1000);
    }
    println!("{report}");
    fs::write(
        if recessed {
            "segmented/case/recess/kicad.tsv"
        } else {
            "segmented/kicad.tsv"
        },
        report,
    )
    .unwrap();
}
