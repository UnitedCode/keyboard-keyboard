//! Only for these SolidCraft exports. Preserve assembly placements and product identities.
//! Copy topology reachable from each shell into separate ID ranges. Re-export to prune orphan records.
#[allow(dead_code)]
mod layout {
    include!("axes.rs");
}
use layout::seats;
#[allow(dead_code)]
mod hardware;
use hardware::{PART, TRAY};
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt::Write,
    fs,
};
fn ids(s: &str) -> impl Iterator<Item = usize> + '_ {
    s.split('#').skip(1).map(|s| {
        s.split(|c: char| !c.is_ascii_digit())
            .next()
            .unwrap()
            .parse()
            .unwrap()
    })
}
fn main() {
    let mut src = fs::read_to_string(std::env::args().nth(1).unwrap()).unwrap();
    assert!(src
        .lines()
        .filter(|s| s.starts_with("#"))
        .all(|s| ids(s).next().unwrap() < 2_000_000));
    let mut more = String::new();
    let mut kit = String::new();
    let mut tray = 0;
    for (j, f) in [
        "pcb1", "pcb2", "pcb3", "pcb4", "pcb5", TRAY, "bolts", "washers",
    ]
    .iter()
    .enumerate()
    {
        let data = fs::read_to_string(format!("{f}.step")).unwrap();
        let base = (j + 2) * 1_000_000;
        let table: BTreeMap<usize, _> = data
            .lines()
            .filter_map(|l| l.strip_prefix('#')?.split_once('='))
            .map(|(a, b)| (a.parse().unwrap(), b))
            .collect();
        assert!(table.keys().all(|&id| id < 1_000_000));
        let mut used = BTreeSet::new();
        let mut pending = vec![];
        let mut n = 0;
        for (&id, &l) in &table {
            if !l.starts_with("MANIFOLD_SOLID_BREP(") {
                continue;
            }
            let root = ids(l).next().unwrap();
            pending.push(root);
            if j <= 5 {
                let name = if j == 5 {
                    "Curved tray".to_owned()
                } else {
                    format!("row-{}_PCB", j + 1)
                };
                let old = src
                    .lines()
                    .find(|v| v.contains(&format!("=MANIFOLD_SOLID_BREP('{name}',")))
                    .unwrap()
                    .to_string();
                let idx = ids(&old).next().unwrap();
                if j == 5 {
                    tray = idx
                }
                src = src.replacen(
                    &old,
                    &format!("#{idx}=MANIFOLD_SOLID_BREP('{name}',#{});", root + base),
                    1,
                );
            } else {
                let (i, h, ..) = seats()[n].clone();
                let tag = if j == 6 { PART } else { hardware::NUT };
                write!(kit, ",#{}", base + id).unwrap();
                writeln!(
                    more,
                    "#{}=MANIFOLD_SOLID_BREP('R{i}-{h} {tag}',#{});",
                    base + id,
                    base + root
                )
                .unwrap();
            }
            n += 1;
        }
        assert_eq!(n, if j <= 5 { 1 } else { 45 });
        while let Some(id) = pending.pop() {
            if !used.insert(id) {
                continue;
            }
            let l = table[&id];
            pending.extend(ids(l));
            write!(more, "#{}=", base + id).unwrap();
            let mut chunks = l.split('#');
            more += chunks.next().unwrap();
            for c in chunks {
                let p = c.find(|a: char| !a.is_ascii_digit()).unwrap();
                write!(
                    more,
                    "#{}{}",
                    base + c[..p].parse::<usize>().unwrap(),
                    &c[p..]
                )
                .unwrap()
            }
            more.push('\n');
        }
    }
    let k = format!("(#{tray},#13)");
    assert_eq!(src.matches(&k).count(), 1);
    src = src.replace(&k, &format!("(#{tray}{kit},#13)"));
    let p = src.rfind("ENDSEC;").unwrap();
    src.insert_str(p, &more);
    fs::write("merged.step", src).unwrap();
}
