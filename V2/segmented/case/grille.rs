// Photo of underside, kickstands at rear. X is reversed relative to the player.
// Fit a planar homography to estimated shell corners. This is a placement
// proxy only: shell curvature, lens distortion and the clip geometry are unknown.
type Point = [f64; 2];
fn project(points: [Point; 4], [u, v]: Point) -> Point {
    let mut a = [[0.; 9]; 8];
    for (i, ([x, y], [h, k])) in points
        .into_iter()
        .zip([[241., 109.7], [-241., 109.7], [-241., -98.3], [241., -98.3]])
        .enumerate()
    {
        a[2 * i] = [x, y, 1., 0., 0., 0., -h * x, -h * y, h];
        a[2 * i + 1] = [0., 0., 0., x, y, 1., -k * x, -k * y, k];
    }
    for j in 0..8 {
        let best = (j..8)
            .max_by(|&m, &n| a[m][j].abs().total_cmp(&a[n][j].abs()))
            .unwrap();
        a.swap(j, best);
        let d = a[j][j];
        assert!(d.abs() > 1e-10);
        for v in &mut a[j] {
            *v /= d;
        }
        let row = a[j];
        for (i, r) in a.iter_mut().enumerate() {
            if i == j {
                continue;
            }
            let f = r[j];
            for (x, q) in r.iter_mut().zip(row) {
                *x -= f * q;
            }
        }
    }
    let s = 1. + a[6][8] * u + a[7][8] * v;
    [0, 3].map(|i| (a[i][8] * u + a[i + 1][8] * v + a[i + 2][8]) / s)
}
pub(super) fn center() -> Point {
    let corners = [[345., 526.], [2074., 499.], [2200., 1227.], [258., 1287.]];
    let grille = [638., 685.];
    let p = project(corners, grille);
    let mut range = [[f64::INFINITY, f64::NEG_INFINITY]; 2];
    // Vary all corner picks by ±10 px and grille center by ±4 px.
    for bits in 0..1024 {
        let mut perturbed = corners;
        let mut g = grille;
        for (i, x) in perturbed.iter_mut().flatten().chain(&mut g).enumerate() {
            *x += if bits & (1 << i) == 0 { -1. } else { 1. } * if i < 8 { 10. } else { 4. };
        }
        for (b, val) in range.iter_mut().zip(project(perturbed, g)) {
            b[0] = b[0].min(val);
            b[1] = b[1].max(val);
        }
    }
    println!("grille {p:?}, pick ranges {range:?}");
    p.map(f64::round)
}

// Bound the entire center sweep by a box. Verify that a smaller speaker can
// follow the physical grille datum even if our reading of the photo moves.
pub(super) fn verify(base: &super::Base, parts: &[super::Part]) {
    use super::{fs, inspect, Part, BAY};
    use std::fmt::Write;
    let mut report = String::from(
        "width_mm\tX_min\tX_max\tY_min\tY_max\tpack_X_gap_mm\tfloor_gap_mm\tupper_gap_mm\n",
    );
    let s = parts.iter().position(|p| p.0 == "speaker").unwrap();
    for span in [28., 16.] {
        let mut trial = parts.to_vec();
        let x = 151. - span / 2.;
        let y = 55. - span / 2.;
        let w = 15. + span;
        let d = 11. + span;
        let gap = x - BAY[0] - 63.;
        trial[s] = Part("speaker", [x, y, 1.], [w, d, 8.]);
        let mut above = f64::INFINITY;
        let mut floor = f64::INFINITY;
        for (dy, dz) in [(0., 0.), (-0.5, -0.5), (0.5, -0.5)] {
            let g = inspect(base, &trial, dy, dz);
            above = above.min(g.0["above/speaker"].0);
            floor = floor.min(g.0["base/speaker"].0);
        }
        if span == 16. {
            assert!(gap > 0. && above > 0. && floor > 0.);
            for (i, &Part(label, [a, b, _], [u, v, _])) in parts.iter().enumerate() {
                if s != i {
                    assert!(
                        x + w <= a || a + u <= x || y + d <= b || b + v <= y,
                        "speaker sweep overlaps {label}"
                    );
                }
            }
        } else {
            assert!(gap < 0.);
        }
        writeln!(
            report,
            "{span}\t{x}\t{}\t{y}\t{}\t{gap}\t{floor:.3}\t{above:.3}",
            x + w,
            y + d
        )
        .unwrap();
    }
    fs::write("case/grille.tsv", report).unwrap();
}
