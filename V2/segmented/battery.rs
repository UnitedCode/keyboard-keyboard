// Protected LIPB-103450-1S1P-22E, switch, input guard and separate U3V40F5 ahead of J32.
// Loaded voltages at the PH plug. The pack's internal drop is already upstream.
use super::*;
#[path = "pack.rs"]
mod pack;
use pack::*;
const CORE_R: f64 = 0.120;
// Original five-driver continuous stress controls, retained for comparison.
const DIRECT_W: f64 = 5. * ACTIVE_W;
#[path = "pulse.rs"]
mod pulse;
pub use pulse::rear;
fn supply(out: f64) -> power::Feed {
    power::Feed {
        supply: out,
        target: power::setpoint(if out < 5. { -1. } else { 1. }),
        ..power::STRESS
    }
}
fn branch(audio: f64, h: f64) -> f64 {
    power::stress_branch(audio, false, true) + 3.3 * h / 0.80
}
pub fn run(name: &str, audio: f64) {
    let mut log=String::from("case\tambient_C\tPH_V\tboost_out_V\teta\tpack_DC_ohm\tPH_A\tboost_in_V\tJ32_A\tSeed_V\tJ8_V\tcell_W\tboost_W\ttotal_W\tair_C\tcell_C\tLRA_C\tboost_C\thottest_IC_C\tgate\n");
    for (case, kit, ambient, eta, r, rb) in [
        ("stock", Kit::Stock, 40., ETA, CORE_R, 65.),
        ("weak", Kit::Weak, 40., ETA, CORE_R, 65.),
        ("deck_control", Kit::Weak, 40., ETA, CORE_R, 65.),
        ("ten_continuous", Kit::Weak, 40., ETA, CORE_R, 65.),
        ("desk", Kit::Stock, 25., ETA, CORE_R, 65.),
        ("blocked", Kit::Blocked, 40., ETA, CORE_R, 65.),
        ("stagnant", Kit::Stagnant, 40., ETA, CORE_R, 65.),
        ("aged", Kit::Weak, 40., ETA, 0.20, 65.),
        ("lossy", Kit::Weak, 40., 0.85, CORE_R, 65.),
        ("unseated", Kit::Stock, 40., ETA, CORE_R, 1e9),
        ("hot", Kit::Stock, 45., ETA, CORE_R, 65.),
    ] {
        for plug in [3.3, 3.5, 3.7, FLOOR_V, 4.0, 4.2] {
            for out in [4.8, 5., 5.2] {
                let feed = supply(out);
                let pairs = if case == "ten_continuous" { 2. } else { 1. };
                let direct = if case == "deck_control" {
                    0.
                } else {
                    pairs * DIRECT_W
                };
                let h = pairs * LOGIC_A / 2. + (pairs * DIRECT_W - direct) / 3.3;
                let rail = feed.solve(branch(audio, h), 3.3 * 0.4 / 0.80);
                let mut w = budget(feed, audio, h, 0.05, power::BANK, 1.);
                let p = out * rail.pack;
                let i = input(plug, p / eta + direct);
                let vi = plug - i * INPUT_R;
                let boost = p * (1. / eta - 1.);
                w[CELL] = r * i * i;
                // Include switches, eFuse and leads at the boost hotspot. The
                // two thermal paths are eliminated exactly at equilibrium.
                let q = boost + INPUT_R * i * i;
                let ra = if kit == Kit::Stagnant { 200. } else { 100. };
                let mut m = Model::build(kit, true);
                if pairs > 1. {
                    m.link(LRA, KEYS, 125. / 5.);
                }
                m.link(AIR, BASE, ra + rb);
                w[AIR] += q * rb / (ra + rb);
                w[BASE] += q * ra / (ra + rb);
                let motors = pairs * 5. * 1.2 * 0.080;
                w[DECK] += w[LRA] + direct - motors;
                w[LRA] = motors;
                let total = w.iter().sum::<f64>();
                assert!((total - (plug + i * r) * i).abs() < 1e-7);
                let t = m.steady(w).map(|x| x + ambient);
                let tb = (t[AIR] * rb + t[BASE] * ra + q * ra * rb) / (ra + rb);
                let ic = peak(t).max(tb);
                let pass = plug >= FLOOR_V
                    && passes(t)
                    && ic < 85.
                    && rail.vin >= 4.25
                    && (5.0..=5.25).contains(&rail.j8)
                    && rail.pack <= 1.25
                    && rail.output <= 0.8
                    && i < GUARD_MIN
                    && vi >= 2.7;
                if matches!(case, "stock" | "weak" | "desk") && plug >= FLOOR_V {
                    assert!(pass, "{case} {plug} {out} {name}");
                }
                if name == "design"
                    && plug == FLOOR_V
                    && out == 4.8
                    && matches!(case, "blocked" | "aged" | "unseated" | "deck_control")
                {
                    assert!(!pass, "lost failure control {case}");
                }
                writeln!(log,"{case}\t{ambient}\t{plug}\t{out}\t{eta}\t{r}\t{i:.4}\t{vi:.3}\t{:.4}\t{:.4}\t{:.4}\t{:.4}\t{boost:.4}\t{total:.4}\t{:.2}\t{:.2}\t{:.2}\t{tb:.2}\t{ic:.2}\t{}",rail.pack,rail.vin,rail.j8,w[CELL],t[AIR],t[CELL],t[LRA],if pass{"pass"}else{"hold"}).unwrap();
            }
        }
    }
    fs::write(format!("battery/{name}.tsv"), log).unwrap();
    if name == "design" {
        ramp();
    }
    if matches!(name, "usb_din_aux" | "design") {
        pulse::run(name, audio);
    }
}
fn ramp() {
    let mut log = String::from("mode\tcap_uF\tms\tU31_A\tPH_A\tSeed_V\tguard_min_margin_A\tgate\n");
    for l in fs::read_to_string("ramp.tsv").unwrap().lines().skip(1) {
        let col: Vec<_> = l.split('\t').collect();
        let feed = power::Feed {
            target: power::setpoint(1.),
            ..supply(4.8)
        };
        let cap = col[1].parse::<f64>().unwrap();
        let ms = col[2].parse::<f64>().unwrap();
        let load = branch(if col[0] == "boot" { 0. } else { 0.1 }, LOGIC_A);
        let rail = feed.solve(
            load + cap * 1e-3 * feed.target.powi(2) / ms,
            3.3 * 0.4 / 0.8,
        );
        let enabled = col[0] != "boot";
        let i = input(
            FLOOR_V,
            4.8 * rail.pack / ETA + 10. * if enabled { ACTIVE_W } else { IDLE_W },
        );
        assert!(i < 2.5 && rail.pack < 1.25 && rail.vin > 4.25);
        if !enabled {
            assert!(i < GUARD_MIN);
        }
        writeln!(
            log,
            "{}\t{cap}\t{ms}\t{:.4}\t{i:.4}\t{:.3}\t{:.4}\t{}",
            col[0],
            rail.pack,
            rail.vin,
            GUARD_MIN - i,
            if i < GUARD_MIN { "pass" } else { "hold" }
        )
        .unwrap();
    }
    assert_eq!(log.lines().count(), 19);
    fs::write("battery/ramp.tsv", log).unwrap();
}

