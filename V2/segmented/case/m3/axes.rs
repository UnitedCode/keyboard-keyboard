// The dielectric spans 0 to 0.91. The finished PCB spans -0.045 to 0.955 in local Z.
type V = [f64; 3];
#[derive(Clone, Copy)]
struct Row {
    t: V,
    s: f64,
    c: f64,
}
impl Row {
    #[allow(dead_code)]
    fn local(&self, [x, y, z]: V) -> V {
        let [a, b, d] = self.t;
        [
            x - a,
            -(y - b) * self.c - (z - d) * self.s,
            (z - d) * self.c - (y - b) * self.s,
        ]
    }
    #[allow(dead_code)]
    fn world(&self, x: f64, y: f64, z: f64) -> V {
        let [a, b, d] = self.t;
        [
            a + x,
            b - y * self.c - z * self.s,
            d - y * self.s + z * self.c,
        ]
    }
}
fn rows() -> Vec<Row> {
    include_str!("placement.tsv")
        .lines()
        .map(|l| {
            let mut a = l
                .split_whitespace()
                .skip(2)
                .map(|v| v.parse::<f64>().unwrap());
            let t = std::array::from_fn(|_| a.next().unwrap());
            let (s, c) = a.next().unwrap().to_radians().sin_cos();
            Row { t, s, c }
        })
        .collect()
}
pub fn seats() -> Vec<(usize, String, f64, f64, f64, f64)> {
    (if cfg!(feature = "switch-side") {
        include_str!("top-seats.txt")
    } else {
        include_str!("seats.txt")
    })
    .lines()
    .map(|l| {
        let mut a = l.split_whitespace();
        let i = a.next().unwrap().parse().unwrap();
        let name = a.next().unwrap().to_string();
        let mut f = || a.next().unwrap().parse().unwrap();
        (i, name, f(), f(), f(), f())
    })
    .collect()
}
