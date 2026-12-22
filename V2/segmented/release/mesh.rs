use std::{
    fs,
    io::{BufWriter, Write},
};
fn main() {
    let input = fs::read_to_string("stack.obj").unwrap();
    let mut v = vec![[0f32; 3]];
    let mut n = "";
    let mut faces = Vec::new();
    let mut parts = 0;
    for l in input.lines().chain(["o end"]) {
        if let Some(s) = l.strip_prefix("o ") {
            if !faces.is_empty() {
                let file = format!("{}/{}.stl", std::env::args().nth(1).unwrap(), n);
                let mut w = BufWriter::new(fs::File::create(file).unwrap());
                w.write_all(&[0; 80]).unwrap();
                w.write_all(&(faces.len() as u32).to_le_bytes()).unwrap();
                for tri in faces.drain(..) {
                    let [a, b, c]: [[f32; 3]; 3] = tri;
                    let mut normal = [0f32; 3];
                    for (i, m) in normal.iter_mut().enumerate() {
                        let j = (i + 1) % 3;
                        let k = (i + 2) % 3;
                        *m = (b[j] - a[j]) * (c[k] - a[k]) - (b[k] - a[k]) * (c[j] - a[j]);
                    }
                    let norm = normal.iter().map(|f| f * f).sum::<f32>().sqrt().max(1e-20);
                    for f in [normal.map(|f| f / norm), a, b, c].into_iter().flatten() {
                        w.write_all(&f.to_le_bytes()).unwrap();
                    }
                    w.write_all(&[0, 0]).unwrap();
                }
                w.flush().unwrap();
                parts += 1;
            }
            n = s;
        }
        if let Some(s) = l.strip_prefix("v ") {
            let mut f = s.split_whitespace();
            v.push(std::array::from_fn(|_| f.next().unwrap().parse().unwrap()));
        }
        if let Some(s) = l.strip_prefix("f ") {
            if matches!(
                n,
                "Left playing area"
                    | "Right playing area"
                    | "Drum and settings"
                    | "PCB mounting screws M1.6 x 4"
                    | "Corrected Ribbon"
                    | "Base"
            ) {
                let t: Vec<_> = s
                    .split_whitespace()
                    .map(|x| v[x.split('/').next().unwrap().parse::<usize>().unwrap()])
                    .collect();
                assert_eq!(t.len(), 3);
                faces.push([t[0], t[1], t[2]]);
            }
        }
    }
    assert_eq!(parts, 6);
}
