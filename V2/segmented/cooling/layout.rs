//! Nominal contact geometry in mm. Run inside V2/segmented.
use std::{fmt::Write, fs};
#[derive(Default)]
struct Layout {
    solids: Vec<(String, String, [f64; 3], [f64; 3])>,
    mesh: String,
    count: usize,
    dxf: String,
    cuts: Vec<Vec<(f64, f64)>>,
}
impl Layout {
    fn block(&mut self, name: &str, material: &str, [x, y, z]: [f64; 3], [w, d, h]: [f64; 3]) {
        assert!(w > 0. && d > 0. && h > 0.);
        for (label, _, lo, hi) in &self.solids {
            assert!(
                (0..3)
                    .any(|i| [x, y, z][i] >= hi[i] - 1e-6
                        || [x + w, y + d, z + h][i] <= lo[i] + 1e-6),
                "collision {name} with {label}"
            );
        }
        self.solids.push((
            name.into(),
            material.into(),
            [x, y, z],
            [x + w, y + d, z + h],
        ));
        writeln!(self.mesh, "o {name}\nusemtl {material}").unwrap();
        for height in [z, z + h] {
            for (a, b) in [(x, y), (x + w, y), (x + w, y + d), (x, y + d)] {
                writeln!(self.mesh, "v {a:.3} {b:.3} {height:.3}").unwrap();
            }
        }
        for f in [
            [1, 4, 3, 2],
            [5, 6, 7, 8],
            [1, 2, 6, 5],
            [2, 3, 7, 6],
            [3, 4, 8, 7],
            [4, 1, 5, 8],
        ] {
            let [a, b, c, d] = f.map(|v| v + self.count);
            writeln!(self.mesh, "f {a} {b} {c} {d}").unwrap();
        }
        self.count += 8;
    }
    fn profile(&mut self, layer: &str, x: f64, y: f64, points: Vec<(f64, f64)>) {
        assert!(points.len() >= 3);
        for (i, (a, b)) in points.iter().enumerate() {
            let (c, d) = points[(i + 1) % points.len()];
            writeln!(
                self.dxf,
                "0\nLINE\n8\n{layer}\n10\n{:.3}\n20\n{:.3}\n11\n{:.3}\n21\n{:.3}",
                a + x,
                b + y,
                c + x,
                d + y
            )
            .unwrap();
        }
        self.cuts.push(points);
    }
    fn rect(&mut self, layer: &str, x: f64, y: f64, w: f64, d: f64) {
        self.profile(layer, x, y, vec![(0., 0.), (w, 0.), (w, d), (0., d)]);
    }
}
fn main() {
    let mut m = Layout {
        mesh: "# Closed case thermal fit fixture, mm. +Y towards front.\nmtllib kit.mtl\n".into(),
        dxf: "0\nSECTION\n2\nHEADER\n9\n$INSUNITS\n70\n4\n0\nENDSEC\n0\nSECTION\n2\nENTITIES\n"
            .into(),
        ..Default::default()
    };
    // Rear bay pair on a flat section of the bottom. These are floating templates,
    // not mounting coordinates in a measured shell.
    for (k, x) in [0., 210.].into_iter().enumerate() {
        m.block(
            &format!("base_sample_{k}"),
            "abs",
            [x, 0., -2.5],
            [190., 95., 2.5],
        );
        m.block(
            &format!("spreader_{k}"),
            "silver",
            [x, 0., 0.],
            [190., 95., 1.],
        );
        m.block(&format!("sink_{k}"), "sink", [x, 0., -4.5], [190., 95., 2.]);
        let mut profile = vec![(0., 0.), (190., 0.), (190., 2.)];
        for i in 0..19 {
            let pos = 184.5 - 10. * f64::from(i);
            m.block(
                &format!("fin_{k}_{i}"),
                "sink",
                [x + pos, 0., -16.5],
                [1., 95., 12.],
            );
            profile.extend([(pos + 1., 2.), (pos + 1., 14.), (pos, 14.), (pos, 2.)]);
        }
        profile.push((0., 2.));
        m.profile("EXTRUDE_95", x, 105., profile);
        m.rect("AL_1MM", x, 0., 190., 95.);
    }
    m.block("pack_interface", "pad", [40., 10., 1.], [110., 75., 0.8]);
    m.block("V50_envelope", "dark", [36., 6.5, 1.8], [118., 82., 24.]);
    m.rect("DIELECTRIC", 0., 125., 110., 75.);
    // Carrier datum (component side) at (230,5). Leave header tails in free space.
    let x = 230.;
    let y = 5.;
    m.block("carrier_bounding_box", "pcb", [x, y, 4.], [150., 50., 1.2]);
    for (i, (a, b, w, d)) in [(20., 10., 8., 30.), (115.23, 2.01, 16., 14.)]
        .into_iter()
        .enumerate()
    {
        m.block(
            &format!("pedestal_{i}"),
            "silver",
            [x + a, y + b, 1.],
            [w, d, 2.2],
        );
        m.block(&format!("pad_{i}"), "pad", [x + a, y + b, 3.2], [w, d, 0.8]);
        for layer in ["DIELECTRIC", "AL_2p2MM"] {
            m.rect(
                layer,
                120. + 32. * i as f64,
                if layer == "DIELECTRIC" { 125. } else { 165. },
                w,
                d,
            );
        }
    }
    for col in [16.38, 31.62] {
        assert!(!(20. - 1.5..28. + 1.5).contains(&col));
        m.block(
            &format!("headers_{col}"),
            "dark",
            [x + col - 1.27, y + 0.508, 5.2],
            [2.54, 50.8, 10.5],
        );
        m.block(
            &format!("tails_{col}"),
            "dark",
            [x + col - 1.27, y + 0.508, 2.],
            [2.54, 50.8, 2.],
        );
    }
    m.block(
        "Seed_placeholder",
        "pcb",
        [x + 14.96, y, 15.7],
        [18.08, 51.82, 1.6],
    );
    m.block(
        "MCU_placeholder",
        "dark",
        [x + 19., y + 17.4, 17.3],
        [10., 10., 1.],
    );
    m.block("MCU_pad", "pad", [x + 20., y + 18.4, 18.3], [8., 8., 0.8]);
    // Saddle attaches to the inner spreader, with a positive stop independent of the CPU.
    m.block(
        "saddle_foot",
        "silver",
        [x - 18., y + 18.4, 1.],
        [12., 8., 1.5],
    );
    m.block(
        "saddle_web",
        "silver",
        [x - 7.5, y + 18.4, 2.5],
        [1.5, 8., 16.6],
    );
    m.block(
        "saddle_arm",
        "silver",
        [x - 7.5, y + 18.4, 19.1],
        [35.5, 8., 1.5],
    );
    m.profile(
        "SADDLE_SECTION_DEPTH_8",
        195.,
        125.,
        vec![
            (0., 0.),
            (12., 0.),
            (12., 18.1),
            (46., 18.1),
            (46., 19.6),
            (10.5, 19.6),
            (10.5, 1.5),
            (0., 1.5),
        ],
    );
    m.rect("DIELECTRIC", 180., 125., 8., 8.);
    m.rect("DIELECTRIC", 180., 145., 10., 6.);
    m.rect("LID_AL_0p5MM", 205., 160., 60., 14.);
    m.dxf.push_str("0\nENDSEC\n0\nEOF\n");
    assert_eq!(m.cuts.len(), 13);
    m.diagram();
    fs::write("cooling/kit.obj", m.mesh).unwrap();
    fs::write("cooling/sections.dxf", m.dxf).unwrap();
}

