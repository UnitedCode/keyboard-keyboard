//! DC input model shared by the trace, concurrent USB trial and thermal sweep.
pub const ACTIVE_W: f64 = 0.150;
pub const IDLE_W: f64 = 0.003;
pub const LOGIC_A: f64 = 0.020;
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
    assert!(active <= 10);
    let i = input(
        3.5,
        deck_w / ETA + ACTIVE_W * active as f64 + IDLE_W * (10 - active) as f64,
    );
    assert!(i < 0.9 * LIMIT);
    i
}

// Propagate actual per-side strobes into every power replay. Merge overlaps on
// the same device only. Times are ns from reset, zones are zero-based.
pub fn events(trace: &str) -> Vec<(u64, usize)> {
    let edges = trace
        .split_once("J11 edges (ns) [")
        .unwrap()
        .1
        .split(']')
        .next()
        .unwrap()
        .split('(')
        .filter_map(|s| {
            s.split_once(", true)")
                .map(|(t, _)| t.parse::<u64>().unwrap())
        });
    let zones = trace
        .split_once("J11 zones (1L=1,1R=2,...,5R=10) [")
        .unwrap()
        .1
        .split(']')
        .next()
        .unwrap()
        .split(", ")
        .map(|s| s.parse::<usize>().unwrap() - 1);
    assert_eq!(edges.clone().count(), zones.clone().count());
    let e: Vec<_> = edges.zip(zones).collect();
    assert!(e.iter().all(|&(_, z)| z < 10));
    assert!(e.windows(2).all(|w| w[0].0 < w[1].0));
    e
}
pub fn active_mask(events: &[(u64, usize)], start: u64, end: u64, width_ms: u64) -> u16 {
    let mut mask = 0;
    for &(ns, z) in events {
        if ns < end && start < ns + width_ms * 1_000_000 {
            mask |= 1 << z;
        }
    }
    mask
}
