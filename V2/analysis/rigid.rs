use super::{MID, R, num};
use std::collections::HashMap;
// +Y toward the rear, +Z toward the keycap. Place tangent planes on the PCB neutral arc.
pub fn pose([x, y, z]: [f64; 3], mid: f64) -> [f32; 3] {
    let (s, c) = ((mid - MID) / R).sin_cos();
    let r = R + 0.5 - z / 0.91;
    [
        x as f32,
        (MID + r * s + (y - mid) * c) as f32,
        (R - r * c + (y - mid) * s) as f32,
    ]
}
pub fn mesh(stl: &str, mid: f64, out: &mut Vec<u8>) {
    let mut pts = vec![];
    for v in stl.lines().filter_map(|s| s.trim().strip_prefix("vertex ")) {
        let mut a = v.split_whitespace().map(num);
        let p = std::array::from_fn(|_| a.next().unwrap());
        assert!((p[2] == 0. || p[2] == 0.91) && (p[1] - mid).abs() < 26.);
        pts.push(pose(p, mid));
    }
    assert!(pts.len() > 1000 && pts.len().is_multiple_of(3));
    triangles(&pts, out);
}
pub fn triangles(pts: &[[f32; 3]], out: &mut Vec<u8>) {
    let mut edges = HashMap::new();
    for t in pts.chunks_exact(3) {
        let mut normal = [0.; 3];
        for i in 0..3 {
            let (j, k) = ((i + 1) % 3, (i + 2) % 3);
            let (a, b) = (t[i].map(f32::to_bits), t[j].map(f32::to_bits));
            edges.entry((a.min(b), a.max(b))).or_insert([0, 0])[usize::from(a < b)] += 1;
            normal[i] = (t[1][j] - t[0][j]) * (t[2][k] - t[0][k])
                - (t[1][k] - t[0][k]) * (t[2][j] - t[0][j]);
        }
        let len = normal[0].hypot(normal[1]).hypot(normal[2]);
        assert!(len > 0.);
        for x in [normal.map(|n| n / len), t[0], t[1], t[2]]
            .into_iter()
            .flatten()
        {
            out.extend(x.to_le_bytes())
        }
        out.extend([0; 2]);
    }
    assert!(edges.values().all(|e| *e == [1, 1]));
}
