//! Compare installed pad geometry and collect a project-qualified assembly list.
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
    let mut cable = BTreeMap::new();
    let mut mounts = vec![];
    let mut sheet = String::from(
        "row\tcontroller_socket\tx_mm\tflat_socket_pitch_mm\tnearest_mount_lateral_mm\n",
    );
    for i in [6, 1, 2, 3, 4, 5, 7] {
        let root = if i == 2 || i == 3 {
            "two-row"
        } else {
            "segmented"
        };
        let d = if i == 7 {
            "seed".to_string()
        } else if i == 6 {
            "controller".to_string()
        } else {
            format!("row-{i}")
        };
        let pcb = read(&format!("{root}/{d}/{d}.kicad_pcb"));
        if i == 7 {
            template::seed(&pcb);
        }
        if i != 7 {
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
            let (x, y) = loc(f);
            if i != 7
                && r.strip_prefix('H')
                    .is_some_and(|s| s.parse::<usize>().is_ok())
            {
                mounts.push((x, y));
            }
            if name.contains("FH12-12S") {
                let a = nums(sub(f, "at "));
                let angle = a.get(2).copied().unwrap_or(0.);
                assert_eq!(quoted(sub(f, "layer ")), "B.Cu");
                assert_eq!(angle, if i == 6 { 180. } else { 0. });
                if i == 6 {
                    cable.insert(r.to_string(), (x, y));
                } else {
                    let j = format!("J{}", 20 + i);
                    let (a, b) = cable[&j];
                    assert_eq!(a, x);
                    let nearest = mounts
                        .iter()
                        .filter(|&&(_, v)| v > b && v < y)
                        .map(|&(u, _)| (u - x).abs())
                        .fold(f64::MAX, f64::min);
                    writeln!(
                        sheet,
                        "{i}\t{j}\t{x}\t{:.3}\t{}",
                        y - b,
                        if nearest == f64::MAX {
                            "—".to_string()
                        } else {
                            format!("{nearest:.2}")
                        }
                    )
                    .unwrap();
                }
            }
            let (l, n) = name.split_once(':').unwrap();
            let folder = match l {
                "KK2" => "KK2.pretty".to_string(),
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
            bom.entry((
                d.clone(),
                val.to_string(),
                name.to_string(),
                quoted(sub(f, "layer ")).to_string(),
            ))
            .or_default()
            .push(r.to_string());
        }
    }
    assert_eq!(misses, 0);
    assert_eq!(mounts.len(), 54);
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
    fs::write("segmented/ribbons.tsv", sheet).unwrap();
    let mut out = String::from("footprint\tinstances\tpads\n");
    for (n, (count, pads)) in audit {
        writeln!(out, "{n}\t{count}\t{pads}").unwrap();
    }
    fs::write("segmented/pads.tsv", out).unwrap();
}
