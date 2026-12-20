//! Closed case thermal network. All power becomes heat. SI units and kelvin rises.
//! Run from V2/segmented with rustc --edition 2021 closed.rs.
#[allow(dead_code)]
mod power;
use std::{fmt::Write, fs};
const N: usize = 17;
type State = [f64; N];
const AIR: usize = 0;
const TOP: usize = 1;
const BASE: usize = 2;
const KEYS: usize = 3;
const DECK: usize = 4;
const MCU: usize = 5;
const POWER: usize = 6;
const DIODE: usize = 7;
const BUCK: usize = 8;
const TRACO: usize = 9;
const CELL: usize = 10;
const SKIN: usize = 11;
const LEFT: usize = 12;
const RIGHT: usize = 13;
const LRA: usize = 14;
const TRAY: usize = 15;
const SHOE: usize = 16;
const NAMES:&str="air\ttop\tbase\trows\tdeck\tSeed_hotspot\tcarrier\tU31\tU32\tU4\tpack_core\tpack_skin\tpack_sink\tboard_sink\thaptic\ttray\tshoe";
const MASS: State = [
    3., 530., 230., 140., 110., 4., 19., 0.08, 0.12, 4., 290., 39., 195., 195., 12., 47., 52.,
];
#[derive(Clone, Copy, Debug, PartialEq)]
enum Kit {
    Stock,
    Inside,
    Closed,
    Blocked,
    Lifted,
    Weak,
    NoSeedPad,
    Blanket,
    HotCore,
    WeakU4,
    InsideWeak,
    NoLid,
    Bare,
    Stagnant,
    Uneven,
    NoSaddle,
    PoorShell,
}
#[derive(Default)]
struct Model {
    g: [State; N],
    outside: State,
}
impl Model {
    fn link(&mut self, i: usize, j: usize, r: f64) {
        let w = 1. / r;
        self.g[i][i] += w;
        self.g[j][j] += w;
        self.g[i][j] -= w;
        self.g[j][i] -= w;
    }
    fn reject(&mut self, i: usize, w: f64) {
        self.g[i][i] += w;
        self.outside[i] += w;
    }
    fn new(kit: Kit) -> Self {
        let mut m = Self::default();
        let stock = matches!(kit, Kit::Stock | Kit::Bare);
        let blocked = kit == Kit::Blocked || kit == Kit::Blanket;
        let scale = if matches!(kit, Kit::Weak | Kit::InsideWeak) {
            0.75
        } else if kit == Kit::Blanket {
            0.25
        } else {
            1.
        };
        let base = 0.447 * 0.17;
        let top = base + 2. * (0.447 + 0.17) * 0.026;
        let abs = if kit == Kit::PoorShell {
            0.0035 / 0.14
        } else {
            0.0025 / 0.18
        };
        let left = 0.19 * 0.095;
        let right = 0.19 * 0.095;
        let free = base - left - right;
        // Walls exchange heat by convection with air and by radiation with boards.
        m.reject(TOP, top / (abs + 1. / (9. * scale)));
        m.reject(
            BASE,
            free / (abs + 1. / (if blocked { 1. } else { 7. * scale })),
        );
        m.link(TOP, AIR, 1. / (3. * top));
        m.link(BASE, AIR, 1. / (2.5 * free));
        for (i, a) in [(KEYS, 0.042), (DECK, 0.018)] {
            m.link(i, AIR, 1. / (5. * a));
            m.link(i, TOP, 1. / (4. * a));
            m.link(i, BASE, 1. / (4. * a * free / base));
        }
        // Exposed area in m². Only the projected area gets radiation credit.
        for (i, a, fins) in [(LEFT, left, 19.), (RIGHT, right, 19.)] {
            let g = if blocked {
                a
            } else if stock || matches!(kit, Kit::Inside | Kit::InsideWeak) {
                7. * a
            } else {
                7. * a + 2.5 * 0.85 * 2. * 0.012 * 0.095 * fins
            };
            m.reject(i, g * scale);
            m.link(i, AIR, abs / a + 1. / (2.5 * a));
        }
        let contact = if matches!(kit, Kit::Weak | Kit::InsideWeak) {
            2.
        } else {
            1.
        };
        m.link(CELL, SKIN, if kit == Kit::HotCore { 6. } else { 3. });
        m.link(SKIN, AIR, 1. / (3. * 0.018));
        m.link(SKIN, TOP, 1. / (4. * 0.009));
        m.link(TRAY, LEFT, abs / 0.012 + 0.25);
        m.link(SHOE, RIGHT, abs / 0.012 + 0.25);
        m.link(SKIN, TRAY, if stock { 15. } else { contact * 0.8 });
        m.link(MCU, AIR, 45.);
        m.link(
            MCU,
            POWER,
            if matches!(kit, Kit::Uneven | Kit::NoSaddle) {
                64.
            } else {
                32.
            },
        );
        m.link(POWER, AIR, 24.);
        m.link(POWER, BASE, 50.);
        if kit == Kit::Stock {
            m.link(DIODE, AIR, 192.);
            m.link(BUCK, AIR, 100.);
        } else {
            // Barrel walls and half the contact area in parallel, plus lateral spreading.
            let impaired = matches!(kit, Kit::Weak | Kit::InsideWeak);
            let plating = if impaired { 15e-6 } else { 20e-6 };
            let via_g = 360. * std::f64::consts::PI * 0.0003 * plating / 0.0012;
            let board_g = 0.30 * 0.016 * 0.014 * 0.5 / 0.0012;
            let path = |n: f64| 1. / (via_g * n + board_g) + if impaired { 14. } else { 8. };
            m.link(
                DIODE,
                POWER,
                52. + path(if kit == Kit::Bare { 0. } else { 3. }),
            );
            m.link(
                BUCK,
                POWER,
                33.2 + path(if kit == Kit::Bare { 4. } else { 8. }),
            );
            if !stock && kit != Kit::Lifted {
                // 16 x 14 mm insulating interface over the eleven ground vias.
                m.link(POWER, SHOE, contact * (0.0008 / (3. * 0.016 * 0.014) + 3.));
            }
            if !stock && kit != Kit::NoSeedPad {
                m.link(POWER, SHOE, contact * 6.);
            }
        }
        m.link(
            TRACO,
            DECK,
            if matches!(kit, Kit::WeakU4 | Kit::NoLid | Kit::Weak | Kit::InsideWeak) {
                55.
            } else {
                40.
            },
        );
        if !stock && kit != Kit::NoSaddle {
            m.link(
                MCU,
                SHOE,
                if matches!(kit, Kit::Uneven | Kit::Weak | Kit::InsideWeak) {
                    140.
                } else {
                    75.
                },
            );
        }
        if !stock && kit != Kit::NoLid {
            m.link(TRACO, TOP, 100. + (contact - 1.) * 40.);
        }
        m.link(LRA, DECK, 25.);
        if kit == Kit::Stagnant {
            for j in 1..N {
                let g = -0.5 * m.g[AIR][j];
                if g > 0. {
                    m.g[AIR][AIR] -= g;
                    m.g[j][j] -= g;
                    m.g[AIR][j] += g;
                    m.g[j][AIR] += g;
                }
            }
        }
        m
    }
    // Gaussian elimination, with optional backward Euler storage terms.
    fn solve(&self, mut w: State, prior: Option<(State, f64)>) -> State {
        let mut a = self.g;
        if let Some((x, dt)) = prior {
            for i in 0..N {
                a[i][i] += MASS[i] / dt;
                w[i] += MASS[i] * x[i] / dt;
            }
        }
        for i in 0..N {
            let diag = a[i][i];
            assert!(diag > 0.);
            w[i] /= diag;
            for v in &mut a[i][i..] {
                *v /= diag;
            }
            for j in 0..N {
                if j == i {
                    continue;
                }
                let k = a[j][i];
                w[j] -= k * w[i];
                let pivot = a[i];
                for (entry, factor) in a[j][i..].iter_mut().zip(&pivot[i..]) {
                    *entry -= k * factor;
                }
            }
        }
        w
    }
    fn steady(&self, w: State) -> State {
        let x = self.solve(w, None);
        let watts = w.iter().sum::<f64>();
        assert!((self.outside.iter().zip(x).map(|(g, t)| g * t).sum::<f64>() - watts).abs() < 1e-8);
        assert!(x.iter().all(|v| v.is_finite() && *v >= 0.));
        x
    }
}
fn watts(feed: power::Feed, audio: f64, haptic: f64, extra: f64) -> State {
    let mut w = [0.; N];
    let deck = 0.36 + 0.135 + 0.005 + 3. * 3.3 / 4700. + haptic + extra;
    let logic = 3.3 * deck / 0.80;
    let cpu = 3.3 * 0.4 / 0.80;
    let branch = logic + 0.04 + audio / 0.8 + 0.05;
    let r = feed.solve(branch, cpu);
    let input = feed.supply * r.pack;
    w[KEYS] = 3.3 * (0.36 + 0.005);
    w[DECK] = branch - logic + 3.3 * (deck - haptic) - w[KEYS] + r.output.powi(2) * feed.loop_r;
    w[LRA] = 3.3 * haptic;
    w[TRACO] = logic - 3.3 * deck;
    w[MCU] = cpu * 0.70;
    w[POWER] = cpu * 0.30 + r.pack.powi(2) * feed.copper;
    w[AIR] = r.pack.powi(2) * feed.leads;
    w[CELL] = input * (1. / 0.82 - 1.);
    w[DIODE] = r.u31_loss;
    w[BUCK] = r.u32_loss;
    assert!((w.iter().sum::<f64>() - input / 0.82).abs() < 1e-8);
    w
}
fn low() -> power::Feed {
    power::Feed {
        target: power::setpoint(-1.),
        ..power::LOW
    }
}
fn peak(x: State) -> f64 {
    [
        x[MCU],
        x[DIODE],
        x[BUCK],
        x[TRACO],
        x[DECK] + 0.065 * 115.,
        x[KEYS] + 0.0036 * 3.3 * 333.2,
    ]
    .into_iter()
    .fold(0., f64::max)
}
fn passes(t: State) -> bool {
    t[AIR] < 50. && t[CELL] < 55. && peak(t) < 85. && t[LRA] < 70.
}
fn record(t: State) -> String {
    let mut out = String::new();
    for c in t {
        write!(out, "\t{c:.3}").unwrap();
    }
    write!(
        out,
        "\t{:.3}\t{}",
        peak(t),
        if passes(t) { "pass" } else { "hold" }
    )
    .unwrap();
    out
}
fn guard_geometry() {
    let pcb = fs::read_to_string("seed/seed.kicad_pcb").unwrap();
    // Catch stale pad locations or reverted copper in this specific revision.
    for token in [
        "(at 184 60 0)",
        "(at 192 52.2 90)",
        "(start 84.27 56.49)(end 93.27 87.49)",
        "(start 179.5 48.5)(end 196.5 63.5)",
        "(xy 179 48)(xy 197 48)(xy 197 64)(xy 179 64)",
    ] {
        assert!(pcb.contains(token), "recheck thermal seat {token}");
    }
    for pos in [
        "192 49.05",
        "192 53.7",
        "192 55.95",
        "192 58.65",
        "181.6 60",
        "186.45 60",
        "188.3 60",
        "190.05 60",
        "191.35 60",
        "192.65 60",
        "193.95 60",
    ] {
        assert!(pcb.lines().any(|s| s.contains("(via")
            && s.contains(&format!("(at {pos})"))
            && s.contains("(net 1)")));
    }
    let rows = fs::read_to_string("row-power.tsv").unwrap();
    assert_eq!(
        rows.lines()
            .skip(1)
            .map(|l| l
                .split_whitespace()
                .nth(1)
                .unwrap()
                .parse::<usize>()
                .unwrap())
            .sum::<usize>(),
        100
    );
}
fn sweep() {
    let mut out = format!("configuration\tfeed\tambient_C\tW\t{NAMES}\thottest_IC\tresult\n");
    for variant in [
        Kit::Stock,
        Kit::Inside,
        Kit::Closed,
        Kit::Weak,
        Kit::Lifted,
        Kit::NoSeedPad,
        Kit::Blocked,
        Kit::Blanket,
        Kit::HotCore,
        Kit::WeakU4,
        Kit::InsideWeak,
        Kit::NoLid,
        Kit::Bare,
        Kit::Stagnant,
        Kit::Uneven,
        Kit::NoSaddle,
        Kit::PoorShell,
    ] {
        let m = Model::new(variant);
        for (name, feed) in [
            ("floor", low()),
            ("nominal", power::STRESS),
            (
                "high",
                power::Feed {
                    supply: 5.25,
                    target: power::setpoint(1.),
                    ..power::STRESS
                },
            ),
            (
                "lossy",
                power::Feed {
                    efficiency: 0.85,
                    ..low()
                },
            ),
        ] {
            let mut w = watts(feed, 0.1, 0.15, 0.05);
            if matches!(variant, Kit::Uneven | Kit::NoSaddle) {
                w[MCU] += 0.33;
                w[POWER] -= 0.33;
            }
            for a in [25, 30, 35, 40, 45, 50, 55] {
                let t = m.steady(w).map(|x| x + f64::from(a));
                writeln!(
                    out,
                    "{variant:?}\t{name}\t{a}\t{:.4}{}",
                    w.iter().sum::<f64>(),
                    record(t)
                )
                .unwrap();
                if matches!(variant, Kit::Closed | Kit::Weak) && a <= 40 && name != "lossy" {
                    assert!(passes(t), "{variant:?} {name} {a} {t:?}");
                }
                if variant == Kit::Inside && a <= 35 && name != "lossy" {
                    assert!(passes(t));
                }
                if a >= 40 && matches!(variant, Kit::Stock | Kit::Blocked | Kit::Blanket) {
                    assert!(!passes(t));
                }
            }
        }
    }
    fs::write("cooling/sweep.tsv", out).unwrap();
}
fn soak() {
    let mut out = format!("kit\tminute\t{NAMES}\thottest_IC\tresult\n");
    for kit in [Kit::Closed, Kit::Blocked, Kit::Weak] {
        let m = Model::new(kit);
        let w = watts(low(), 0.1, 0.15, 0.05);
        let eq = m.steady(w);
        let mut state = [0.; N];
        for step in 0..=3600 {
            if step % 10 == 0 {
                let t = state.map(|x| x + 40.);
                writeln!(out, "{kit:?}\t{}{}", step / 10, record(t)).unwrap();
            }
            let next = m.solve(w, Some((state, 6.)));
            let mut storage = 0.;
            let mut rejected = 0.;
            for i in 0..N {
                assert!(next[i] >= state[i] - 1e-8 && next[i] <= eq[i] + 1e-8);
                storage += MASS[i] * (next[i] - state[i]) / 6.;
                rejected += m.outside[i] * next[i];
            }
            assert!((storage + rejected - w.iter().sum::<f64>()).abs() < 1e-8);
            state = next;
        }
    }
    fs::write("cooling/soak.tsv", out).unwrap();
}
fn main() {
    guard_geometry();
    sweep();
    soak();
    replay();
}

