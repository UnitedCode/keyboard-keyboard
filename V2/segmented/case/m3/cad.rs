#[allow(dead_code)]
mod hardware;
use hardware::*;
include!("axes.rs");
fn main() {
    let rows = rows();
    let mut faces = vec![];
    let mut bosses = vec![];
    let mut taps = vec![];
    let mut pockets = vec![];
    let mut fast = vec![];
    let mut washers = vec![];
    let mut screw_names = vec![];
    let mut ring_names = vec![];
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
        if TOP {
            taps.push(cyl("Through", DRILL, 0.6, 6., "cut"));
            pockets.push(cyl("Counterbore", 3.4, BASE, 2., "cut"));
            fast.push(cyl(PART, HEAD, BASE, HEIGHT, "new"));
            fast.push(cyl(THREAD, MAJOR, BASE - 8., 8., "join"));
            // Slotted drive for visual identification. The
            // external head and threaded length govern the fit check.
            {
                let corner = [1.65, 0.25];
                let socket = format!("Slot R{i} {h}");
                fast.push(format!(r#"{{"command":"sketch.create","params":{{"name":"{socket}","plane":{{"origin":{:?},"x_dir":[1,0,0],"y_dir":[0,{},{}]}}}}}}"#,r.world(x,y,BASE+HEIGHT),-r.c,-r.s));
                fast.push(format!(r#"{{"command":"sketch.rectangle.center","params":{{"center":[0,0],"corner":{corner:?},"sketch":"{socket}"}}}}"#));
                fast.push(format!(r#"{{"command":"solid.extrude","params":{{"sketch":"{socket}","distance":0.45,"operation":"cut"}}}}"#));
            }
            screw_names.push(format!("R{i}-{h} {PART}"));
            ring_names.push(format!("R{i}-{h} {NUT}"));
            washers.push(cyl(NUT, RING, -4.045, 4.0, "new"));
            washers.push(cyl("Sleeve thread major", BORE, -4.25, 4.5, "cut"));
            continue;
        }
        taps.push(cyl("Thread major", MAJOR, 0.6, 6., "cut"));
        fast.push(cyl(PART, HEAD, BASE, HEIGHT, "new"));
        fast.push(cyl(THREAD, MAJOR, -0.245, 5., "join"));
        // Recess faces the driver under the board. Its depth is cosmetic.
        let socket = format!("Hex R{i} {h}");
        fast.push(format!(
            r#"{{"command":"sketch.create","params":{{"name":"{socket}","plane":{{"origin":{:?},"x_dir":[1,0,0],"y_dir":[0,{},{}]}}}}}}"#,
            r.world(x,y,BASE),r.c,r.s
        ));
        fast.push(format!(r#"{{"command":"sketch.polygon.circumscribed","params":{{"center":[0,0],"sides":6,"radius":{HEX_RADIUS},"sketch":"{socket}"}}}}"#));
        fast.push(format!(r#"{{"command":"solid.extrude","params":{{"sketch":"{socket}","distance":{SOCKET_DEPTH},"operation":"cut"}}}}"#));
        screw_names.push(format!("R{i}-{h} {PART}"));
        ring_names.push(format!("R{i}-{h} insulator"));
        washers.push(cyl("insulator", RING, -0.245, 0.2, "new"));
        washers.push(cyl("washer bore", BORE, -0.36, 0.6, "cut"));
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
    bosses.extend(pockets);
    let ops: Vec<String> = bosses
        .iter()
        .map(|v| {
            v.replace(
                "\"operation\":",
                r#""targets":["Curved tray"],"operation":"#,
            )
        })
        .collect();
    if !TOP {
        cmd(
            "pilot.json",
            ops.iter()
                .map(|v| {
                    v.replace("Thread major", "Tap pilot").replace(
                        &format!("\"diameter\":{MAJOR},"),
                        &format!("\"diameter\":{PILOT},"),
                    )
                })
                .collect(),
        );
    }
    cmd("op.json", ops);
    cmd("washer.json", washers);
    cmd("bolt.json", fast);
    cmd(
        "colors.json",
        vec![
            format!(
                r##"{{"command":"appearance.assign","params":{{"bodies":{screw_names:?},"color":"#ffab32"}}}}"##
            ),
            format!(
                r##"{{"command":"appearance.assign","params":{{"bodies":{ring_names:?},"color":"#f5f3dd"}}}}"##
            ),
        ],
    );
    let mut visible = screw_names;
    let (view, label) = if TOP {
        ("top", "Switch-side")
    } else {
        ("bottom", "Underside")
    };
    visible.extend(ring_names);
    cmd(
        "hardware-check.json",
        vec![format!(
            r#"{{"command":"inspect.interference","params":{{"bodies":{visible:?},"against":"*","budget_s":480}}}}"#
        )],
    );
    visible.push("Curved tray".into());
    for i in 1..=5 {
        visible.push(format!("row-{i}_PCB"));
    }
    cmd(
        "inspect.json",
        vec![
            format!(
                r#"{{"command":"browser.visibility","params":{{"items":{visible:?},"visible":true,"isolate":true}}}}"#
            ),
            format!(r#"{{"command":"view.apply","params":{{"view":"{view}"}}}}"#),
            format!(
                r#"{{"command":"file.export_step","params":{{"path":"{THREAD}-{label}.step","bodies":{visible:?},"structure":"products"}}}}"#
            ),
        ],
    );
}
