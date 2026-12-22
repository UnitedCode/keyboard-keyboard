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
    let mesh = fs::read_to_string(dest.join("Cover-mesh.tsv")).unwrap();
    let pairs = mesh.lines().count() - 1;
    let components = (pairs - 1) / 2;
    assert_eq!(components * 2 + 1, pairs);
    let views = query(
        tmp,
        &["Deck-results.json", "Interior-results.json"],
        r#"[.[][0]|.visibility.hidden_occurrences|length]|@tsv"#,
    );
    assert_eq!(views.trim(), "2\t13");
    let mut incomplete = false;
    writeln!(log,"{} bodies, {pairs} cover pairs screened by mesh. Mesh separation is not production clearance.",components+2).unwrap();
    // A CAD timeout is not a clearance result. Keep every such pair for review
    // and fail after writing the report, even if a separate mesh test was clear.
    let coverage = query(
        tmp,
        &["close-results.json", "close.json"],
        r#"
        .[0] as $checks | .[1].commands as $issued |
        if ($checks|length)!=2 then error("missing cover scan") else
        range(0;2) as $i | $checks[$i] |
          if .checked!=1 or .truncated or .count!=0 or
             .pairs_candidate!=($issued[$i].params.against|length)
          then error("review cover scan")
          else [$issued[$i].params.bodies[0],.pairs_candidate,.pairs_not_checked,(.unchecked|length),.budget_exceeded]|@tsv end end"#,
    );
    for row in coverage.lines() {
        let c: Vec<_> = row.split('\t').collect();
        incomplete |= c[2..] != ["0", "0", "false"];
        writeln!(
            log,
            "{} · {} native candidates, {} not checked, {} unresolved including timeouts",
            c[0], c[1], c[2], c[3]
        )
        .unwrap();
    }
    let focused = query(
        tmp,
        &["near.json"],
        r#".[0] | if length==2 and [.[].pairs_candidate]==[3,2] and all(.[]; .count==0 and .pairs_not_checked==0 and (.unchecked|length)==0 and .budget_exceeded==false and .truncated==false) then "pass" else "review" end"#,
    );
    assert_eq!(focused.trim(), "pass");
    writeln!(
        log,
        "Separate native LED ↔ tray and DIN ↔ frame checks · all five clear of overlap"
    )
    .unwrap();
    let stats = query(
        tmp,
        &["internal-results.json"],
        r#".[0][0]|[.checked,.count,.pairs_not_checked,(.unchecked|length),.budget_exceeded,.truncated]|@tsv"#,
    );
    let s: Vec<_> = stats.trim().split('\t').collect();
    assert_eq!(&s[4..], ["false", "false"]);
    assert_eq!(s[2], "0");
    assert_eq!(s[0].parse::<usize>().unwrap(), components);
    writeln!(
        log,
        "Internal scan · {} bodies, {} overlaps, {} unresolved, no timeouts",
        s[0], s[1], s[3]
    )
    .unwrap();
    let mut crossing = Vec::new();
    for file in ["internal-results.json", "close-results.json"] {
        let contacts = query(
            tmp,
            &[file],
            r#".[0][]|(.interferences[],.unchecked[])|[.a_part.path[0:2],.b_part.path[0:2],.a,.b,(.volume_mm3 // ""),(.reason // "")]|[(.[0]|join("/")),(.[1]|join("/")),.[2],.[3],.[4],.[5]]|@tsv"#,
        );
        fs::write(
            dest.join(file.replace(".json", "-contacts.tsv")),
            format!("assembly_a\tassembly_b\tbody_a\tbody_b\tvolume_mm3\treason\n{contacts}"),
        )
        .unwrap();
        for row in contacts.lines() {
            let parts: Vec<_> = row.split('\t').collect();
            if parts[0] != parts[1] && !parts[4].is_empty() {
                crossing.push(row.to_owned());
            }
        }
    }
    assert!(crossing.is_empty(), "assembly crossing {crossing:?}");
    print!("{log}");
    fs::write(dest.join("Checks.txt"), log).unwrap();
    if incomplete {
        eprintln!("Native cover check incomplete. Review close-results-contacts.tsv.");
        std::process::exit(2);
    }
}
