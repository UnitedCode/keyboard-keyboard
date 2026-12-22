//! Validate a reopened SolidCraft assembly and keep the actual contact pairs for review.
use std::{env, fmt::Write, fs, path::Path, process::Command};
fn query(dir: &Path, files: &[&str], expr: &str) -> String {
    let result = Command::new("jq")
        .current_dir(dir)
        .args(["-rs", expr])
        .args(files)
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    String::from_utf8(result.stdout).unwrap()
}
fn main() {
    let args: Vec<_> = env::args().collect();
    let tmp = Path::new(&args[1]);
    let dest = Path::new(&args[2]);
    let changes = query(
        tmp,
        &["index.json", "motion-results.json", "motion.json"],
        r#"
def coords: [.[-1].components[].occurrences[]|[.id, (.transform // [] | flatten[])]]|sort_by(.[0])|flatten;
(.[0]|coords) as $x | (.[1]|coords) as $y | .[1] as $res | .[2].commands as $cmd |
if ($x|length)!=($y|length) or ($res|length)!=($cmd|length) or ($res[-1].pending_moves|length)!=0 or
   any(range(0;($res|length)-1);. as $i|$res[$i].path!=$cmd[$i].params.path or $res[$i].translate!=$cmd[$i].params.point or $res[$i].moved!=[$res[$i].occurrence])
then error("drag mismatch") else
[(($res|length)-1)/2, ([$res[-1].components[].occurrences[]]|length), ([range(0;($x|length)) as $i|($x[$i]-$y[$i]|fabs)]|max)]|@tsv end"#,
    );
    let fields: Vec<_> = changes.trim().split('\t').collect();
    let moves = fields[0].parse::<usize>().unwrap();
    assert_eq!(
        moves + 2,
        fs::read_to_string(dest.join("Placement.tsv"))
            .unwrap()
            .lines()
            .count()
    );
    assert!(fields[2].parse::<f64>().unwrap() < 1e-6);
    let mut log = format!(
        "{moves} move/return trials, {} occurrences, max transform entry delta {}\n",
        fields[1], fields[2]
    );
    for file in ["final.json", "placement.json"] {
        let stats = query(
            tmp,
            &[file],
            r#".[0][0]|[.checked,.count,.pairs_not_checked,(.unchecked|length),.budget_exceeded,.truncated]|@tsv"#,
        );
        let s: Vec<_> = stats.trim().split('\t').collect();
        assert_eq!(&s[4..], ["false", "false"]);
        assert_eq!(s[2], "0");
        writeln!(
            log,
            "{file} · {} bodies, {} overlaps, {} unresolved, no timeouts",
            s[0], s[1], s[3]
        )
        .unwrap();
        let contacts = query(
            tmp,
            &[file],
            r#".[0][0]|(.interferences[],.unchecked[])|[.a_part.path[0:2],.b_part.path[0:2],.a,.b,(.volume_mm3 // ""),(.reason // "")]|[(.[0]|join("/")),(.[1]|join("/")),.[2],.[3],.[4],.[5]]|@tsv"#,
        );
        fs::write(
            dest.join(file.replace(".json", "-contacts.tsv")),
            format!("assembly_a\tassembly_b\tbody_a\tbody_b\tvolume_mm3\treason\n{contacts}"),
        )
        .unwrap();
        for row in contacts.lines() {
            let parts: Vec<_> = row.split('\t').collect();
            assert_eq!(parts[0], parts[1], "assembly crossing {row}");
        }
    }
    print!("{log}");
    fs::write(dest.join("Checks.txt"), log).unwrap();
}
