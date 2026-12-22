//! Convert the project's simple VRML fit solids and cable paths into portable STEP parts.
//! The KiCad boards and the supplied case retain their original B-reps.
use std::{fmt::Write, fs, path::Path};
pub type P = [f64; 3];
pub const HEAD:&str="ISO-10303-21;
HEADER;
FILE_DESCRIPTION(('Keyboard Keyboard V2 placement study'),'2;1');
FILE_NAME('K2.step','',(''),(''),'','K2','');
FILE_SCHEMA(('AP242_MANAGED_MODEL_BASED_3D_ENGINEERING_MIM_LF { 1 0 10303 442 3 1 4 }'));
ENDSEC;
DATA;
#1=APPLICATION_CONTEXT('managed model based 3d engineering');
#2=PRODUCT_CONTEXT('',#1,'mechanical');
#3=PRODUCT_DEFINITION_CONTEXT('part definition',#1,'design');
#4=PRODUCT_DEFINITION_FORMATION('','',#7);
#5=PRODUCT_DEFINITION('design','',#4,#3);
#6=PRODUCT_DEFINITION_SHAPE('','',#5);
#8=SHAPE_DEFINITION_REPRESENTATION(#6,#10);
#11=AXIS2_PLACEMENT_3D('',#12,#13,#14);
#12=CARTESIAN_POINT('',(0.,0.,0.));
#13=DIRECTION('',(0.,0.,1.));
#14=DIRECTION('',(1.,0.,0.));
#15=(LENGTH_UNIT() NAMED_UNIT(*) SI_UNIT(.MILLI.,.METRE.));
#16=(NAMED_UNIT(*) PLANE_ANGLE_UNIT() SI_UNIT($,.RADIAN.));
#17=(NAMED_UNIT(*) SI_UNIT($,.STERADIAN.) SOLID_ANGLE_UNIT());
#18=(GEOMETRIC_REPRESENTATION_CONTEXT(3) GLOBAL_UNIT_ASSIGNED_CONTEXT((#15,#16,#17)) REPRESENTATION_CONTEXT('','3D'));
";
pub const END: &str = "ENDSEC;\nEND-ISO-10303-21;\n";
pub struct Doc {
    pub data: String,
    next: usize,
    items: String,
}
impl Doc {
    pub fn new(name: &str) -> Self {
        Self {
            data: format!("{HEAD}#7=PRODUCT('{name}','{name}','',(#2));\n"),
            next: 20,
            items: "#11".to_owned(),
        }
    }
    pub fn push(&mut self, value: String) -> usize {
        let i = self.next;
        self.next += 1;
        writeln!(self.data, "#{i}={value};").unwrap();
        i
    }
    pub fn item(&mut self, value: String) -> usize {
        let i = self.push(value);
        write!(self.items, ",#{i}").unwrap();
        i
    }
    pub fn finish(self, kind: &str) -> String {
        format!(
            "{}#10={kind}SHAPE_REPRESENTATION('',({}),#18);\n{END}",
            self.data, self.items
        )
    }
}
pub struct Solid {
    pub points: Vec<P>,
    pub tint: Option<P>,
    pub faces: Vec<Vec<usize>>,
}
fn delta(a: P, b: P) -> P {
    std::array::from_fn(|i| a[i] - b[i])
}
fn unit(a: P) -> P {
    let n = a[0].hypot(a[1]).hypot(a[2]);
    assert!(n > 1e-10);
    a.map(|x| x / n)
}
fn direction(doc: &mut Doc, a: P) -> usize {
    let [x, y, z] = unit(a);
    doc.push(format!("DIRECTION('',({x:.12},{y:.12},{z:.12}))"))
}
fn refs(ids: &[usize]) -> String {
    ids.iter()
        .map(|i| format!("#{i}"))
        .collect::<Vec<_>>()
        .join(",")
}
pub fn save(dir: &Path, name: &str, solids: Vec<Solid>) {
    let mut doc = Doc::new(name);
    assert!(!solids.is_empty());
    let mut styles = Vec::new();
    for Solid {
        points,
        faces,
        tint,
    } in solids
    {
        let ids: Vec<_> = points
            .iter()
            .map(|[x, y, z]| doc.push(format!("CARTESIAN_POINT('',({x:.8},{y:.8},{z:.8}))")))
            .collect();
        let verts: Vec<_> = ids
            .iter()
            .map(|p| doc.push(format!("VERTEX_POINT('',#{p})")))
            .collect();
        let mut curves = std::collections::BTreeMap::new();
        let mut edges = std::collections::BTreeMap::new();
        let mut planes = vec![];
        for f in faces {
            assert!(f.len() >= 3);
            for k in 0..f.len() {
                let (i, j) = (f[k], f[(k + 1) % f.len()]);
                assert_ne!(i, j);
                assert!(
                    edges.insert((i, j), true).is_none(),
                    "{name} repeated edge {i} {j}"
                );
            }
            let mut loop_ids = vec![];
            for e in 0..f.len() {
                let (i, j) = (f[e], f[(e + 1) % f.len()]);
                let (a, b, orient) = if i < j { (i, j, ".T.") } else { (j, i, ".F.") };
                let edge = *curves.entry((a, b)).or_insert_with(|| {
                    let tangent = direction(&mut doc, delta(points[b], points[a]));
                    let vec = doc.push(format!("VECTOR('',#{tangent},1.)"));
                    let line = doc.push(format!("LINE('',#{},#{vec})", ids[a]));
                    doc.push(format!(
                        "EDGE_CURVE('',#{},#{},#{line},.T.)",
                        verts[a], verts[b]
                    ))
                });
                loop_ids.push(doc.push(format!("ORIENTED_EDGE('',*,*,#{edge},{orient})")));
            }
            let [i, j, k] = [f[0], f[1], f[f.len() - 1]];
            let [a, b, c] = delta(points[j], points[i]);
            let [x, y, z] = delta(points[k], points[i]);
            let n = direction(&mut doc, [b * z - c * y, c * x - a * z, a * y - b * x]);
            let t = direction(&mut doc, [a, b, c]);
            let ax = doc.push(format!("AXIS2_PLACEMENT_3D('',#{},#{n},#{t})", ids[i]));
            let plane = doc.push(format!("PLANE('',#{ax})"));
            let l = doc.push(format!("EDGE_LOOP('',({}))", refs(&loop_ids)));
            let bound = doc.push(format!("FACE_OUTER_BOUND('',#{l},.T.)"));
            planes.push(doc.push(format!("ADVANCED_FACE('',(#{bound}),#{plane},.T.)")));
        }
        assert!(
            edges.keys().all(|&(i, j)| edges.contains_key(&(j, i))),
            "unclosed {name}"
        );
        let shell = doc.push(format!("CLOSED_SHELL('',({}))", refs(&planes)));
        let body = doc.item(format!("MANIFOLD_SOLID_BREP('{name}',#{shell})"));
        let [r, g, b] = tint.unwrap_or_else(|| match name {
            "22E-pack" => [0.87, 0.43, 0.12],
            "COM-09151" => [0.03, 0.45, 0.41],
            x if x.starts_with("FFC-") => [0.95, 0.57, 0.14],
            _ => [0.26, 0.32, 0.46],
        });
        let rgb = doc.push(format!("COLOUR_RGB('',{r:.5},{g:.5},{b:.5})"));
        let mut style = doc.push(format!("FILL_AREA_STYLE_COLOUR('',#{rgb})"));
        for v in [
            "FILL_AREA_STYLE('',(#%))",
            "SURFACE_STYLE_FILL_AREA(#%)",
            "SURFACE_SIDE_STYLE('',(#%))",
            "SURFACE_STYLE_USAGE(.BOTH.,#%)",
            "PRESENTATION_STYLE_ASSIGNMENT((#%))",
        ] {
            style = doc.push(v.replace('%', &style.to_string()));
        }
        styles.push(doc.push(format!("STYLED_ITEM('color',(#{style}),#{body})")));
    }
    doc.push(format!(
        "MECHANICAL_DESIGN_GEOMETRIC_PRESENTATION_REPRESENTATION('',({}),#18)",
        refs(&styles)
    ));
    fs::write(
        dir.join(format!("{name}.step")),
        doc.finish("ADVANCED_BREP_"),
    )
    .unwrap();
}
pub fn vrml(file: &str) -> Vec<Solid> {
    fs::read_to_string(file)
        .unwrap()
        .split("diffuseColor")
        .skip(1)
        .map(|s| {
            let tokens = |key: &str| {
                s.split_once(key)
                    .unwrap()
                    .1
                    .split_once('[')
                    .unwrap()
                    .1
                    .split_once(']')
                    .unwrap()
                    .0
                    .split([',', ' ', '\t', '\n', '\r'])
                    .filter(|x| !x.is_empty())
            };
            let pts = tokens("point")
                .map(|x| x.parse::<f64>().unwrap() * 2.54)
                .collect::<Vec<_>>();
            let mut faces = vec![];
            let mut face = vec![];
            for x in tokens("coordIndex") {
                if x == "-1" {
                    faces.push(std::mem::take(&mut face));
                } else {
                    face.push(x.parse().unwrap());
                }
            }
            assert!(face.is_empty() && pts.len() % 3 == 0);
            let n = pts.len() / 6;
            if n > 4 && faces.len() == n + 1 && faces.last().unwrap().len() == n {
                faces.push((0..n).rev().collect());
            }
            Solid {
                tint: Some(
                    s.split_whitespace()
                        .take(3)
                        .map(|t| t.parse::<f64>().unwrap())
                        .collect::<Vec<_>>()
                        .try_into()
                        .unwrap(),
                ),
                points: pts.chunks_exact(3).map(|x| x.try_into().unwrap()).collect(),
                faces,
            }
        })
        .collect()
}
pub fn loft(rings: Vec<Vec<P>>) -> Solid {
    let n = rings[0].len();
    let k = (rings.len() - 1) * n;
    let mut faces = vec![(0..n).rev().collect(), (k..k + n).collect()];
    for i in 0..k {
        let j = if i % n == n - 1 { i + 1 - n } else { i + 1 };
        faces.push(vec![i, j, j + n, i + n]);
    }
    Solid {
        tint: None,
        points: rings.into_iter().flatten().collect(),
        faces,
    }
}
pub fn block([x, y, z]: P) -> Solid {
    loft(
        [0., z]
            .map(|h| vec![[0., 0., h], [x, 0., h], [x, y, h], [0., y, h]])
            .to_vec(),
    )
}
/// Photo-scale envelopes, +Z faces the cable. At -90 degrees about X,
/// positive local Y points down. Contact marks do not define pin numbering.
pub fn din() -> Vec<Solid> {
    let nickel = [0.69, 0.70, 0.68];
    let black = [0.08, 0.08, 0.09];
    let round = |x: f64, y: f64, rad: f64, z0: f64, z1: f64, tint: P| {
        let mut part = loft(
            [z0, z1]
                .map(|z| {
                    (0..40)
                        .map(|i| {
                            let (s, c) = (std::f64::consts::TAU * i as f64 / 40.).sin_cos();
                            [x + rad * c, y + rad * s, z]
                        })
                        .collect()
                })
                .to_vec(),
        );
        part.tint = Some(tint);
        part
    };
    // Convex envelope of the two screw ears and the central collar.
    let mut flange = loft(
        [-1.5, 0.]
            .map(|z| {
                (0..64)
                    .map(|i| {
                        let (s, c) = (std::f64::consts::TAU * i as f64 / 64.).sin_cos();
                        let (x, r) = if 10.8 * c.abs() + 2.6 > 8.55 {
                            (10.8 * c.signum(), 2.6)
                        } else {
                            (0., 8.55)
                        };
                        [x + r * c, r * s, z]
                    })
                    .collect()
            })
            .to_vec(),
    );
    flange.tint = Some(nickel);
    let mut out = vec![
        round(0., 0., 7.7, -22., -1.5, black),
        flange,
        round(0., 0., 7.6, 0., 0.25, nickel),
        round(0., 0., 6.95, 0.25, 0.5, black),
        round(0., 0., 5.65, 0.5, 0.65, [0.17, 0.17, 0.18]),
    ];
    for x in [-10.8, 10.8] {
        out.push(round(x, 0., 1.95, 0., 0.90, black));
    }
    for i in 0..5 {
        let (s, c) = (i as f64 * std::f64::consts::FRAC_PI_4).sin_cos();
        out.push(round(3.5 * c, 3.5 * s, 0.85, 0.65, 0.72, [0.015; 3]));
    }
    out
}

pub fn speaker() -> Solid {
    loft(
        [(25., 0.), (25., 2.), (14., 10.), (14., 16.)]
            .map(|(r, h)| {
                (0..96)
                    .map(|i| {
                        let (s, c) = (i as f64 * std::f64::consts::TAU / 96.).sin_cos();
                        [c * r, s * r, h]
                    })
                    .collect()
            })
            .to_vec(),
    )
}
