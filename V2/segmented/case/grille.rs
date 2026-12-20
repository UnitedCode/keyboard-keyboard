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

// Test the photo center and the corners of the rounded pick bounds.
// A negative horizontal gap means overlapping projections.
pub(super) fn verify(base: &super::Base, parts: &[super::Part]) {
    use super::{fs, inspect, Part, SPK};
    use std::fmt::Write;
    let speaker = parts.iter().find(|p| p.0 == "speaker").unwrap();
    assert_eq!(speaker.1, [SPK[0] - 25., SPK[1] - 25., 0.5]);
    assert_eq!(speaker.2, [50., 50., 16.]);
    let mut report=String::from("shape\tX\tY\told_pack_xy_mm\tpack_xy_mm\tboost_xy_mm\tnearest_other\tother_xy_mm\tfloor_mm\tupper_mm\n");
    for (kind, x, y) in [
        ("speaker", SPK[0], SPK[1]),
        ("cylinder", SPK[0], SPK[1]),
        ("speaker", 151., 55.),
        ("speaker", 151., 66.),
        ("speaker", 166., 55.),
        ("speaker", 166., 66.),
    ] {
        let gap = |Part(_, [a, b, _], [w, d, _]): Part| {
            (x - x.clamp(a, a + w)).hypot(y - y.clamp(b, b + d)) - 25.
        };
        let old = gap(Part("old", [79., 34., 1.], [63., 50.5, 8.]));
        let get = |name| gap(*parts.iter().find(|p| p.0 == name).unwrap());
        let pack = get("pack");
        let boost = get("boost");
        let (other, near) = parts
            .iter()
            .filter(|p| !matches!(p.0, "pack" | "boost" | "speaker"))
            .map(|&p| (p.0, gap(p)))
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .unwrap();
        let trial = Part(kind, [x - 25., y - 25., speaker.1[2]], speaker.2);
        let mut above = f64::INFINITY;
        let mut floor = f64::INFINITY;
        for (dy, dz) in [(0., 0.), (-0.5, -0.5), (0.5, -0.5)] {
            let g = inspect(base, &[trial], dy, dz);
            above = above.min(g.0[&format!("above/{kind}")].0);
            floor = floor.min(g.0[&format!("base/{kind}")].0);
        }
        assert!(pack > 0. && boost > 0.);
        if kind == "cylinder" {
            assert!(above < 0.);
        } else if [x, y] == [SPK[0], SPK[1]] {
            assert!(old < 0. && near > 0. && above > 0. && floor > 0.);
        }
        writeln!(report,"{kind}\t{x}\t{y}\t{old:.3}\t{pack:.3}\t{boost:.3}\t{other}\t{near:.3}\t{floor:.3}\t{above:.3}").unwrap();
    }
    fs::write("case/grille.tsv", report).unwrap();
    // A stepped gauge for checking the unknown basket profile and tabs.
    let mut band = [f64::INFINITY; 25];
    super::surfaces(|_, [x, y, z]| {
        for dy in [-0.5, 0., 0.5] {
            let r = (x - SPK[0]).hypot(y + dy - SPK[1]);
            if r <= 25. {
                let idx = (r.ceil() as usize).saturating_sub(1);
                band[idx] = band[idx].min(z - 0.5 - speaker.1[2]);
            }
        }
    });
    let mut profile = String::from("outer_radius_mm\tavailable_depth_from_rim_mm\n");
    for (i, h) in band.iter().enumerate() {
        assert!(h.is_finite());
        writeln!(profile, "{}\t{h:.3}", i + 1).unwrap();
    }
    fs::write("case/basket.tsv", profile).unwrap();
}
