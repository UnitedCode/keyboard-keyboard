//! Vertical insertion envelope over the Seed3 PTH array. Run on native CAD mesh exports.
use std::{env, fmt::Write, fs};
#[path = "recess/contact.rs"]
mod contact;
type P = [f64; 3];
fn vertices(file: &str, offset: f64) -> Vec<P> {
    fs::read_to_string(file)
        .unwrap()
        .lines()
        .filter_map(|l| l.trim().strip_prefix("vertex "))
        .map(|l| {
            let mut f = l.split_whitespace().map(|n| n.parse::<f64>().unwrap());
            [
                f.next().unwrap(),
                f.next().unwrap(),
                f.next().unwrap() - offset,
            ]
        })
        .collect()
}
// Clip triangles at each gauge face. Include vertices generated on long board edges.
fn ceiling(pts: &[P], r: [f64; 4]) -> f64 {
    clip(pts, &r, 10.)
}
fn clip(pts: &[P], r: &[f64], min_z: f64) -> f64 {
    let mut z = f64::INFINITY;
    'tri: for t in pts.chunks_exact(3) {
        if t.iter().all(|p| p[2] < min_z) {
            continue;
        }
        let mut p = t.to_vec();
        for (k, d) in r.iter().copied().enumerate() {
            let i = k / 2;
            let mut next = vec![];
            for j in 0..p.len() {
                let a = p[j];
                let b = p[(j + 1) % p.len()];
                let inside = |v: P| if k % 2 == 0 { v[i] >= d } else { v[i] <= d };
                if inside(a) {
                    next.push(a)
                }
                if inside(a) != inside(b) {
                    next.push(std::array::from_fn(|l| {
                        a[l] + (b[l] - a[l]) * (d - a[i]) / (b[i] - a[i])
                    }))
                }
            }
            if next.is_empty() {
                continue 'tri;
            }
            p = next;
        }
        for a in p {
            z = z.min(a[2])
        }
    }
    z
}
fn main() {
    let dir = env::args().nth(1).unwrap();
    let mode = env::args().nth(2);
    let native = matches!(mode.as_deref(), Some("--kicad" | "--contact"));
    let offset = if native { 0. } else { 1001.615 };
    let (s, c) = 21.850889f64.to_radians().sin_cos();
    let deck: Vec<_> = vertices(&format!("{dir}/controller.stl"), offset)
        .into_iter()
        .map(|[x, y, z]| {
            [
                x - 188.30427,
                y * c - z * s - 111.36551,
                y * s + z * c - 42.226664,
            ]
        })
        .collect();
    if mode.as_deref() == Some("--contact") {
        return contact::check(&dir, &deck);
    }
    // The native two-layer carrier mesh exports a 1.04 mm core and
    // places A1 at z = 1.16 mm before its 3.10 mm standoff. Register
    // A1 to the installed top face as in the 1.20 mm physical stack.
    let raw = vertices(&format!("{dir}/sidecar.stl"), offset);
    let datum = if native { 5.245 - 1.16 } else { 4.05 };
    let card: Vec<_> = raw
        .into_iter()
        .map(|[x, y, z]| [x - 167.27, y + 133.22, z + datum])
        .collect();
    if native {
        let shell = vertices(&format!("{dir}/ref.stl"), 1001.615 + 1.62);
        let mouth = card
            .iter()
            .filter(|p| p[2] > 10. && (p[1] - 52.989).abs() < 6.)
            .map(|p| p[0])
            .reduce(f64::min)
            .unwrap();
        assert!((mouth + 142.099).abs() < 0.005);
        // A 22 x 12 x 7 mm USB overmold plus 10 mm straight withdrawal.
        // Grow by 0.5 mm on the four radial faces for the shell check.
        let gauge = [
            mouth - 32.,
            mouth,
            52.989 - 6.5,
            52.989 + 6.5,
            11.626 - 4.,
            11.626 + 4.,
        ];
        assert!(
            clip(&shell, &gauge, -100.).is_infinite(),
            "USB plug hits shell"
        );
        assert!(ceiling(&deck, gauge[..4].try_into().unwrap()) > gauge[5]);
        let mut old = gauge;
        old[2] += 7.5;
        old[3] += 7.5;
        assert!(
            clip(&shell, &old, -100.).is_finite(),
            "old position should hit rib"
        );
        println!(
            "USB X {mouth:.4}, installed and 10 mm withdrawal clear. Previous position hits rib."
        );
    }
    for i in 0..7 {
        for j in 0..2 {
            let x = -132.454 + 1.27 * j as f64;
            let y = 49.179 + 1.27 * i as f64;
            for z in [8.345, 9.946] {
                let n = card
                    .iter()
                    .filter(|p| {
                        (p[2] - z).abs() < 0.002
                            && ((p[0] - x).hypot(p[1] - y) - 0.3048).abs() < 0.002
                    })
                    .count();
                assert!(n >= 20, "missing bore {x} {y} {z}: {n}");
            }
        }
    }
    // Unshrouded FTS-105-01-L-D on the middle five pairs and FFSD-07 (no strain relief). Use the
    // catalog body, including end walls. Check both ribbon exits without reversing the plug.
    let seed = 9.946;
    let cx = -131.819;
    let cy = 52.989;
    let seat = seed + 1.27;
    let post = 3.05;
    let lift = 3.50;
    let h = 5.08;
    let width = 7. * 1.27 + 4.19;
    let body = [cx - 1.525, cx + 1.525, cy - width / 2., cy + width / 2.];
    let side = [body[0] - 24., body[1], body[2], body[3]];
    let ribbon = [side[0] - 18., body[0], cy - 4.55, cy + 4.55];
    let inverted: Vec<_> = card.iter().map(|&[x, y, z]| [x, y, -z]).collect();
    let highest = |r: [f64; 4]| -clip(&inverted, &r, -100.);
    let packages: Vec<_> = card
        .chunks_exact(3)
        .filter(|t| t.iter().all(|p| p[2] > 5.30))
        .flatten()
        .copied()
        .collect();
    let underside = clip(&packages, &[-141., -87., 43., 62.5], 5.30);
    assert!(underside.is_finite());
    // The carrier-only slab is under the Seed. Ignore header tails that
    // intentionally enter plated holes when checking bottom-side packages.
    let pcb_top = 5.246;
    let mut table =
        String::from("motion\tlower_obstacle_z\tbottom_z\ttop_z\tdeck_z\tbelow_mm\tabove_mm\n");
    let mut check = |name: &str, r: [f64; 4], floor: f64, bottom: f64, top: f64, min_gap: f64| {
        let z = ceiling(&deck, r);
        writeln!(
            table,
            "{name}\t{floor:.3}\t{bottom:.3}\t{top:.3}\t{z:.3}\t{:.3}\t{:.3}",
            bottom - floor,
            z - top
        )
        .unwrap();
        assert!(
            floor.is_finite() && z.is_finite() && bottom - floor >= min_gap && z - top >= 1.,
            "{name} floor {floor}, bottom {bottom}, top {top}, ceiling {z}"
        );
    };
    // Bounding unions cover every intermediate position in either direction.
    check("plug_seated", body, highest(body), seat, seat + h, 0.70);
    check(
        "axial_stroke",
        body,
        highest(body),
        seat,
        seat + h + lift,
        0.70,
    );
    check(
        "slide_24mm",
        side,
        highest(side).max(seat + post),
        seat + lift,
        seat + lift + h,
        0.40,
    );
    check(
        "ribbon_sweep",
        ribbon,
        highest(ribbon),
        seat + 3.3,
        seat + lift + h,
        0.60,
    );
    // Allow the cable to extend across the Seed in the other direction.
    let inward = [body[1] - 24., body[1] + 32., cy - 4.55, cy + 4.55];
    check(
        "ribbon_inward",
        inward,
        highest(inward),
        seat + 3.3,
        seat + lift + h,
        0.6,
    );
    // Nonconductive split tool grasps the end walls, above the Seed headers.
    // Tool shoulders sit 2.5 mm above the socket face, below cable height.
    let grip = [side[0] - 16., side[1] + 0.4, side[2] - 0.45, side[3] + 0.45];
    check(
        "tool_travel",
        grip,
        highest(grip),
        seat + 2.5,
        seat + lift + h,
        0.4,
    );
    // Keep the ends of the tool clear of the socket and ribbon.
    let entry = [body[0] - 0.4, body[1] + 0.4, body[2] - 0.1, body[3] + 0.1];
    check(
        "socket_tolerance",
        entry,
        highest(entry),
        seat - 0.10,
        seat + lift + h + 0.15,
        0.50,
    );
    assert!(lift - 0.15 - (post + 0.10) > 0.15);
    // With the lower shell removed, clear the Seed edge before dropping
    // the cable. Check the entire vertical release column against the card.
    let exit = [side[0], body[1] - 24., side[2], side[3]];
    assert!(highest(exit) == f64::NEG_INFINITY && ceiling(&deck, exit) > seat + lift + h + 1.);
    assert!(underside - pcb_top >= 1., "underside at {underside}");
    assert!(ceiling(&deck, body) < 23.36, "old plug should hit deck");
    println!(
        "Under module {:.3} mm. Old 5 mm pull obstructed.\n{table}",
        underside - pcb_top
    );
    fs::write("case/recess/programmer.tsv", table).unwrap();
}

#[test]
fn clip_sloping_ceiling_with_all_vertices_outside() {
    let mesh = [[0., 0., 15.], [10., 0., 15.], [0., 10., 25.]];
    assert_eq!(ceiling(&mesh, [1., 3., 1., 4.]), 16.);
    assert!(ceiling(&mesh, [11., 12., 3., 4.]).is_infinite());
}
#[test]
fn block_outside_vertical_span_is_ignored() {
    let mesh = [[0., 0., 15.], [10., 0., 15.], [0., 10., 25.]];
    assert!(clip(&mesh, &[1., 3., 1., 4., 5., 10.], -100.).is_infinite());
    assert!(clip(&mesh, &[1., 3., 1., 4., 12., 17.], -100.).is_finite());
}