// The USB bench has a separate mock bus. Hold its measured peak window forever,
// with the continuous actuator reserve. Do the same for each ARM peak.
fn replay() {
    let report = fs::read_to_string("monitor.txt").unwrap();
    let usb = fs::read_to_string(
        std::env::args()
            .nth(1)
            .expect("USB test log with --nocapture required"),
    )
    .unwrap();
    assert!(
        usb.contains("test result: ok.")
            && usb.contains("test concurrent_inputs_under_load ...")
            && !usb.contains("... ignored")
            && !usb.contains("test result: FAILED")
    );
    let mut peaks = report.lines().filter_map(|s| {
        s.split_once("Peak window ")
            .map(|(_, n)| n.split_whitespace().next().unwrap().parse::<f64>().unwrap() / 1000.)
    });
    let simultaneous = usb
        .lines()
        .find(|s| s.contains("USB + DIN + AUX + 90 panel notes"))
        .unwrap();
    let usb_peak = simultaneous
        .split_once("accessory, ")
        .unwrap()
        .1
        .split_whitespace()
        .next()
        .unwrap()
        .parse::<f64>()
        .unwrap();
    let mut out =
        format!("stimulus\taudio_W\tkit\tambient_C\tinput_W\t{NAMES}\thottest_IC\tresult\n");
    for (name, level) in [
        ("standalone", peaks.next().unwrap()),
        ("moving", peaks.next().unwrap()),
        ("usb_din_aux", usb_peak),
        ("design", 0.10),
    ] {
        assert!(level > 0. && level <= 0.10);
        for kit in [Kit::Closed, Kit::Weak] {
            let w = watts(low(), level, 0.15, 0.05);
            let t = Model::new(kit).steady(w).map(|x| x + 40.);
            assert!(passes(t));
            writeln!(
                out,
                "{name}\t{level:.5}\t{kit:?}\t40\t{:.4}{}",
                w.iter().sum::<f64>(),
                record(t)
            )
            .unwrap();
        }
    }
    assert!(peaks.next().is_none());
    fs::write("cooling/replay.tsv", out).unwrap();
}

