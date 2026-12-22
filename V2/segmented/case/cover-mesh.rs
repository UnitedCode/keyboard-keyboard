//! Independent SolidCraft OBJ screen of every frame and tray pair.
//! Report conservative lower bounds, never treat a small mesh gap as B-rep clearance.
use std::{collections::BTreeMap, env, fmt::Write, fs};
type P = [f64; 3];
type Tri = [P; 3];
fn sub(a: P, b: P) -> P {
    std::array::from_fn(|i| a[i] - b[i])
}
fn dot(a: P, b: P) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: P, b: P) -> P {
    std::array::from_fn(|i| a[(i + 1) % 3] * b[(i + 2) % 3] - a[(i + 2) % 3] * b[(i + 1) % 3])
}
fn edges(a: Tri) -> Tri {
    std::array::from_fn(|i| sub(a[(i + 1) % 3], a[i]))
}
fn range(t: Tri, n: P) -> (f64, f64) {
    let [a, b, c] = t.map(|p| dot(p, n));
    (a.min(b).min(c), a.max(b).max(c))
}
// Maximum separating projection is a lower bound on triangle distance.
// Include in-plane edge normals for coplanar triangles.
fn gap(a: Tri, b: Tri, limit: f64) -> f64 {
    let u = edges(a);
    let v = edges(b);
    let (n, m) = (cross(u[0], u[1]), cross(v[0], v[1]));
    let mut best: f64 = 0.;
    for axis in [n, m]
        .into_iter()
        .chain(u.into_iter().flat_map(|x| v.map(|y| cross(x, y))))
        .chain(u.map(|x| cross(x, n)))
        .chain(v.map(|y| cross(y, m)))
    {
        let l = dot(axis, axis);
        if l < 1e-26 {
            continue;
        }
        let (al, ah) = range(a, axis);
        let (bl, bh) = range(b, axis);
        let d = (al - bh).max(bl - ah);
        if d > 0. {
            best = best.max(d / l.sqrt());
        }
        if best >= limit {
            break;
        }
    }
    best
}
#[derive(Clone, Copy)]
struct Bounds {
    lo: P,
    hi: P,
}
fn bounds(t: &[Tri]) -> Bounds {
    let mut lo = [f64::INFINITY; 3];
    let mut hi = [f64::NEG_INFINITY; 3];
    for p in t.iter().flatten() {
        for i in 0..3 {
            lo[i] = lo[i].min(p[i]);
            hi[i] = hi[i].max(p[i]);
        }
    }
    Bounds { lo, hi }
}
impl Bounds {
    fn separate(self, b: Self, r: f64) -> bool {
        (0..3).any(|i| self.lo[i] - b.hi[i] >= r || b.lo[i] - self.hi[i] >= r)
    }
}
struct Node<'a> {
    bb: Bounds,
    tris: &'a [Tri],
    branches: Option<Box<[Node<'a>; 2]>>,
}
fn build(t: &mut [Tri]) -> Node<'_> {
    let bb = bounds(t);
    if t.len() < 8 {
        return Node {
            bb,
            tris: t,
            branches: None,
        };
    }
    let axis = (0..3)
        .max_by(|&i, &j| (bb.hi[i] - bb.lo[i]).total_cmp(&(bb.hi[j] - bb.lo[j])))
        .unwrap();
    let c = |t: &Tri| t[0][axis] + t[1][axis] + t[2][axis];
    let mid = t.len() / 2;
    t.select_nth_unstable_by(mid, |a, b| c(a).total_cmp(&c(b)));
    let (a, b) = t.split_at_mut(mid);
    Node {
        bb,
        tris: &[],
        branches: Some(Box::new([build(a), build(b)])),
    }
}
impl Node<'_> {
    fn compare(&self, t: Tri, b: Bounds, dist: &mut f64) {
        if *dist == 0. || self.bb.separate(b, *dist) {
            return;
        }
        if let Some(k) = &self.branches {
            for child in k.iter() {
                child.compare(t, b, dist)
            }
        }
        for a in self.tris {
            *dist = dist.min(gap(*a, t, *dist));
        }
    }
}
// Containment in either direction. Take a majority of three non-axial rays.
fn inside(p: P, t: &[Tri], bb: Bounds) -> bool {
    if (0..3).any(|i| p[i] < bb.lo[i] || p[i] > bb.hi[i]) {
        return false;
    }
    [[1., 0.431, 0.797], [-0.71, 1., 0.357], [0.391, -0.166, 1.]]
        .into_iter()
        .filter(|&dir| {
            t.iter()
                .filter(|&&[a, b, c]| {
                    let e = sub(b, a);
                    let f = sub(c, a);
                    let h = cross(dir, f);
                    let det = dot(e, h);
                    if det.abs() < 1e-13 {
                        return false;
                    }
                    let s = sub(p, a);
                    let u = dot(s, h) / det;
                    if !(0.0..=1.).contains(&u) {
                        return false;
                    }
                    let q = cross(s, e);
                    let v = dot(dir, q) / det;
                    v >= 0. && u + v <= 1. && dot(f, q) / det > 1e-8
                })
                .count()
                % 2
                == 1
        })
        .count()
        >= 2
}
fn main() {
    let dir = env::args().nth(1).unwrap();
    let dest = env::args().nth(2).unwrap_or_else(|| format!("{dir}/out"));
    let mut objects = BTreeMap::new();
    let mut points = vec![[0.; 3]];
    let mut tris = None;
    for l in fs::read_to_string(format!("{dir}/covered.obj"))
        .unwrap()
        .lines()
    {
        if let Some(s) = l.strip_prefix("o ") {
            assert!(!objects.contains_key(s));
            tris = Some(objects.entry(s.to_string()).or_insert_with(Vec::new));
        } else if let Some(s) = l.strip_prefix("v ") {
            let mut v = s.split_whitespace();
            points.push(std::array::from_fn(|_| v.next().unwrap().parse().unwrap()));
        } else if let Some(s) = l.strip_prefix("f ") {
            let mut v = s.split_whitespace();
            let t: Tri = std::array::from_fn(|_| {
                points[v
                    .next()
                    .unwrap()
                    .split('/')
                    .next()
                    .unwrap()
                    .parse::<usize>()
                    .unwrap()]
            });
            assert!(v.next().is_none());
            tris.as_mut().unwrap().push(t);
        }
    }
    let mut log = "part\tother\tmesh_bound_mm_capped_at_0.2\tcontained\n".to_owned();
    println!("{} objects", objects.len());
    for name in ["Upper frame", "Curved tray"] {
        let mut mesh = objects.remove(name).unwrap();
        let check = mesh.clone();
        let tree = build(&mut mesh);
        for (other, t) in &objects {
            assert!(!t.is_empty());
            let mut dist = 0.2;
            let bb = bounds(t);
            if !tree.bb.separate(bb, dist) {
                for &face in t {
                    tree.compare(face, bounds(&[face]), &mut dist);
                }
            }
            let contained = inside(t[0][0], &check, tree.bb) || inside(check[0][0], t, bb);
            writeln!(log, "{name}\t{other}\t{dist:.7}\t{contained}").unwrap();
        }
    }
    fs::write(format!("{dest}/Cover-mesh.tsv"), &log).unwrap();
    // Run one complete native scan of the non-cover bodies, then test any
    // close cover pair and the three updated light windows in the kernel.
    let quoted = |s: &str| {
        assert!(!s.contains(['\\', '"', '\t', '\r', '\n']));
        format!("\"{s}\"")
    };
    let names = objects
        .keys()
        .map(|s| quoted(s))
        .collect::<Vec<_>>()
        .join(",");
    fs::write(format!("{dir}/internals.json"), format!(r#"{{"commands":[{{"command":"inspect.interference","params":{{"bodies":[{names}],"budget_s":600}}}}]}}"#)).unwrap();
    let mut tests = Vec::new();
    for body in ["Upper frame", "Curved tray"] {
        let mut against = Vec::new();
        for row in log.lines().skip(1) {
            let fields: Vec<_> = row.split('\t').collect();
            if fields[0] == body
                && (fields[2].parse::<f64>().unwrap() < 0.2
                    || fields[3] == "true"
                    || fields[1].starts_with("LED_D3.0mm")
                    || fields[1] == "Base")
            {
                against.push(quoted(fields[1]));
            }
        }
        println!("{body}: {} close or reference parts", against.len());
        assert!(!against.is_empty());
        tests.push(format!(r#"{{"command":"inspect.interference","params":{{"bodies":["{body}"],"against":[{}],"budget_s":480}}}}"#,against.join(",")));
    }
    fs::write(
        format!("{dir}/close.json"),
        format!(r#"{{"commands":[{}]}}"#, tests.join(",")),
    )
    .unwrap();
}
#[test]
fn separation() {
    let a = [[0., 0., 0.], [1., 0., 0.], [0., 1., 0.]];
    assert_eq!(gap(a, a.map(|[x, y, _]| [x, y, 0.1]), 0.2), 0.1);
    assert!(gap(a, a.map(|[x, y, z]| [x + 1.5, y, z]), 0.2) > 0.2);
    assert_eq!(
        gap(a, [[0.1, 0.1, -1.], [0.1, 0.1, 1.], [0.2, 0.2, 0.]], 0.2),
        0.
    );
}

#[test]
fn fully_enclosed_body_has_no_triangle_crossing() {
    let a = [0., 0., 0.];
    let b = [1., 0., 0.];
    let c = [0., 1., 0.];
    let d = [0., 0., 1.];
    let tetra = [[a, b, c], [b, d, c], [d, a, c], [a, d, b]];
    let bb = bounds(&tetra);
    assert!(inside([0.2; 3], &tetra, bb));
    assert!(!inside([0.6; 3], &tetra, bb));
    assert!(!inside([-0.1; 3], &tetra, bb));
}
