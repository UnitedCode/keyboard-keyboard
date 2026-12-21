//! Check sampled return copper under USB on the saved two-layer prototype.
//! Run from segmented. No impedance, crosstalk or eye prediction.
use std::fs;
type Point = (f64, f64);
fn point(text: &str) -> Point {
    let mut it = text.split(')').next().unwrap().split_whitespace();
    (
        it.next().unwrap().parse().unwrap(),
        it.next().unwrap().parse().unwrap(),
    )
}
fn inside(poly: &[Point], (x, y): Point) -> bool {
    let mut last = *poly.last().unwrap();
    let mut hit = false;
    for &(u, v) in poly {
        if (v > y) != (last.1 > y) && x < u + (last.0 - u) * (y - v) / (last.1 - v) {
            hit = !hit;
        }
        last = (u, v);
    }
    hit
}
fn main() {
    let board = fs::read_to_string("sidecar/sidecar.kicad_pcb").unwrap();
    assert!(!board.contains(".Cu\" power") && !board.contains("In1.Cu"));
    let mut ground = false;
    let mut pours = vec![];
    for line in board.lines().map(str::trim) {
        if line.starts_with("(zone(") {
            ground = line.contains("(net_name \"GND\")");
        }
        if ground && line.starts_with("(filled_polygon(layer \"B.Cu\")") {
            pours.push(line.split("(xy ").skip(1).map(point).collect::<Vec<_>>());
        }
    }
    assert!(!pours.is_empty());
    println!("net\tlength_including_fanout_mm\tsamples\tmissing");
    for (id, net, end) in [
        (38, "USB_DM", (38.04, 72.66)),
        (39, "USB_DP", (35.50, 72.66)),
    ] {
        assert!(board.contains(&format!("(net {id} \"{net}\")")));
        let mut length = 0.;
        let mut total = 0;
        let mut missing = 0;
        for line in board
            .lines()
            .map(str::trim)
            .filter(|l| l.contains(&format!("(net {id})")))
        {
            assert!(!line.starts_with("(via"));
            if !line.starts_with("(segment") {
                continue;
            }
            assert!(line.contains("(layer \"F.Cu\")"));
            let start = point(line.split_once("(start ").unwrap().1);
            let stop = point(line.split_once("(end ").unwrap().1);
            let len = (stop.0 - start.0).hypot(stop.1 - start.1);
            length += len;
            let steps = (len / 0.05).ceil() as usize;
            for i in 0..steps {
                let t = (i as f64 + 0.5) / steps as f64;
                let x = start.0 + t * (stop.0 - start.0);
                let y = start.1 + t * (stop.1 - start.1);
                if (x - end.0).hypot(y - end.1) < 1.2 {
                    continue;
                } // A1 through-pad antipad
                total += 1;
                if !pours.iter().any(|p| inside(p, (x, y))) {
                    if missing == 0 {
                        eprintln!("{net} first missing {x:.3}, {y:.3}");
                    }
                    missing += 1;
                }
            }
        }
        println!("{net}\t{length:.3}\t{total}\t{missing}");
        assert!(total > 0 && length > 30. && length < 31. && missing == 0);
    }
}