impl Layout {
    fn diagram(&mut self) {
        let mut s = String::from(
            r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1200 680" width="1200" height="680">
<title>Two separated cooling paths through an intact base, exploded view</title>
<rect width="1200" height="680" fill="#edf3f3" rx="14"/>
<g font-family="Helvetica,Arial,sans-serif" fill="#173840">
<text x="38" y="44" font-size="26" font-weight="bold">Keyboard Keyboard V2   /   Passive cooling</text>
<text x="38" y="72" font-size="16">Exploded fit fixture   ·   Two 190 × 95 mm bays   ·   The upper shell, deck and wiring are omitted</text>
<g font-size="17" font-weight="bold">
<text x="40" y="176">01</text><text x="40" y="202">Battery</text><text x="765" y="116">Seed3 carrier and saddle</text>
<text x="40" y="316">02</text><text x="40" y="342">Spreaders</text>
<text x="40" y="426">03</text><text x="40" y="452">Case floor</text>
<text x="40" y="536">04</text><text x="40" y="562">Fin blocks</text></g>
<text x="40" y="652" font-size="16">Keep 10 mm clear under the fins. Support the case on separate feet. The battery and board positions are provisional.</text>
<g stroke="#29404b" stroke-width="0.7" stroke-linejoin="round">"##,
        );
        self.solids
            .sort_by(|a, b| a.2[2].total_cmp(&b.2[2]).then(a.2[0].total_cmp(&b.2[0])));
        for (name, mat, [x, y, z], [u, v, w]) in &self.solids {
            let baseline = match mat.as_str() {
                "sink" => 508.,
                "abs" => 413.,
                _ if name.starts_with("spreader") || name.starts_with("pedestal") => 310.,
                "pad" if name != "MCU_pad" => 282.,
                _ => 212.,
            };
            let colors = match mat.as_str() {
                "sink" => ["#2d465b", "#486479", "#658398"],
                "silver" => ["#6a8390", "#93acb6", "#bed1d9"],
                "pcb" => ["#195348", "#217363", "#2b907a"],
                "abs" => ["#948b80", "#c9bcac", "#f3e2cd"],
                "pad" => ["#bd6115", "#f0a244", "#ffca62"],
                _ => ["#213244", "#304559", "#48627a"],
            };
            let at = |i: &f64, j: &f64, k: &f64| {
                format!(
                    "{:.1},{:.1}",
                    272. + 2.17 * i - 1.18 * j,
                    baseline + 0.71 * j - 2.35 * k
                )
            };
            for (c, p) in colors.into_iter().zip([
                [at(x, v, z), at(u, v, z), at(u, v, w), at(x, v, w)],
                [at(u, y, z), at(u, v, z), at(u, v, w), at(u, y, w)],
                [at(x, y, w), at(u, y, w), at(u, v, w), at(x, v, w)],
            ]) {
                writeln!(
                    s,
                    r#"<polygon fill="{c}" points="{}"><title>{name}</title></polygon>"#,
                    p.join(" ")
                )
                .unwrap();
            }
        }
        s.push_str("</g></g></svg>\n");
        fs::write("cooling/assembly.svg", s).unwrap();
    }
}
