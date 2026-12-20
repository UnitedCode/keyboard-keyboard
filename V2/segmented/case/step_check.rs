//! Compare the re-imported STEP assembly with the individually placed KiCad models.
//! Different OpenCascade tessellations can sample a curved edge at different points.
use std::{
    collections::{HashMap, HashSet},
    env, fs,
    path::Path,
};
type Pt = [i32; 3];
fn load(p: &Path) -> HashSet<Pt> {
    let mut set = HashSet::new();
    let mut lo = [i32::MAX; 3];
    let mut hi = [i32::MIN; 3];
    let mut vertices = 0;
    for line in fs::read_to_string(p)
        .unwrap()
        .lines()
        .filter_map(|s| s.trim().strip_prefix("vertex "))
    {
        let mut values = line
            .split_ascii_whitespace()
            .map(|x| (1000. * x.parse::<f64>().unwrap()).round() as i32);
        let pt: Pt = std::array::from_fn(|_| values.next().unwrap());
        for i in 0..3 {
            lo[i] = lo[i].min(pt[i]);
            hi[i] = hi[i].max(pt[i]);
        }
        set.insert(pt);
        vertices += 1;
    }
    println!(
        "{} triangles, {} distinct vertices at 1 um resolution, bounds {lo:?} .. {hi:?} um",
        vertices / 3,
        set.len()
    );
    assert_eq!((lo[0], hi[0]), (-241000, 241000));
    assert_eq!(hi[1] - lo[1], 208000);
    set
}
fn compare(a: &HashSet<Pt>, b: &HashSet<Pt>) {
    let key = |p: Pt| p.map(|x| x.div_euclid(1000));
    let mut grid = HashMap::<Pt, Vec<Pt>>::new();
    for &p in b {
        grid.entry(key(p)).or_default().push(p);
    }
    let mut errors = vec![];
    for &p in a.difference(b) {
        let [x, y, z] = key(p);
        let mut best = i64::MAX;
        for i in x - 1..=x + 1 {
            for j in y - 1..=y + 1 {
                for k in z - 1..=z + 1 {
                    if let Some(list) = grid.get(&[i, j, k]) {
                        for q in list {
                            best = best.min((0..3).map(|r| i64::from(p[r] - q[r]).pow(2)).sum());
                        }
                    }
                }
            }
        }
        errors.push((best, p));
    }
    errors.sort_unstable();
    let near = errors.iter().filter(|(e, _)| *e > 25).count();
    println!(
        "{} of {} vertices have a counterpart within 5 um, worst nearest sample {:?} um",
        a.len() - near,
        a.len(),
        errors.last().map(|(d, p)| ((*d as f64).sqrt(), p))
    );
    assert!(a.len() > 200_000 && near * 1000 < a.len());
    assert!(errors.last().is_none_or(|e| e.0 <= 200 * 200));
}
fn main() {
    let arg = env::args().nth(1).unwrap();
    let tmp = Path::new(&arg);
    let a = load(&tmp.join("Import.stl"));
    let b = load(&tmp.join("Assembled.stl"));
    compare(&a, &b);
    compare(&b, &a);
}
