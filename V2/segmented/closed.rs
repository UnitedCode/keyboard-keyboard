//! Closed case thermal network. All power becomes heat. SI units and kelvin rises.
//! Run from V2/segmented with rustc --edition 2021 closed.rs.
mod battery;
#[allow(dead_code)]
mod power;
use std::{fmt::Write, fs};
const N: usize = 14;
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
const LRA: usize = 12;
const PATCH: usize = 13;
const NAMES: &str = "air\ttop\tbase\trows\tdeck\tSeed_hotspot\tcarrier\tU31\tU32\tU4\tpack_core\tpack_skin\thaptic\tpack_floor";
const MASS: State = [
    3., 530., 230., 140., 110., 4., 19., 0.08, 0.12, 4., 85., 15., 12., 52.,
];
#[path = "battery/envelope.rs"]
mod envelope;
#[derive(Clone, Copy, Debug, PartialEq)]
enum Kit {
    Stock,
    Weak,
    PadOnly,
    Suspended,
    Blocked,
    Covered,
    HotCore,
    WeakU4,
    Stagnant,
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
        Self::build(kit, false)
    }
    fn build(kit: Kit, discrete: bool) -> Self {
        Self::assembly(kit, discrete, true)
    }
    fn assembly(kit: Kit, discrete: bool, cell: bool) -> Self {
        let mut m = Self::default();
        let weak = matches!(
            kit,
            Kit::Weak | Kit::Suspended | Kit::PadOnly | Kit::Covered
        );
        let scale = if weak { 0.75 } else { 1. };
        let base = 0.447 * 0.17;
        let top = base + 2. * (0.447 + 0.17) * 0.026;
        let abs = if kit == Kit::PoorShell {
            0.0035 / 0.14
        } else {
            0.0025 / 0.18
        };
        let bottom = if matches!(kit, Kit::Blocked | Kit::Covered) {
            1.
        } else {
            7. * scale
        };
        m.reject(TOP, top / (abs + 1. / (9. * scale)));
        let floor = 0.008 / (if kit == Kit::PoorShell { 0.14 } else { 0.18 });
        let [w, d, _] = if !cell {
            [0., 0., 0.]
        } else if !discrete {
            [105., 50., 0.]
        } else if kit == Kit::PadOnly {
            envelope::PACK
        } else {
            envelope::PAD
        };
        let patch = w * d * 1e-6;
        m.reject(BASE, (base - patch) / (floor + 1. / bottom));
        m.reject(PATCH, patch / (floor + 1. / bottom));
        if cell {
            let perimeter = 2. * (w + d) * 1e-3;
            m.link(PATCH, BASE, 0.025 / (0.18 * 0.008 * perimeter));
        } else {
            // Inactive nodes, with no thermal paths into the current assembly.
            for k in [PATCH, CELL, SKIN] {
                m.g[k][k] = 1.;
            }
        }
        m.link(TOP, AIR, 1. / (3. * top));
        m.link(BASE, AIR, 1. / (2.5 * (base - patch)));
        for (i, a) in [(KEYS, 0.042), (DECK, 0.018)] {
            m.link(i, AIR, 1. / (5. * a));
            m.link(i, TOP, 1. / (4. * a));
            m.link(i, BASE, 1. / (4. * a));
        }
        if cell {
            // Thin enclosed module on insulating cradle, no clamping force or external heat sink.
            // 0.005 m² face. Require the tested housing-to-floor path to meet this budget.
            m.link(CELL, SKIN, if kit == Kit::HotCore { 6. } else { 3. });
            // Only the footprint on the floor grows with the spreader.
            let ratio = if discrete {
                envelope::PACK[0] * envelope::PACK[1] / 5250.
            } else {
                1.
            };
            m.link(SKIN, AIR, 1. / (3. * 0.006 * ratio));
            m.link(SKIN, KEYS, 1. / (4. * 0.005 * ratio));
            // Screen failed contact separately from the flat pack on a dielectric pad.
            if kit != Kit::Suspended {
                m.link(
                    SKIN,
                    PATCH,
                    if discrete {
                        if weak { 10. } else { 5. }
                    } else if kit == Kit::Weak {
                        12.
                    } else {
                        8.
                    },
                );
            }
        }
        m.link(MCU, AIR, 45.);
        m.link(MCU, POWER, 32.);
        m.link(POWER, AIR, 24.);
        m.link(POWER, BASE, 50.);
        m.link(DIODE, AIR, 192.);
        m.link(BUCK, AIR, 100.);
        m.link(TRACO, DECK, if kit == Kit::WeakU4 { 55. } else { 40. });
        if discrete {
            // Five independent contact paths to the row frame, parallel at equal power.
            m.link(LRA, KEYS, 125. / 5.);
        } else {
            m.link(LRA, DECK, 25.);
        }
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
fn budget(
    feed: power::Feed,
    audio: f64,
    haptic: f64,
    extra: f64,
    sensors: f64,
    efficiency: f64,
) -> State {
    let mut w = [0.; N];
    let deck = sensors + 0.135 + 0.005 + 3. * 3.3 / 4700. + haptic + extra;
    let logic = 3.3 * deck / 0.80;
    let cpu = 3.3 * 0.4 / 0.80;
    let branch = logic + 0.04 + audio / 0.8 + 0.05;
    let r = feed.solve(branch, cpu);
    let input = feed.supply * r.pack;
    w[KEYS] = 3.3 * (sensors + 0.005);
    w[DECK] = branch - logic + 3.3 * (deck - haptic) - w[KEYS] + r.output.powi(2) * feed.loop_r;
    w[LRA] = 3.3 * haptic;
    w[TRACO] = logic - 3.3 * deck;
    w[MCU] = cpu * 0.70;
    w[POWER] = cpu * 0.30 + r.pack.powi(2) * feed.copper;
    w[AIR] = r.pack.powi(2) * feed.leads;
    w[CELL] = input * (1. / efficiency - 1.);
    w[DIODE] = r.u31_loss;
    w[BUCK] = r.u32_loss;
    assert!((w.iter().sum::<f64>() - input / efficiency).abs() < 1e-8);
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
        x[KEYS] + power::SENSOR_A * 3.3 * 200.,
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
fn watts(feed: power::Feed, audio: f64, haptic: f64, extra: f64) -> State {
    budget(feed, audio, haptic, extra, power::BANK, power::PACK_ETA)
}
fn sweep() {
    let mut out = format!("configuration\tfeed\tambient_C\tW\t{NAMES}\thottest_IC\tresult\n");
    for variant in [
        Kit::Stock,
        Kit::Weak,
        Kit::Blocked,
        Kit::WeakU4,
        Kit::Stagnant,
        Kit::HotCore,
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
            for (load, bank, eta) in [
                ("prior", 0.36, 0.82),
                ("prior90", 0.36, power::PACK_ETA),
                ("XL40L", power::BANK, power::PACK_ETA),
                ("XL40L82", power::BANK, 0.82),
                ("XL40L92", power::BANK, 0.92),
            ] {
                let w = budget(feed, 0.1, 0.15, 0.05, bank, eta);
                for a in [25, 35, 40, 45] {
                    let t = m.steady(w).map(|x| x + a as f64);
                    writeln!(
                        out,
                        "{variant:?}\t{name}_{load}\t{a}\t{:.4}{}",
                        w.iter().sum::<f64>(),
                        record(t)
                    )
                    .unwrap();
                }
            }
        }
    }
    fs::write("heat/sweep.tsv", out).unwrap();
}
fn soak() {
    let mut out = format!("kit\tminute\t{NAMES}\thottest_IC\tresult\n");
    for kit in [Kit::Stock, Kit::Blocked, Kit::Weak] {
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
    fs::write("heat/soak.tsv", out).unwrap();
}
fn main() {
    if std::env::args().nth(1).as_deref() == Some("--rear") {
        battery::rear::run();
        return;
    }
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
        battery::run(name, level);
        for kit in [Kit::Stock, Kit::Weak] {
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
    fs::write("heat/replay.tsv", out).unwrap();
}

#[cfg(test)]
mod thermal_tests {
    use super::*;
    #[test]
    fn historical_pack_correlation() {
        let w = watts(low(), 0.1, 0.15, 0.05);
        let file = include_str!("rear/history/pack-power.tsv");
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
                let new = trial(Kit::Stock);
                let prior = Model::new(Kit::Stock)
                    .steady(budget(f, 0.1, 0.15, 0.05, 0.36, power::PACK_ETA))
                    .map(|x| x + 40.);
                for i in [AIR, MCU, TRACO, DIODE, BUCK, CELL] {
                    assert!(new[i] < prior[i]);
                }
                assert!(passes(new) && passes(trial(Kit::Weak)));
                assert!(trial(Kit::Blocked)[AIR] > new[AIR]);
            }
        }
    }
    #[test]
    fn passive_and_stable() {
        let m = Model::new(Kit::Stock);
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
        let m = Model::new(Kit::Stock);
        let w = watts(low(), 0.1, 0.15, 0.05);
        let run = |dt: usize| (0..3600 / dt).fold([0.; N], |t, _| m.solve(w, Some((t, dt as f64))));
        for (slow, fast) in run(6).iter().zip(run(1)) {
            assert!((slow - fast).abs() < 0.02);
        }
    }
}
