//! DC input model shared by the trace, concurrent USB trial and thermal sweep.
pub const DIRECT_W: f64 = 5. * 0.150;
pub const LOGIC_A: f64 = 0.010;
pub const INPUT_R: f64 = 0.080;
pub const ETA: f64 = 0.90;
pub const LIMIT: f64 = 2.2;
pub fn input(v: f64, p: f64) -> f64 {
    let d = v * v - 4. * INPUT_R * p;
    assert!(d > 0.);
    let i = 2. * p / (v + d.sqrt());
    assert!(((v - i * INPUT_R) * i - p).abs() < 1e-7);
    i
}
pub fn concurrent(deck_w: f64, active: usize) -> f64 {
    assert!(active <= 5);
    let i = input(3.5, deck_w / ETA + DIRECT_W * active as f64 / 5.);
    assert!(i < 0.9 * LIMIT);
    i
}
