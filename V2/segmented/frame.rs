//! Mechanical screens for the six core PCBs. Coordinates in mm.
//! Work from installed footprints, independent of the order in each board file.
use super::{groups, loc, nums, prop, quoted, sub};
use std::{fmt::Write, fs};
#[path = "../analysis/stack.rs"]
mod stack;
use stack::{MID, RADIUS as R};
#[path = "map.rs"]
mod map;
type P = (f64, f64);
fn xy(g: &str, k: &str) -> P {
    let a = nums(sub(g, k));
    (a[0], a[1])
}
fn is_h(r: &str) -> bool {
    r.strip_prefix("H")
        .and_then(|a| a.parse::<usize>().ok())
        .is_some()
}
fn dist((x, y): P, (a, b): P, (c, d): P) -> f64 {
    let (u, v) = (c - a, d - b);
    let t = (((x - a) * u + (y - b) * v) / (u * u + v * v).max(1e-9)).clamp(0., 1.);
    (x - a - t * u).hypot(y - b - t * v)
}
#[derive(Default)]
struct Geo {
    // Developed coordinates, Y positive toward the player.
    rear: f64,
    front: f64,
    boxes: Vec<(P, P, String)>,
    lines: Vec<(P, P, f64)>,
    keys: Vec<P>,
    holes: Vec<P>,
    sockets: Vec<(String, P)>,
    mid: f64,
}
fn geo(b: &str) -> Geo {
    let mut z = Geo {
        rear: f64::MAX,
        front: f64::MIN,
        ..Geo::default()
    };
    for g in groups(b) {
        if g.starts_with("(footprint ") {
            let r = prop(g, "Reference");
            let (x, y) = loc(g);
            if is_h(r) {
                assert_eq!(quoted(g), "MountingHole:MountingHole_2.2mm_M2");
                let pad = sub(g, "pad ");
                assert!(pad.contains("np_thru_hole") && sub(pad, "net ").is_empty());
                assert_eq!(nums(sub(pad, "drill ")), [2.2]);
                z.holes.push((x, y));
                continue;
            }
            if quoted(g).contains("FH12-12S") {
                let a = nums(sub(g, "at "));
                assert_eq!(quoted(sub(g, "layer ")), "B.Cu");
                assert_eq!(
                    a.get(2).copied().unwrap_or(0.),
                    if r == "J1" { 0. } else { 180. }
                );
                z.sockets.push((r.to_string(), (x, y)));
            }
            if r.starts_with("MX") {
                z.keys.push((x, y));
                continue;
            }
            let ang = nums(sub(g, "at ")).get(2).copied().unwrap_or(0.);
            let (s, c) = ang.to_radians().sin_cos();
            let tr = |(a, b): P| (x + a * c + b * s, y + b * c - a * s);
            let mut add = |p: P, q: P| {
                z.boxes.push((
                    (p.0.min(q.0), p.1.min(q.1)),
                    (p.0.max(q.0), p.1.max(q.1)),
                    r.to_string(),
                ))
            };
            let mut bb = [1e6f64, 1e6, -1e6, -1e6];
            for f in groups(g) {
                if f.starts_with("(pad ") {
                    let (a, b) = tr(loc(f));
                    let (mut w, mut h) = xy(f, "size ");
                    if nums(sub(f, "at ")).get(2).copied().unwrap_or(0.) % 180. != 0. {
                        std::mem::swap(&mut w, &mut h)
                    }
                    add((a - w / 2., b - h / 2.), (a + w / 2., b + h / 2.));
                }
                if (f.starts_with("(fp_line") || f.starts_with("(fp_rect"))
                    && (sub(f, "layer ").contains("CrtYd") || sub(f, "layer ").contains(".Fab"))
                {
                    for k in ["start ", "end "] {
                        let (a, b) = tr(xy(f, k));
                        bb[0] = bb[0].min(a);
                        bb[1] = bb[1].min(b);
                        bb[2] = bb[2].max(a);
                        bb[3] = bb[3].max(b);
                    }
                }
            }
            if bb[0] < 1e5 {
                add((bb[0], bb[1]), (bb[2], bb[3]))
            }
        }
        if g.starts_with("(via") {
            z.lines
                .push((loc(g), loc(g), nums(sub(g, "size "))[0] / 2. + 2.25))
        }
        if g.starts_with("(segment") {
            z.lines.push((
                xy(g, "start "),
                xy(g, "end "),
                nums(sub(g, "width "))[0] / 2. + 1.48,
            ))
        }
        if g.starts_with("(gr_") && sub(g, "layer ").contains("Edge.Cuts") {
            let p = xy(g, "start ");
            let q = xy(g, "end ");
            z.rear = z.rear.min(p.1.min(q.1));
            z.front = z.front.max(p.1.max(q.1));
            if g.starts_with("(gr_rect") {
                for a in [p, q] {
                    for b in [(p.0, q.1), (q.0, p.1)] {
                        z.lines.push((a, b, 2.75));
                    }
                }
            } else {
                // The chord gives a conservative screen at rounded exterior corners.
                z.lines.push((p, q, 2.75));
            }
        }
    }
    z.holes.sort_by(|a, b| a.0.total_cmp(&b.0));
    z.mid = if z.keys.is_empty() {
        -(z.rear + z.front) / 2.
    } else {
        -z.keys.iter().map(|p| p.1).sum::<f64>() / z.keys.len() as f64
    };
    z
}