#[cfg(test)]
#[path = "firmware/src/clunk.rs"]
mod clunk;
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn single_missing_ack_inhibits_all_rows() {
        for fail in 0..114 {
            let mut writes = Vec::new();
            let armed = clunk::configure(|addr, data| {
                writes.push((addr, data.to_vec()));
                writes.len() != fail + 1
            });
            assert!(!armed);
            assert!(writes.ends_with(&[(0x70, vec![0]), (0x71, vec![0])]));
        }
    }
    #[test]
    fn ten_isolated_ports_then_disconnect() {
        let mut ports = vec![];
        let mut n = 0;
        assert!(clunk::configure(|addr, data| {
            match addr {
                0x70 | 0x71 => ports.push((addr, data[0])),
                0x5a => n += 1,
                _ => panic!(),
            }
            true
        }));
        let mut expected = vec![(0x70, 0), (0x71, 0)];
        for bank in [0x70, 0x71] {
            expected.extend([1, 2, 4, 8, 16, 0].map(|b| (bank, b)));
        }
        assert_eq!((ports, n), (expected, 100));
    }
    #[test]
    fn continuous_and_startup_current() {
        let rail = supply(4.8).solve(branch(0.1, LOGIC_A), 1.65);
        let i = concurrent(4.8 * rail.pack, 10);
        assert!(GUARD_MIN - i > 0.1);
        assert!(input(3.7, 4.8 * rail.pack / 0.85 + 2. * DIRECT_W) > GUARD_MIN);
        assert!(input(FLOOR_V, 4.8 * 0.995 / ETA + 2. * DIRECT_W) > GUARD_MIN);
    }
}
