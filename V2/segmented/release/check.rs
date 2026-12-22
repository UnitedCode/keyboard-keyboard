type P = [f64; 3];
fn clip(pts: &[P], r: &[f64], min_z: f64) -> f64 {
    let mut z = f64::INFINITY;
    'tri: for t in pts.chunks_exact(3) {
        if t.iter().all(|p| p[2] < min_z) {
            continue;
        }
        let mut p = t.to_vec();
        for (k, d) in r.iter().copied().enumerate() {
            let i = k / 2;
            let mut next = vec![];
            for j in 0..p.len() {
                let a = p[j];
                let b = p[(j + 1) % p.len()];
                let inside = |v: P| if k % 2 == 0 { v[i] >= d } else { v[i] <= d };
                if inside(a) {
                    next.push(a)
                }
                if inside(a) != inside(b) {
                    next.push(std::array::from_fn(|l| {
                        a[l] + (b[l] - a[l]) * (d - a[i]) / (b[i] - a[i])
                    }))
                }
            }
            if next.is_empty() {
                continue 'tri;
            }
            p = next;
        }
        for a in p {
            z = z.min(a[2])
        }
    }
    z
}
fn main() {
    let mut vertices = vec![[0.; 3]];
    let mesh = std::fs::read_to_string("stack.obj").unwrap();
    let mut name = "";
    let mut gaps = [[(1000.0, ""); 2]; 5];
    let mut count = 0;
    for l in mesh.lines() {
        if let Some(s) = l.strip_prefix("o ") {
            name = s;
            count += 1;
            continue;
        }
        if let Some(s) = l.strip_prefix("v ") {
            let mut f = s.split_whitespace();
            vertices.push(std::array::from_fn(|_| f.next().unwrap().parse().unwrap()));
            continue;
        }
        if let Some(s) = l.strip_prefix("f ") {
            if name == "Part 2 (2)" || name.starts_with("STDC14") || name.starts_with("SWD") {
                continue;
            }
            let t: Vec<P> = s
                .split_whitespace()
                .map(|p| vertices[p.split('/').next().unwrap().parse::<usize>().unwrap()])
                .collect();
            for (j, [x, u, y, v, b, h]) in [
                [-133.344, -130.294, 46.449, 59.529, 7.051, 12.131],
                [-133.344, -130.294, 46.449, 59.529, 7.051, 15.631],
                [-157.344, -130.294, 46.449, 59.529, 10.551, 15.631],
                [-197.344, -133.344, 48.439, 57.539, 10.701, 14.981],
                [-173.344, -133.344, 48.439, 57.539, 10.701, 11.481],
            ]
            .into_iter()
            .enumerate()
            {
                if j < 2 && name.starts_with("A1-posts") {
                    continue;
                }
                if t.iter().all(|p| p[0] < x)
                    || t.iter().all(|p| p[0] > u)
                    || t.iter().all(|p| p[1] < y)
                    || t.iter().all(|p| p[1] > v)
                {
                    continue;
                }
                for (k, sign) in [1., -1.].into_iter().enumerate() {
                    let q: Vec<P> = t.iter().map(|p| [p[0], p[1], sign * p[2]]).collect();
                    let z = clip(&q, &[x, u, y, v, sign * (b + h) / 2.], -1000.)
                        - if k == 0 { h } else { -b };
                    if z < gaps[j][k].0 {
                        gaps[j][k] = (z, name);
                    }
                }
            }
        }
    }
    assert!(count > 1780);
    for (label, g) in [
        "seated",
        "lift 3.50",
        "slide left 24",
        "ribbon sweep",
        "seated cable",
    ]
    .into_iter()
    .zip(gaps)
    {
        println!(
            "{label}: top {:.3} against {}, below {:.3} against {}",
            g[0].0, g[0].1, g[1].0, g[1].1
        );
    }
    for j in [0, 4] {
        assert!(
            gaps[j][0].0 > 0. && gaps[j][1].0 > 0.,
            "seated SWD interference"
        );
    }
    let mut margin = [100.; 2];
    for i in 0..=2500 {
        let a = i as f64 / 100.;
        let offset = 4.6 * ((a - 14.) / 11.).max(0.);
        let r = a.to_radians();
        let rear = 87.5 - (35.83 + offset + 50.49 * r.cos());
        let hook = 2.5 - 1.2 / r.cos() - (3.5 - offset).max(0.) * r.tan();
        if rear < margin[0] {
            margin[0] = rear;
        }
        if hook < margin[1] {
            margin[1] = hook;
        }
    }
    println!("Bare carrier tilt sweep 25 to 0 degrees: rear {:.3}, catch {:.3}, rear slot extension reserve {:.3}",margin[0],margin[1],47.3-46_f64.hypot(8.5));
}
