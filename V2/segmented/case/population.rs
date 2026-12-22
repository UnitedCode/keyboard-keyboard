//! Alternative hardware at the existing grille. The fan is a clearance gauge.
use super::solids::*;
use std::{collections::BTreeMap, env, fs, path::Path};
pub fn fan() -> bool {
    env::args().skip(4).any(|s| s == "--fan")
}

fn ring() -> Solid {
    let stl = fs::read("case/fan-ring.stl").unwrap();
    let mut points = vec![];
    let mut ids = BTreeMap::new();
    let mut faces = vec![];
    let count = u32::from_le_bytes(stl[80..84].try_into().unwrap()) as usize;
    assert_eq!(stl.len(), 84 + 50 * count);
    for tri in stl[84..].chunks_exact(50) {
        let mut face = vec![];
        for v in tri[12..48].chunks_exact(12) {
            let key: [u32; 3] = std::array::from_fn(|i| {
                u32::from_le_bytes(v[i * 4..i * 4 + 4].try_into().unwrap())
            });
            face.push(*ids.entry(key).or_insert_with(|| {
                points.push(key.map(|x| f32::from_bits(x) as f64));
                points.len() - 1
            }));
        }
        faces.push(face);
    }
    Solid {
        points,
        faces,
        tint: Some([0.27, 0.32, 0.36]),
    }
}
pub fn grille(parts: &Path, add: &mut impl FnMut(&str, &str, P, f64, bool)) {
    if fan() {
        save(parts, "Fan-ring", vec![ring()]);
        add("Fan-ring", "Grille adapter", [159., 60., 0.5], 0., false);
        save(parts, "Fan-25mm", vec![block([25., 25., 10.])]);
        add(
            "Fan-25mm",
            "Fan 25mm envelope",
            [146.5, 47.5, 2.1],
            0.,
            false,
        );
    } else {
        save(parts, "COM-09151", vec![speaker()]);
        add("COM-09151", "COM-09151 grille", [159., 60., 0.5], 0., false);
    }
}

// Pin and insulator envelopes, in the Seed footprint's unrotated local frame.
// Assemble the tails separately from the insulator to avoid solid overlaps.
pub fn pins() -> Vec<Solid> {
    let mut out = Vec::new();
    let mut piece = |x: f64, y: f64, z: f64, w: f64, d: f64, h: f64, plastic: bool| {
        let mut b = block([w, d, h]);
        for p in &mut b.points {
            p[0] += x - w / 2.;
            p[1] += y - d / 2.;
            p[2] += z;
        }
        b.tint = Some(if plastic {
            [0.13, 0.14, 0.16]
        } else {
            [0.84, 0.65, 0.22]
        });
        out.push(b);
    };
    // Center five of seven SWD pairs. Local +X is assembly +Y.
    piece(7.669, -7.571, 4.701, 6.35, 2.54, 1.27, true);
    for i in -2..=2 {
        for j in [-0.635, 0.635] {
            let (x, y) = (7.669 + i as f64 * 1.27, -7.571 + j);
            piece(x, y, 5.971, 0.41, 0.41, 3.05, false);
            piece(x, y, 2.701, 0.41, 0.41, 2., false);
        }
    }
    // The vendor model already contains both 1x20 headers with stock-length tails.
    out
}
pub fn shield() -> Solid {
    let mut b = loft(
        [-1.526, 1.526]
            .map(|z| {
                (0..48)
                    .map(|k| {
                        let (s, c) = (std::f64::consts::TAU * k as f64 / 48.).sin_cos();
                        [4.376 * c, 4.376 * s, z]
                    })
                    .collect()
            })
            .to_vec(),
    );
    b.tint = Some([0.36, 0.4, 0.44]);
    b
}
pub fn pad() -> Solid {
    // Compressed carrier contact pattern in case/recess/contact.tsv, nominal floor to board.
    let mut b = loft(
        [0., 5.666]
            .map(|z| {
                [
                    [44., 85.],
                    [156., 85.],
                    [156., 50.],
                    [131., 50.],
                    [131., 75.],
                    [114., 75.],
                    [114., 82.],
                    [104., 82.],
                    [104., 75.],
                    [44., 75.],
                ]
                .map(|[x, y]| [x - 44., 85. - y, z])
                .to_vec()
            })
            .to_vec(),
    );
    b.tint = Some([0.25, 0.5, 0.63]);
    b
}
