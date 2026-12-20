//! Alternate mechanical fit behind the original recessed wall, in mm.
use super::*;
use std::f64::consts::{FRAC_PI_2, TAU};

mod offsets;
#[cfg(test)]
use offsets::WALL;
use offsets::{INLET_Y, SHIFT};
const JACK_PITCH: f64 = 18.35;
const AUDIO_OD: f64 = 2.4;
const BEND: f64 = 7.;
fn sub(a: P, b: P) -> P {
    std::array::from_fn(|i| a[i] - b[i])
}
fn step(a: P, b: P, t: f64) -> P {
    std::array::from_fn(|i| a[i] + b[i] * t)
}
fn dot(a: P, b: P) -> f64 {
    (0..3).map(|i| a[i] * b[i]).sum()
}
fn len(a: P) -> f64 {
    dot(a, a).sqrt()
}
fn unit(a: P) -> P {
    step([0.; 3], a, 1. / len(a))
}
fn cross([a, b, c]: P, [x, y, z]: P) -> P {
    [b * z - c * y, c * x - a * z, a * y - b * x]
}

// Round the corners of an orthogonal wayline. Carry a transverse vector
// through each elbow so that the ruled facets stay planar. Circumscribe
// the cable and allow for the chord error of the faceted bends.
fn lead(path: &[P], od: f64, r: f64) -> (Solid, f64) {
    let mut rings = Vec::new();
    let mut put = |p: P, t: P, u: P| {
        let v = cross(t, u);
        let radius = (od * 0.5 + 0.06) / (TAU / 24.).cos();
        rings.push(
            (0..12)
                .map(|j| {
                    let (s, c) = (TAU * j as f64 / 12.).sin_cos();
                    sub(step(step(p, u, c * radius), v, s * radius), path[0])
                })
                .collect(),
        );
    };
    let mut t = unit(sub(path[1], path[0]));
    let mut u = unit(cross(t, [1., 0., 0.]));
    let mut previous = path[0];
    let mut length = 0.;
    put(previous, t, u);
    for w in path.windows(3) {
        let v = unit(sub(w[2], w[1]));
        assert!(dot(t, v).abs() < 1e-6);
        let start = step(w[1], t, -r);
        let straight = dot(sub(start, previous), t);
        assert!(straight >= -1e-6, "overlapping bends at {:?}", w[1]);
        if straight > 1e-5 {
            put(start, t, u);
        }
        let center = step(start, v, r);
        let axis = cross(t, v);
        for j in 1..=10 {
            let (s, c) = (FRAC_PI_2 * j as f64 / 10.).sin_cos();
            let rotate = |a| {
                step(
                    step(step([0.; 3], a, c), cross(axis, a), s),
                    axis,
                    dot(axis, a) * (1. - c),
                )
            };
            previous = step(center, rotate(v), -r);
            put(previous, rotate(t), rotate(u));
            if j == 10 {
                u = rotate(u);
            }
        }
        length += straight + r * FRAC_PI_2;
        t = v;
    }
    let end = *path.last().unwrap();
    assert!(dot(sub(end, previous), t) > 0.);
    put(end, t, u);
    (loft(rings), length + len(sub(end, previous)))
}

fn route(side: f64) -> Vec<P> {
    let start = -117. + side * JACK_PITCH;
    // Pass in front of the tall rib at X=76.5, Y=60.1.
    let y = if side < 0. { 53.5 } else { 57.5 };
    let z = 18.6;
    // Stop at the breakout near J1/J2. Individual stripped conductors
    // and solder joints are checked during the physical mock-up.
    let mut p = vec![[start, 70., 15.6], [start, y, z]];
    if side < 0. {
        p.extend([[202., y, z], [202., 45.5, z]]);
    } else {
        p.push([206., y, z]);
    }
    p
}