// The underside seat is 0.5 mm below the PCB neutral plane.
// The socket mouth and cable data are trial envelopes, not supplier tolerances.
fn point(mid: f64, y: f64, z: f64) -> P {
    let (s, c) = ((mid - MID) / R).sin_cos();
    (
        MID + (R - z) * s + (y - mid) * c,
        R - (R - z) * c + (y - mid) * s,
    )
}
fn local(mid: f64, (y, z): P) -> P {
    let (s, c) = ((mid - MID) / R).sin_cos();
    (
        -(mid + (y - MID) * c + (z - R) * s),
        -((z - R) * c - (y - MID) * s + R) - 0.5,
    )
}
fn gap((x, y): P, (a, b): P, (c, d): P) -> f64 {
    (x - x.clamp(a, c)).hypot(y - y.clamp(b, d))
}
fn seats(z: &Geo, deck: bool) -> (f64, f64) {
    assert_eq!(z.holes.len(), if deck { 17 } else { 9 });
    let mut margin = f64::MAX;
    for &(x, y) in &z.holes {
        for &(a, b) in &z.keys {
            let m = gap((x, y), (a - 7., b - 7.), (a + 7., b + 7.)) - 2.;
            assert!(m >= 0.2, "screw vs switch at {x},{y} = {m}");
            margin = margin.min(m)
        }
        for (a, b, name) in &z.boxes {
            let m = gap((x, y), *a, *b) - 2.;
            assert!(m >= 0.2, "head vs {name} at {x},{y} = {m}");
            margin = margin.min(m)
        }
        for &(a, b, t) in &z.lines {
            assert!(
                dist((x, y), a, b) + 1e-6 >= t,
                "edge, via or trace {x},{y} {a:?} {b:?}"
            );
        }
    }
    let max = z
        .holes
        .windows(2)
        .map(|p| p[1].0 - p[0].0)
        .fold(0., f64::max);
    assert!(
        max <= 68.0
            && z.holes[0].0 + 35.21573 < 5.
            && 411.82427 - z.holes.last().unwrap().0 < if deck { 20. } else { 5. }
    );
    (max, margin)
}
fn route(boards: &[Geo], i: usize, sheet: &mut String, side: &mut String) {
    let d = &boards[0];
    let strip = &boards[i];
    let (x, y) = strip.sockets[0].1;
    let j = format!("J{}", 20 + i);
    let (u, v) = d.sockets.iter().find(|(k, _)| *k == j).unwrap().1;
    assert_eq!(x, u);
    assert!(y - v >= 19.8, "short socket pitch");
    for (r, p) in &d.sockets {
        if *r != j {
            assert!((x - p.0).abs() >= 12.5);
        }
    }
    let mut edge = f64::MAX;
    for b in &boards[..=i] {
        for &p in &b.holes {
            edge = edge.min(gap(p, (x - 3.5, v), (x + 3.5, y)) - 2.);
        }
    }
    assert!(edge > 0.85, "R{i} screw edge clearance {edge}");
    // 4.4 mm to the face, 2 mm straight beyond the face, 1 mm below solder side.
    // Use a Hermite curve between the two straight tails, tangent at both ends.
    // Drop only the runs that cross components.
    let (a, za) = point(strip.mid, -y + 6.4, -1.5);
    let (b, zb) = point(d.mid, -v - 6.4, -1.5);
    let span = b - a;
    assert!(span > 6.);
    let smooth = |t: f64| {
        let t = t.clamp(0., 1.);
        t * t * (3. - 2. * t)
    };
    let path = |t: f64| {
        let fall = if i <= 3 {
            0.
        } else {
            1.2 * smooth(span * t / 10.) * smooth(span * (1. - t) / 10.)
        };
        (
            a + span * t,
            za + (zb - za) * smooth(t)
                + span
                    * t
                    * (1. - t)
                    * (((strip.mid - MID) / R).tan() * (1. - t) - ((d.mid - MID) / R).tan() * t)
                - fall,
        )
    };
    let mut length = 4.;
    let mut tunnel = 0_f64;
    let mut clearance = 100.;
    let mut limiting = String::new();
    let mut radius = f64::MAX;
    let mut prev = path(0.);
    let mut slope = ((strip.mid - MID) / R).tan();
    for k in -40..=2040 {
        let q = if k < 0 {
            point(strip.mid, -y + 6.4 + k as f64 / 20., -1.5)
        } else if k > 2000 {
            point(d.mid, -v - 6.4 + (k - 2000) as f64 / 20., -1.5)
        } else {
            path(k as f64 / 2000.)
        };
        if (1..=2000).contains(&k) {
            let delta = (q.0 - prev.0).hypot(q.1 - prev.1);
            let m = (q.1 - prev.1) / (q.0 - prev.0);
            radius = radius.min(delta / (slope.atan() - m.atan()).abs());
            length += delta;
            prev = q;
            slope = m;
        }
        if k % 10 == 0 {
            writeln!(side, "{i}\t{:.4}\t{:.4}\t{:.4}", x, q.0, q.1).unwrap();
        }
        for (n, row) in boards[..=i].iter().enumerate() {
            let (sy, depth) = local(row.mid, q);
            if sy >= row.rear && sy <= row.front {
                assert!(depth > 0.4, "R{i} cable hits board {n} at {sy}");
                tunnel = tunnel.max(depth + 0.15);
            }
            for (lo, hi, name) in &row.boxes {
                if name == &j && n == 0 || name == "J1" && n == i {
                    continue;
                }
                if lo.0 > x + 3.8 || hi.0 < x - 3.8 || sy < lo.1 - 0.3 || sy > hi.1 + 0.3 {
                    continue;
                }
                let h = if name.starts_with("HE") || name.starts_with("C") || name.starts_with("AM")
                {
                    1.65
                } else {
                    2.5
                };
                let free = depth - h - 0.15;
                if free < clearance {
                    clearance = free;
                    limiting = format!("R{n}/{name}");
                }
            }
        }
    }
    let cross = if limiting.is_empty() {
        "none".to_string()
    } else {
        format!("{limiting} {clearance:.3}")
    };
    println!("{j} gap {edge:.2}, between mouths {length:.3}, radius {radius:.2}, crossing {cross}");
    assert!(
        clearance > 0.25 && radius > 4. && tunnel < 5.0,
        "depth {tunnel}"
    );
    writeln!(
        sheet,
        "{i}\t{j}\t{x}\t{:.3}\t{edge:.3}\t{length:.3}\t{radius:.2}\t{tunnel:.3}\t{cross}",
        y - v
    )
    .unwrap();
}
fn load_boards() -> Vec<Geo> {
    let mut boards = vec![];
    for i in 0..=5 {
        let d = if i == 0 {
            "controller".to_string()
        } else {
            format!("row-{i}")
        };
        let pcb = fs::read_to_string(format!("segmented/{d}/{d}.kicad_pcb")).unwrap();
        let z = geo(&pcb);
        let (span, clear) = seats(&z, i == 0);
        println!("{d} max X pitch {span:.2}, tightest head margin {clear:.3}");
        assert_eq!(z.sockets.len(), if i == 0 { 5 } else { 1 });
        for (r, _) in &z.sockets {
            let label = if i == 0 {
                r[1..].parse::<usize>().unwrap() - 20
            } else {
                assert_eq!(r, "J1");
                i
            };
            assert!(groups(&pcb).iter().any(|g| g.starts_with("(gr_text ")
                && quoted(g) == format!("R{label}")
                && quoted(sub(g, "layer ")) == "B.SilkS"
                && g.contains("justify mirror")));
        }
        boards.push(z)
    }
    boards
}
pub fn verify() {
    let boards = load_boards();
    let mut sheet = String::from(
        "row\tcontroller_socket\tcad_x_mm\tflat_socket_pitch_mm\tpost_to_lane_gap_mm\tmouth_path_mm\tmin_radius_mm\tmax_depth_below_board_mm\tlimiting_crossing_and_gap_mm\n",
    );
    let mut side = String::from("row\tx_mm\ty_mm\tz_mm\n");
    for i in 1..=5 {
        route(&boards, i, &mut sheet, &mut side)
    }
    fs::write("segmented/ribbons.tsv", sheet).unwrap();
    fs::write("segmented/flex-paths.tsv", side).unwrap();
    map::diagram(&boards);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn seat_projection_round_trips() {
        for board in load_boards() {
            for &(_, y) in &board.holes {
                let (v, depth) = local(board.mid, point(board.mid, -y, -0.5));
                assert!((y - v).abs() < 1e-8 && depth.abs() < 1e-8);
            }
        }
    }
    #[test]
    #[should_panic(expected = "short socket pitch")]
    fn reject_old_row_one_socket() {
        let mut b = load_boards();
        b[1].sockets[0].1.1 = -146.017193;
        route(&b, 1, &mut String::new(), &mut String::new());
    }
    #[test]
    #[should_panic(expected = "R4 screw edge clearance")]
    fn reject_post_under_another_rows_ribbon() {
        let mut b = load_boards();
        let x = b[4].sockets[0].1.0;
        b[1].holes.push((x, -141.));
        route(&b, 4, &mut String::new(), &mut String::new());
    }
    #[test]
    #[should_panic(expected = "screw vs switch")]
    fn reject_switch_collision() {
        let mut b = load_boards();
        b[2].holes[1] = b[2].keys[1];
        seats(&b[2], false);
    }
}
