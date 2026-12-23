#[path = "clearance.rs"]
mod clearance;
// Surface crossings in the exported tessellation. This complements exact solid interference.
// Coplanar contact, containment and distances require separate checks.
type P = [f64; 3];
#[derive(Clone, Copy)]
struct Tri {
    p: [P; 3],
    min: P,
    max: P,
}
fn diff(p: P, q: P) -> P {
    std::array::from_fn(|i| p[i] - q[i])
}
fn cross(p: P, q: P) -> P {
    std::array::from_fn(|i| p[(i + 1) % 3] * q[(i + 2) % 3] - p[(i + 2) % 3] * q[(i + 1) % 3])
}
fn dot(p: P, q: P) -> f64 {
    p[0] * q[0] + p[1] * q[1] + p[2] * q[2]
}
fn pierce(t: Tri, u: Tri) -> bool {
    let [a, b, c] = u.p;
    let e = diff(b, a);
    let f = diff(c, a);
    let n = cross(e, f);
    for i in 0..3 {
        let d = diff(t.p[(i + 1) % 3], t.p[i]);
        let x = diff(t.p[i], a);
        let det = dot(d, n);
        if det.abs() < 1e-12 {
            continue;
        }
        let s = -dot(x, n) / det;
        if !(1e-6..=0.999999).contains(&s) {
            continue;
        }
        let w = dot(d, cross(x, f)) / det;
        let h = dot(d, cross(e, x)) / det;
        if w > 1e-7 && h > 1e-7 && w + h < 0.9999999 {
            return true;
        }
    }
    false
}
struct Node {
    min: P,
    max: P,
    tris: Vec<Tri>,
    child: Option<Box<[Node; 2]>>,
}
impl Node {
    fn new(mut tris: Vec<Tri>) -> Self {
        let min =
            std::array::from_fn(|i| tris.iter().map(|t| t.min[i]).fold(f64::INFINITY, f64::min));
        let max = std::array::from_fn(|i| {
            tris.iter()
                .map(|t| t.max[i])
                .fold(f64::NEG_INFINITY, f64::max)
        });
        let span = diff(max, min);
        let k = (0..3).max_by(|&i, &j| span[i].total_cmp(&span[j])).unwrap();
        let child = if tris.len() > 12 {
            let m = tris.len() / 2;
            tris.select_nth_unstable_by(m, |a, b| {
                (a.min[k] + a.max[k]).total_cmp(&(b.min[k] + b.max[k]))
            });
            let other = tris.split_off(m);
            Some(Box::new([
                Self::new(std::mem::take(&mut tris)),
                Self::new(other),
            ]))
        } else {
            None
        };
        Self {
            min,
            max,
            tris,
            child,
        }
    }
    fn hit(&self, t: Tri) -> bool {
        if (0..3).any(|i| self.min[i] > t.max[i] || self.max[i] < t.min[i]) {
            return false;
        }
        if let Some(c) = &self.child {
            return c.iter().any(|n| n.hit(t));
        }
        self.tris.iter().any(|&u| {
            (0..3).all(|i| u.min[i] <= t.max[i] && u.max[i] >= t.min[i])
                && (pierce(t, u) || pierce(u, t))
        })
    }
}
fn parse_obj(data: &str) -> Vec<(&str, Vec<Tri>)> {
    let mut verts = vec![[0.; 3]];
    let mut parts: Vec<(&str, Vec<Tri>)> = vec![];
    for l in data.lines() {
        if let Some(name) = l.strip_prefix("o ") {
            parts.push((name, vec![]))
        }
        if let Some(s) = l.strip_prefix("v ") {
            let mut v = s.split_whitespace();
            verts.push(std::array::from_fn(|_| {
                v.next().unwrap().parse::<f64>().unwrap()
            }));
        }
        if let Some(s) = l.strip_prefix("f ") {
            let mut v = s.split_whitespace();
            let p: [P; 3] = std::array::from_fn(|_| {
                verts[v
                    .next()
                    .unwrap()
                    .split('/')
                    .next()
                    .unwrap()
                    .parse::<usize>()
                    .unwrap()]
            });
            assert!(v.next().is_none());
            parts.last_mut().unwrap().1.push(Tri {
                p,
                min: std::array::from_fn(|i| p[0][i].min(p[1][i]).min(p[2][i])),
                max: std::array::from_fn(|i| p[0][i].max(p[1][i]).max(p[2][i])),
            });
        }
    }
    parts
}
pub fn main() {
    let data = std::fs::read_to_string("stack.obj").unwrap();
    let mut parts = parse_obj(&data);
    let lid = std::env::var("LID_OBJ")
        .ok()
        .map(|p| std::fs::read_to_string(p).unwrap());
    if let Some(lid) = lid.as_ref() {
        let top = parse_obj(lid);
        assert_eq!(top.len(), 1);
        assert_eq!(top[0].0, "Upper frame");
        parts.extend(top);
    }
    clearance::audit(&parts);
    for target in [
        "Corrected Ribbon",
        "Base",
        "SWD ribbon",
        "STDC14 socket",
        "io_PCB",
        "sidecar_PCB",
        "Carrier-pad",
    ] {
        let tree = Node::new(parts.iter().find(|p| p.0 == target).unwrap().1.clone());
        let mut hits = 0;
        for (name, tris) in &parts {
            if *name == target || *name == "Part 2 (2)" || name.starts_with("FFC-") {
                continue;
            }
            if target == "Base"
                && !tris
                    .iter()
                    .any(|t| t.max[1] > 35. && t.min[0] < 2. && t.max[0] > -176.)
            {
                continue;
            }
            if let Some(t) = tris.iter().find(|&&t| tree.hit(t)) {
                println!("{target} x {name} near {:.2?}", t.p[0]);
                hits += 1;
            }
        }
        println!("{target}: {hits} crossing bodies");
    }
}
