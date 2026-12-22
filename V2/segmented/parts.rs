//! Compare installed pad geometry and collect a project-qualified assembly list.
#[path = "controller/copper.rs"]
mod copper;
mod distribution;
mod frame;
mod template;
use std::{collections::BTreeMap, env, fmt::Write, fs};

fn groups(s: &str) -> Vec<&str> {
    let mut v = vec![];
    let (mut start, mut lev, mut quote, mut esc) = (0, 0, false, false);
    for (i, b) in s.bytes().enumerate() {
        if esc {
            esc = false;
            continue;
        }
        if quote && b == 92 {
            esc = true;
            continue;
        }
        if b == 34 {
            quote = !quote
        }
        if quote {
            continue;
        }
        match b {
            40 => {
                if lev == 1 {
                    start = i
                }
                lev += 1
            }
            41 => {
                lev -= 1;
                if lev == 1 {
                    v.push(&s[start..=i])
                }
            }
            _ => {}
        }
    }
    assert_eq!(lev, 0);
    v
}
fn sub<'a>(s: &'a str, k: &str) -> &'a str {
    let pref = format!("({k}");
    groups(s)
        .into_iter()
        .find(|x| x.starts_with(&pref))
        .unwrap_or("")
}
fn prop<'a>(s: &'a str, k: &str) -> &'a str {
    sub(s, &format!("property \"{k}\" "))
        .split('"')
        .nth(3)
        .unwrap_or("")
}
fn nums(s: &str) -> Vec<f64> {
    s.split(|c: char| c.is_whitespace() || c == ')' || c == '(')
        .filter_map(|x| x.parse().ok())
        .collect()
}
fn loc(s: &str) -> (f64, f64) {
    let a = nums(sub(s, "at "));
    (a[0], a[1])
}
fn read(s: &str) -> String {
    fs::read_to_string(s).unwrap()
}
fn quoted(s: &str) -> &str {
    s.split('"').nth(1).unwrap()
}
// KiCad stores local XY mirrored on the back. Pad angles are absolute.
fn pads(fp: &str) -> Vec<String> {
    let back = sub(fp, "layer ").contains("B.Cu");
    let angle = nums(sub(fp, "at ")).get(2).copied().unwrap_or(0.);
    let mut result = vec![];
    for p in groups(fp).into_iter().filter(|s| s.starts_with("(pad ")) {
        let (x, y) = loc(p);
        let y = if back { -y } else { y };
        let a = nums(sub(p, "at ")).get(2).copied().unwrap_or(0.) - angle;
        let a = if back { -a } else { a };
        let a = if p.starts_with("(pad \"\" np_thru_hole circle") || p.contains("thru_hole circle")
        {
            0.
        } else {
            a.rem_euclid(180.) + 0.
        };
        let header = p.split('(').nth(1).unwrap().trim();
        result.push(format!(
            "{header} {:.6} {:.6} {a:.2} {} {}",
            x + 0.,
            y + 0.,
            sub(p, "size "),
            sub(p, "drill ")
        ));
    }
    result.sort();
    result
}
fn main() {
    let lib = env::args().nth(1).expect("KiCad 9 footprints directory");
    let mut bom = BTreeMap::<_, Vec<String>>::new();
    let mut audit = BTreeMap::<_, (usize, usize)>::new();
    let mut misses = 0;
    let mut drawing = template::start();
    let mut drops =
        String::from("row\tdeck_supply_mV\tdeck_ground_mV\tstrip_supply_mV\tstrip_ground_mV\n");
    let mut deck = [[0.; 5]; 2];
    frame::verify();
    for i in [6, 1, 2, 3, 4, 5, 7] {
        let root = "segmented";
        let d = if i == 7 {
            "sidecar".to_string()
        } else if i == 6 {
            "controller".to_string()
        } else {
            format!("row-{i}")
        };
        let pcb = read(&format!("{root}/{d}/{d}.kicad_pcb"));
        if i == 7 {
            template::seed(&pcb);
            // Retain the checked electrical pin schedule and refresh only the
            // measured positions of its components on the unified carrier.
            let path = "segmented/sidecar/ports.tsv";
            let old = read(path);
            let mut schedule = String::from(old.lines().next().unwrap());
            schedule.push('\n');
            let footprints = groups(&pcb)
                .into_iter()
                .filter(|g| g.starts_with("(footprint "))
                .collect::<Vec<_>>();
            for entry in old.lines().skip(1) {
                let f: Vec<_> = entry.split('\t').collect();
                let g = *footprints
                    .iter()
                    .find(|g| prop(g, "Reference") == f[0])
                    .unwrap();
                assert_eq!(quoted(g), f[2]);
                let at = nums(sub(g, "at "));
                writeln!(
                    schedule,
                    "{}\t{}\t{}\t{}{}",
                    f[..3].join("\t"),
                    at[0],
                    at[1],
                    at.get(2).unwrap_or(&0.),
                    if f.len() > 6 && !f[6].is_empty() {
                        format!("\t{}", f[6..].join("\t"))
                    } else {
                        String::new()
                    }
                )
                .unwrap();
            }
            fs::write(path, schedule).unwrap();
        } else if i == 6 {
            copper::audit(&pcb);
            deck = [2, 1].map(|n| distribution::estimate(&pcb, n, true));
        } else {
            let [v, g] = [2, 1].map(|n| distribution::estimate(&pcb, n, false)[0]);
            writeln!(
                drops,
                "{i}\t{:.5}\t{:.5}\t{v:.5}\t{g:.5}",
                deck[0][i - 1],
                deck[1][i - 1]
            )
            .unwrap();
            if i == 5 {
                fs::write("segmented/distribution.tsv", &drops).unwrap()
            }
        }
        if i <= 6 {
            let start = drawing.len();
            template::add(&mut drawing, &pcb, i);
            if i == 6 {
                template::corner(&drawing[start..]);
            }
        }
        for f in groups(&pcb)
            .into_iter()
            .filter(|s| s.starts_with("(footprint "))
        {
            let r = prop(f, "Reference");
            let val = prop(f, "Value");
            let name = quoted(f);
            let (l, n) = name.split_once(':').unwrap();
            let folder = match l {
                "KK2" => "KK2.pretty".to_string(),
                "KK3" => "segmented/seed/KK3.pretty".to_string(),
                "Panel" => "segmented/rear/Panel.pretty".to_string(),
                "HE60" => "../keyboard_keyboard/kicad/lib/HE60.pretty".to_string(),
                _ => format!("{lib}/{l}.pretty"),
            };
            let part = fs::read_to_string(format!("{folder}/{n}.kicad_mod"))
                .unwrap_or_else(|_| panic!("{folder}/{n}"));
            let got = pads(f);
            let expect = pads(&part);
            let item = audit.entry(name.to_string()).or_default();
            item.0 += 1;
            item.1 += got.len();
            if got != expect {
                if item.0 == 1 {
                    eprintln!("{d} {r} {name}\n{got:?}\n{expect:?}");
                }
                misses += 1;
            }
            let tail = i == 6 && matches!(r, "A1" | "J4" | "J5");
            if tail {
                assert!(sub(f, "attr ").contains(" dnp"), "deck {r}");
            }
            bom.entry((
                d.clone(),
                if i == 6 && sub(f, "attr ").contains(" dnp") && !tail {
                    assert!(
                        matches!(
                            r,
                            "U90"
                                | "U91"
                                | "U92"
                                | "R490"
                                | "R491"
                                | "C490"
                                | "C491"
                                | "C492"
                                | "J90"
                        ),
                        "unexpected optional fit {r}"
                    );
                    format!("DNP - fan only ({val})")
                } else if tail {
                    format!("DNP - wire pads ({val})")
                } else {
                    val.to_string()
                },
                name.to_string(),
                quoted(sub(f, "layer ")).to_string(),
            ))
            .or_default()
            .push(r.to_string());
        }
    }
    assert_eq!(misses, 0);
    fs::write("segmented/fit.svg", drawing + "</g></svg>\n").unwrap();
    let mut table = String::from("board\tvalue\tfootprint\tside\tqty\treferences\n");
    for ((d, v, n, l), refs) in bom {
        writeln!(
            table,
            "{d}\t{v}\t{n}\t{l}\t{}\t{}",
            refs.len(),
            refs.join(", ")
        )
        .unwrap();
    }
    fs::write("segmented/parts.tsv", table).unwrap();
    let mut out = String::from("footprint\tinstances\tpads\n");
    for (n, (count, pads)) in audit {
        writeln!(out, "{n}\t{count}\t{pads}").unwrap();
    }
    fs::write("segmented/pads.tsv", out).unwrap();
}
