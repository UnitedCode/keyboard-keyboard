//! Draw the comparisons from the generated TSV files.
use std::{fmt::Write, fs};
fn main() {
    let data = fs::read_to_string("cooling/sweep.tsv").unwrap();
    let soak = fs::read_to_string("cooling/soak.tsv").unwrap();
    let mut s = String::from(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="1060" height="560" viewBox="0 0 1060 560">
<title>V2 at full load in a closed case at 40 °C ambient, 4.75 V input</title>
<rect width="1060" height="560" rx="14" fill="#10202c"/>
<g font-family="Helvetica,Arial,sans-serif" fill="#e8f2f6" font-size="16">
<text x="38" y="45" font-size="25" font-weight="bold">Keyboard Keyboard V2   /   Closed case at full load</text>
<text x="38" y="75" fill="#b6c8d6">40 °C room   ·   4.75 V pack output   ·   6.68 W heat   ·   Steady temperatures and six-hour simulation</text>
<path d="M528 110V502" stroke="#415460"/>
<text x="38" y="132" font-size="18" font-weight="bold">Where the heat goes</text>
<text x="275" y="168" fill="#ffb37b">Original</text><text x="362" y="168" fill="#4fe3bf">Cooled</text><text x="449" y="168">Limit</text>
<text x="566" y="132" font-size="18" font-weight="bold">Battery core estimate</text>
<text x="565" y="168" fill="#4fe3bf">Clear feet</text>
<text x="691" y="168" fill="#c5b3ff">Weaker cooling</text>
<text x="858" y="168" fill="#ffb37b">Blocked base</text>"##,
    );
    let val = |kind: &str, index: usize| -> f64 {
        data.lines()
            .find(|l| l.starts_with(&format!("{kind}\tfloor\t40\t")))
            .unwrap()
            .split('\t')
            .nth(4 + index)
            .unwrap()
            .parse()
            .unwrap()
    };
    for (i, (name, index, limit)) in [
        ("Regulator  /  U32", 8, 85),
        ("Input diode  /  U31", 7, 85),
        ("Deck regulator  /  U4", 9, 85),
        ("Seed3 hot spot", 5, 85),
        ("Battery core", 10, 55),
        ("Internal air", 0, 50),
    ]
    .into_iter()
    .enumerate()
    {
        let y = 205 + 48 * i;
        writeln!(s,r##"<path d="M38 {}H491" stroke="#304451"/><text x="38" y="{y}">{name}</text><text x="280" y="{y}" fill="#ffb37b">{:.1}°</text><text x="365" y="{y}" fill="#4fe3bf" font-weight="bold">{:.1}°</text><text x="449" y="{y}">{limit}°</text>"##,y+17,val("Stock",index),val("Closed",index)).unwrap();
    }
    let y = |temp: f64| 454. - 10. * (temp - 40.);
    for temp in [40, 45, 50, 55, 60, 65] {
        let v = y(temp as f64);
        let stroke = if temp == 55 { "#ff7b7e" } else { "#344c5c" };
        writeln!(s,r#"<text x="566" y="{}">{temp}°</text><path d="M609 {v}h395" stroke="{stroke}" stroke-dasharray="4 3"/>"#,v+6.).unwrap();
    }
    for hour in 0..=6 {
        writeln!(
            s,
            r#"<text text-anchor="middle" x="{}" y="485">{hour}h</text>"#,
            609. + 395. * hour as f64 / 6.
        )
        .unwrap();
    }
    for (k, c) in [
        ("Closed", "#4fe3bf"),
        ("Weak", "#c5b3ff"),
        ("Blocked", "#ffb37b"),
    ] {
        write!(s, r#"<path stroke="{c}" fill="none" stroke-width="3" d="M"#).unwrap();
        let mut count = 0;
        for line in soak.lines().filter(|l| l.starts_with(k)).step_by(3) {
            let p: Vec<_> = line.split('\t').collect();
            let minute = p[1].parse::<f64>().unwrap();
            write!(
                s,
                "{:.2},{:.2} ",
                609. + 395. * minute / 360.,
                y(p[12].parse().unwrap())
            )
            .unwrap();
            count += 1;
        }
        assert_eq!(count, 121);
        s.push_str("\"/>\n");
    }
    s.push_str(r##"<text x="38" y="533" fill="#b6c8d6" font-size="15">All temperatures in °C. Limits are prototype targets. The red line marks the 55 °C pack target. No thermal shutdown assumed.</text></g></svg>
"##);
    fs::write("cooling/results.svg", s).unwrap();
}
