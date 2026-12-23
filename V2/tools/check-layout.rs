//! Run from V2. Validate local dependencies independently of any adjacent V1 checkout.
use std::{fs, path::Path};
fn audit(dir: &Path, root: &Path, counts: &mut [usize; 3]) {
    for e in fs::read_dir(dir).unwrap() {
        let path = e.unwrap().path();
        if path.is_dir() {
            if !path.ends_with("target") && !path.ends_with(".git") {
                audit(&path, root, counts);
            }
            continue;
        }
        let is_table = path.ends_with("fp-lib-table") || path.ends_with("sym-lib-table");
        if !is_table && !path.extension().is_some_and(|e| e == "rs") {
            continue;
        }
        let source = fs::read_to_string(&path).unwrap();
        let check = |relative: &str| {
            let dep = path.parent().unwrap().join(relative);
            let resolved = dep
                .canonicalize()
                .unwrap_or_else(|e| panic!("{} -> {} ({e})", path.display(), relative));
            assert!(
                resolved.starts_with(root),
                "{} links outside V2 to {}",
                path.display(),
                resolved.display()
            );
        };
        if is_table {
            counts[0] += 1;
            for item in source.split("(uri \"").skip(1) {
                let uri = item.split('"').next().unwrap();
                check(
                    uri.strip_prefix("${KIPRJMOD}/")
                        .expect("use a local KiCad library"),
                );
                counts[1] += 1;
            }
        } else {
            for line in source.lines().map(str::trim) {
                if line.starts_with("#[path = \"") || line.starts_with("#[path=\"") {
                    check(line.split('"').nth(1).unwrap());
                    counts[2] += 1;
                }
            }
        }
    }
}
fn main() {
    let root = Path::new(".").canonicalize().unwrap();
    assert!(root.join("segmented/release").is_dir(), "Run from V2");
    let mut n = [0; 3];
    audit(&root, &root, &mut n);
    assert!(n[0] >= 30 && n[1] >= 30 && n[2] >= 10, "missing V2 files");
    println!(
        "{} KiCad tables, {} local libraries and {} Rust module references resolve inside V2",
        n[0], n[1], n[2]
    );
}