#[cfg(test)]
mod thermal_tests {
    use super::*;
    #[test]
    fn correlation() {
        let w = watts(low(), 0.1, 0.15, 0.05);
        let file = fs::read_to_string("power.tsv").unwrap();
        let p: Vec<f64> = file
            .lines()
            .find(|s| s.starts_with("floor\tall\t25\t3\t"))
            .unwrap()
            .split('\t')
            .skip(2)
            .take(27)
            .map(|s| s.parse().unwrap())
            .collect();
        for (a, b) in [
            (w[DIODE], p[15]),
            (w[BUCK], p[16]),
            (w[CELL], p[17]),
            (w.iter().sum(), p[18]),
        ] {
            assert!((a - b).abs() < 0.00051);
        }
    }
    #[test]
    fn ordered() {
        for centivolts in 475..=525 {
            for sign in [-1., 1.] {
                let f = power::Feed {
                    supply: centivolts as f64 / 100.,
                    target: power::setpoint(sign),
                    ..power::STRESS
                };
                let w = watts(f, 0.1, 0.15, 0.05);
                let trial = |k| Model::new(k).steady(w).map(|t| t + 40.);
                let new = trial(Kit::Closed);
                let prior = trial(Kit::Stock);
                for i in [AIR, MCU, TRACO, DIODE, BUCK, CELL] {
                    assert!(new[i] < prior[i]);
                }
                assert!(passes(new) && passes(trial(Kit::Weak)));
                assert!(!passes(trial(Kit::Blocked)) && !passes(trial(Kit::NoLid)));
            }
        }
    }
    #[test]
    fn passive_and_stable() {
        let m = Model::new(Kit::Closed);
        let w = watts(low(), 0.1, 0.15, 0.05);
        let steady = m.steady(w);
        let next = m.solve(w, Some((steady, 1.)));
        let off = m.solve([0.; N], Some((steady, 1.)));
        for i in 0..N {
            assert!((next[i] - steady[i]).abs() < 1e-8);
            assert!(off[i] >= 0. && off[i] <= steady[i] + 1e-8);
            for j in 0..N {
                assert_eq!(m.g[i][j], m.g[j][i]);
            }
        }
    }
    #[test]
    fn time_convergence() {
        let m = Model::new(Kit::Closed);
        let w = watts(low(), 0.1, 0.15, 0.05);
        let run = |dt: usize| (0..3600 / dt).fold([0.; N], |t, _| m.solve(w, Some((t, dt as f64))));
        for (slow, fast) in run(6).iter().zip(run(1)) {
            assert!((slow - fast).abs() < 0.02);
        }
    }
}