// J70 to J34. Leave the solder fan-outs out of the jacket.
fn usb_link() -> (Solid, P, f64, f64) {
    let start = [-117.6, 72.5, 10.2];
    let middle = [-104., 62., 10.6];
    let end = [-91.78, 61.17, 7.7];
    let mut rings = Vec::new();
    let mut length = 0.;
    let mut min_radius = f64::INFINITY;
    let mut last = start;
    for [a, b, c, d] in [
        [start, [-114., 67., 10.2], [-109., 63., 10.6], middle],
        [middle, [-99., 61., 10.6], [-95., 61., 10.4], end],
    ] {
        for i in 0..=36 {
            if i == 0 && !rings.is_empty() {
                continue;
            }
            let t = i as f64 / 36.;
            let lerp = |x, y| step(x, sub(y, x), t);
            let (ab, bc, cd) = (lerp(a, b), lerp(b, c), lerp(c, d));
            let (abc, bcd) = (lerp(ab, bc), lerp(bc, cd));
            let p = lerp(abc, bcd);
            let vel = step([0.; 3], sub(bcd, abc), 3.);
            let accel = step([0.; 3], sub(sub(cd, bc), sub(bc, ab)), 6.);
            min_radius = min_radius.min(len(vel).powi(3) / len(cross(vel, accel)));
            let u = unit(cross(vel, [0., 1., 0.]));
            let v = cross(unit(vel), u);
            rings.push(
                (0..12)
                    .map(|k| {
                        let (s, c) = (TAU * k as f64 / 12.).sin_cos();
                        sub(step(step(p, u, 1.11 * c), v, 1.11 * s), start)
                    })
                    .collect(),
            );
            length += len(sub(p, last));
            last = p;
        }
    }
    // Twisted side faces are generally nonplanar.
    let mut body = loft(rings);
    let faces = body.faces.split_off(2);
    for f in faces {
        body.faces.push(vec![f[0], f[1], f[2]]);
        body.faces.push(vec![f[0], f[2], f[3]]);
    }
    (body, start, length, min_radius)
}
pub fn layout(list: &mut Vec<Part>, parts: &Path) {
    for p in list.iter_mut() {
        match p.file.as_str() {
            "seed" => {
                p.file = "sidecar".into();
                p.at = step(p.at, SHIFT, 1.);
            }
            "J31-harness-space" => p.at = [-94., 67., 5.25],
            "J32-plug-space" | "J33-plug-space" => p.at = step(p.at, SHIFT, 1.),
            "inlet" => {
                p.file = "ports".into();
                p.label = "USB-C and stereo I/O".into();
                p.at = [-107.4, 106.2 + INLET_Y, 13.945];
            }
            "rear" => p.label = "Power board - omit J64 and J65".into(),
            _ => (),
        }
    }
    let (wire, at, l, r) = usb_link();
    println!("USB link jacket {l:.1} mm, minimum sampled bend {r:.1} mm");
    save(parts, "USB-data", vec![wire]);
    list.push(Part {
        file: "USB-data".into(),
        label: "USB-data".into(),
        at,
        tilt: 0.,
        upper: false,
    });
    for (side, id) in [(-1., "OUT"), (1., "IN")] {
        let path = route(side);
        let (cable, length) = lead(&path, AUDIO_OD, BEND);
        let name = format!("Audio-{id}");
        println!("{name} jacket centerline {length:.1} mm");
        save(parts, &name, vec![cable]);
        list.push(Part {
            file: name.clone(),
            label: name,
            at: path[0],
            tilt: 0.,
            upper: false,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn compact(s: &str) -> String {
        s.split_whitespace().collect()
    }

    #[test]
    fn supports_follow_carrier_and_clear_locator() {
        let fit = compact(include_str!("recess/fit.json"));
        let [x, y, z] = step([-141., 85.43, 1.5], SHIFT, 1.);
        assert!(x >= -102.5 && (z - 4.05).abs() < 1e-6);
        for (dx, dy) in [(12., 5.), (36., 5.), (145., 33.)] {
            let p = format!("[{:.1},{:.2},-1.42]", x + dx, y - dy);
            assert!(fit.contains(&p), "{p}");
        }
        assert!(fit.contains("[-98.17,68.72,-1.42]"));
        assert!(include_str!("../sidecar/sidecar.kicad_pcb").contains("(at 69.1 64.50)"));
        assert!(!fit.contains("targets\":[\"LinePanel\"]"));
    }

    #[test]
    fn ports_match_recess_and_clear_rib() {
        let fit = compact(include_str!("recess/fit.json"));
        let check = compact(include_str!("recess/check-fit.json"));
        assert!(!fit.contains("\"Face\"") && !fit.contains("\"Floor\""));
        assert!(fit.contains(&format!(
            "[-127.2,{:.4},1.98],\"length\":20.4,\"width\":0.4",
            WALL - 0.4
        )));
        assert!(check.contains(&format!("[-123,{:.4},7.52]", WALL + 0.05)));
        assert!(check.contains("[-145.43,42.49,8.526],\"length\":42,\"width\":12,\"height\":7"));
        for side in [-1., 1.] {
            let path = route(side);
            let x = path[0][0];
            assert!(fit.contains(&format!("[{x},87.2,9.85],\"axis\":\"Y\",\"diameter\":6.6,\"height\":2.9,\"operation\":\"cut\",\"targets\":[\"Base\"]")));
            assert!(check.contains(&format!("[{x},{:.4},9.85]", WALL + 0.05)));
            let (wire, l) = lead(&path, AUDIO_OD, BEND);
            assert!((310.0..360.0).contains(&l));
            assert!(wire
                .points
                .iter()
                .map(|&p| step(p, path[0], 1.))
                .all(|[x, y, _]| x < 0. || y < 59.1));
            assert!((x + 117.).abs() - 6. - 4.25 >= 8.);
        }
    }
    #[test]
    fn test_lead_clears_side_of_carrier() {
        let check = compact(include_str!("recess/check-fit.json"));
        assert!(
            check.contains("[-177.43,48.49,12.026],\"axis\":\"X\",\"diameter\":4,\"height\":32")
        );
        let board = include_str!("../sidecar/sidecar.kicad_pcb");
        for placement in [
            "(at 66.60 92.4 90)",
            "(at 79.30 61 90)",
            "(at 74.22 72.05 90)",
        ] {
            assert!(board.contains(placement), "{placement}");
        }
        let end = -145.43 + 32. + 10.;
        let face = -103.3788;
        assert!((0.04..0.06).contains(&(face - end)));
    }

    #[test]
    fn usb_jacket_ends_above_data_pads() {
        let (wire, start, length, r) = usb_link();
        let mut end = start;
        for &v in wire.points.iter().rev().take(12) {
            end = step(end, v, 1. / 12.);
        }
        let j34 = step(
            [74.22 + 1.27 - 205.77, 132.42 - 72.05, 1.50 + 1.2],
            SHIFT,
            1.,
        );
        assert!(len(sub(end, j34)) < 2.5);
        assert!(length < 60. && r >= 4.);
    }
}
