include!("axes.rs");
fn main() {
    let rows = rows();
    let mut faces = vec![];
    let mut bosses = vec![];
    let mut taps = vec![];
    let mut fast = vec![];
    let mut washers = vec![];
    for (i, h, a, b, x, y) in seats() {
        let r = rows[i - 1];
        faces.push(format!("{:?}", r.world(a + 1.1, b, 4.85)));
        let cyl = |part: &str, d: f64, z: f64, len: f64, op: &str| {
            format!(
                r#"{{"command":"solid.cylinder","params":{{"name":"R{i} {h} {part}","base":{:?},"axis":[0,{},{}],"diameter":{d},"height":{len},"operation":"{op}"}}}}"#,
                r.world(x, y, z),
                -r.s,
                r.c
            )
        };
        bosses.push(cyl("boss", 4.2, 0.955, 3.9, "join"));
        taps.push(cyl("M3 major", 3., 0.6, 6., "cut"));
        fast.push(cyl("SNS-M3-5-SD", 4.5, -3.245, 3., "new"));
        fast.push(cyl("M3", 3., -0.245, 5., "join"));
        washers.push(cyl("insulator", 4.5, -0.245, 0.2, "new"));
        washers.push(cyl("washer bore", 3.2, -0.36, 0.6, "cut"));
    }
    let cmd = |file: &str, v: Vec<String>| {
        std::fs::write(file, format!("{{\"commands\":[{}]}}", v.join(",\n"))).unwrap()
    };
    cmd(
        "heal.json",
        vec![format!(
            r#"{{"command":"face.delete","params":{{"faces":[{}],"heal":true}}}}"#,
            faces.join(",")
        )],
    );
    bosses.extend(taps);
    let ops: Vec<String> = bosses
        .iter()
        .map(|v| {
            v.replace(
                "\"operation\":",
                r#""targets":["Curved tray"],"operation":"#,
            )
        })
        .collect();
    cmd(
        "pilot.json",
        ops.iter()
            .map(|v| {
                v.replace("M3 major", "M3x0.5 pilot")
                    .replace("\"diameter\":3,", "\"diameter\":2.5,")
            })
            .collect(),
    );
    cmd("op.json", ops);
    cmd("washer.json", washers);
    cmd("bolt.json", fast);
}
