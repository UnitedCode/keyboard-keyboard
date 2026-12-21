//! Protected USB-C supply. Shared by the audio replay and the thermal sweep.
//! All resistances are hot loop allowances in ohms. Voltages in V, power in W.
// TPS259470L, TI eq. 7. Same protection for either Type-C advertisement.
// ±10% for settings above 1 A, ±0.3% R60 including temperature.
// Check actual production limits at 2.49 kΩ. Fast faults can overshoot.
pub const ILIM_TYP: f64 = 3334. / 2490.;
pub const ILIM_MIN: f64 = ILIM_TYP * 0.90 / 1.003;
pub const ILIM_MAX: f64 = ILIM_TYP * 1.10 / 0.997;
pub const SLEW_PF: f64 = 15000.;
pub const CC_TRIP: f64 = 1.225 * 100. / (86.6 + 100.);
pub const CC_ERROR: f64 = 0.025;
pub const INPUT_A: f64 = 0.008; // R73 up to 2.53 mA plus comparator, shunt, eFuse, dividers
pub const RUN_A: f64 = 0.002; // LED
pub const R_FUSE: f64 = 0.030;
// 70 µm nominal carrier, ≥60 µm finished. VBUS and fused path to U60 on the two-layer carrier. Limits checked against routed copper.
pub const PRE: f64 = R_FUSE + 0.014 + 0.030;
pub const POST: f64 = 0.060 + 0.007 + 0.022; // U60, common copper and return to J62
pub const SEED_R: f64 = 0.005 + 0.023 + 0.020 + 0.020; // traces, fitted shunt, return
pub const DECK_R: f64 = 0.028 + 0.020;
pub const PAIR: f64 = 0.040; // J62 to S13
pub const CPU_W: f64 = 1.65;
pub const CABLE: f64 = 0.150;
pub const ETA_MIN: f64 = 0.85;
pub const MIN_V: f64 = 4.75;
pub const SEED_PLAY_MIN: f64 = 4.25 + 0.100; // added reserve for qualified playback
pub const HAP_R: f64 = 0.50; // entire deck tree in series plus paired leads
pub fn threshold(high: f64, level: f64, sign: f64) -> f64 {
    let top = high * (1. + 0.001 * sign);
    level * (1. + top / (10000. * (1. - 0.001 * sign))) + sign * top * 1e-7
}
pub fn allowed(cc: [f64; 2], v: f64, running: bool, closed: bool) -> bool {
    let detect = CC_TRIP;
    closed
        && cc.into_iter().any(|x| x > detect)
        && v >= threshold(28000., if running { 1.09 } else { 1.20 }, 0.)
        && v < threshold(37400., 1.20, 0.)
}
/// Approximate steady indicator current. J69 feeds R73 before J68. RUN shunts
/// the LED via Q61. Model only the fully on/off states, not the switching edge.
pub fn amber_ma(bus: f64, switch: bool, run: bool, vf: f64) -> f64 {
    if !switch || run {
        return 0.;
    }
    ((bus - vf) / 2.2).max(0.)
}

#[test]
fn warn_with_dead_processor_and_clear_on_recovery() {
    for cc in [[0.61, 0.], [0., 0.61], [0.41, 0.], [0., 0.41]] {
        let run = allowed(cc, 4.75, true, true);
        assert!(amber_ma(4.75, true, run, 2.4) > 1.);
    }
    for cc in [[0.71, 0.], [0., 0.71], [1.31, 0.], [0., 1.31]] {
        assert_eq!(amber_ma(5., true, allowed(cc, 5., false, true), 2.), 0.);
        assert!(amber_ma(4., true, allowed(cc, 4., true, true), 2.) > 0.);
        assert!(amber_ma(5., true, allowed(cc, 5., true, false), 2.) > 0.);
    }
    assert_eq!(amber_ma(5., false, false, 2.), 0.);
    assert_eq!(amber_ma(0., true, false, 2.), 0.);
    assert!(0.005 + 5.5 / 2178. < INPUT_A);
}
pub struct Point {
    pub source: f64,
    pub bus: f64,
    pub input: f64,
    pub out: f64,
    pub hap: f64,
    pub heat: f64,
    pub converter: f64,
    pub seed: f64,
    pub deck_in: f64,
    pub j8: f64,
    pub deck_a: f64,
    pub buck_loss: f64,
    pub deck_loop: f64,
}
fn root(s: f64, r: f64, p: f64) -> f64 {
    0.5 * (s + (s * s - 4. * r * p).sqrt())
}

pub fn solve(v: f64, cable: f64, rail: f64, branch: f64, h: f64, eta: f64) -> Option<Point> {
    let target = super::power::setpoint(if rail < 5. { -1. } else { 1. });
    at_target(v, cable, rail, branch, h, eta, target)
}
pub fn at_target(
    v: f64,
    cable: f64,
    rail: f64,
    branch: f64,
    h: f64,
    eta: f64,
    target: f64,
) -> Option<Point> {
    let j8 = root(target, 0.060, branch);
    let deck_a = branch / j8;
    let deck_loop = deck_a.powi(2) * 0.060;
    let deck = target * deck_a / 0.90;
    let buck_loss = deck - target * deck_a;
    let hap = root(rail, HAP_R, h);
    let out = h / hap;
    // S13 typical idle draw is 10–20 mA. Floor its loss at 20 mA
    // times source voltage rather than extrapolating efficiency to zero.
    let motor = (rail * out / eta).max(rail * out + 0.020 * v);
    let converter = motor - rail * out;
    // Solve for the common protected node. Each downstream leg sees
    // its own loss. Reject collapse or failure to converge.
    let mut star = v;
    for _ in 0..40 {
        let seed = root(star, SEED_R, CPU_W);
        let deck_in = root(star, DECK_R, deck);
        let input = root(star, PAIR, motor);
        let source = CPU_W / seed + deck / deck_in + motor / input + INPUT_A + RUN_A;
        let bus = v - source * (cable + PRE);
        let next = bus - (source - INPUT_A) * POST;
        if !next.is_finite() || next <= 0. {
            return None;
        }
        if (next - star).abs() < 1e-11 {
            let heat = bus * INPUT_A
                + star * RUN_A
                + PRE * source.powi(2)
                + POST * (source - INPUT_A).powi(2)
                + SEED_R * (CPU_W / seed).powi(2)
                + DECK_R * (deck / deck_in).powi(2)
                + PAIR * (motor / input).powi(2);
            assert!(((v - cable * source) * source - heat - CPU_W - deck - motor).abs() < 1e-8);
            return Some(Point {
                source,
                bus,
                input,
                out,
                hap,
                heat,
                converter,
                seed,
                deck_in,
                j8,
                deck_a,
                buck_loss,
                deck_loop,
            });
        }
        star = next;
    }
    None
}
impl Point {
    pub fn passes(&self) -> bool {
        self.source < ILIM_MIN
            && self.bus > threshold(28000., 1.116, 1.)
            && self.bus < threshold(37400., 1.183, -1.)
            && self.input >= 3.54
            && self.out <= 1.60
            && (2.0..=5.2).contains(&self.hap)
            && self.seed >= 4.25
            && (2.5..=5.5).contains(&self.deck_in)
            && (5.0..=5.25).contains(&self.j8)
            && self.deck_a <= 0.80
    }
}
/// Independently vary U32 setpoint and S13 tolerance at light and peak motor load.
/// These are instantaneous loads. Use the duty-weighted replay for temperature.
pub fn sweep() -> String {
    use super::{pack, power};
    use std::fmt::Write;
    let mut rows = String::from(
        "source_V\tcable_mohm\tS13_eta\tS13_V\tU32_V\tzones\tUSB_A\tSeed_V\tU32_in_V\tJ8_V\tHAP_V\tinput_losses_W\tS13_loss_W\tU32_loss_W\tinside_W\tgate\n",
    );
    for v in [MIN_V, 5., 5.50] {
        for cable in [0., 0.100, CABLE] {
            for eta in [0.83, ETA_MIN, 0.90] {
                for rail in [4.85, 5., 5.15] {
                    for target in [power::setpoint(-1.), power::setpoint(1.)] {
                        for n in [0, 1, 10] {
                            let h = n as f64 * pack::ACTIVE_W + (10 - n) as f64 * pack::IDLE_W;
                            let deck = power::play_branch(0.1, pack::LOGIC_A);
                            let p = at_target(v, cable, rail, deck, h, eta, target).unwrap();
                            assert!(
                                p.passes() && p.seed >= SEED_PLAY_MIN,
                                "{v} {cable} {eta} {rail} {target} {n} seed {} j8 {}",
                                p.seed,
                                p.j8
                            );
                            writeln!(rows,"{v}\t{:.0}\t{eta}\t{rail}\t{target:.4}\t{n}\t{:.4}\t{:.4}\t{:.4}\t{:.4}\t{:.4}\t{:.4}\t{:.4}\t{:.4}\t{:.4}\tpass",1000.*cable,p.source,p.seed,p.deck_in,p.j8,p.hap,p.heat,p.converter,p.buck_loss,(v-cable*p.source)*p.source).unwrap();
                        }
                    }
                }
            }
        }
    }
    assert_eq!(rows.lines().count(), 487);
    rows
}
#[test]
fn overload_and_disconnection() {
    assert!(solve(4.75, 2., 4.85, 2., 1.5, 0.85).is_none());
    assert!(!solve(4.75, CABLE, 4.85, 5., 1.5, 0.85).unwrap().passes());
    let rated = super::power::play_branch(0.1, super::pack::LOGIC_A);
    assert!(solve(4.75, CABLE, 4.85, rated, 1.5, 0.83).unwrap().passes());
    assert!(
        !solve(4.75, CABLE, 4.85, rated + 0.4, 1.5, 0.83)
            .unwrap()
            .passes()
    );
    assert!(!allowed([1.7, 0.], 5., true, false));
    assert!(!allowed([0., 0.], 5., true, true));
    assert!(ILIM_MAX + INPUT_A < 1.5);
}

#[test]
fn protection_values_match_fitted_board() {
    let parts = include_str!("../sidecar/ports.tsv");
    for (part, expected) in [
        ("J60", "USB-C_MIDI_5V_1A5_or_3A"),
        ("U60", "TPS259470LRPW"),
        ("U61", "TLV1702ID"),
        ("Q60", "2N7002"),
        ("Q61", "2N7002"),
        ("R73", "2k2"),
        ("D65", "TPD2E2U06DCKR"),
        ("D62", "LM4041A12IDBZR"),
        ("R60", "2k49_0.1%"),
        ("R61", "37k4_0.1%"),
        ("R62", "10k_0.1%"),
        ("R63", "28k0_0.1%"),
        ("R64", "10k_0.1%"),
        ("R68", "5k10"),
        ("R69", "5k10"),
        ("R67", "12k"),
        ("R70", "86k6_0.1%"),
        ("R71", "100k_0.1%"),
        ("C61", "15n_50V"),
    ] {
        assert!(
            parts
                .lines()
                .any(|r| r.starts_with(&format!("{part}\t{expected}\t"))),
            "{part}"
        );
    }
    let board = include_str!("../sidecar/sidecar.kicad_pcb");
    assert_eq!(board.matches("(thickness 0.07)").count(), 2);
    assert_eq!(board.matches("(type \"copper\")").count(), 2);
    let mut paths = std::collections::BTreeSet::new();
    for line in include_str!("../case/recess/routes.tsv").lines().skip(1) {
        let f: Vec<_> = line.split('\t').collect();
        if f[2] != "60" {
            continue;
        }
        assert!(paths.insert(f[1]));
        let limit = match f[1] {
            "F60-U60" => 30.,
            "J62-J32" => 5.,
            "J32-Seed" => 23.,
            "J62-U32" => 28.,
            "U60-J62" => 7.,
            "J60-left-F60" | "J60-right-F60" => 14.,
            _ => panic!(),
        };
        assert!(f[3].parse::<f64>().unwrap() <= limit, "{}", f[1]);
    }
    assert_eq!(paths.len(), 7);
}
#[test]
fn cc_and_delayed_undervoltage_release() {
    for flip in [false, true] {
        let c = |a| if flip { [0., a] } else { [a, 0.] };
        assert!(!allowed(c(0.61), 5., true, true));
        assert!(allowed(c(0.71), 4.75, false, true));
        assert!(allowed(c(1.16), 5., false, true));
        assert!(allowed(c(1.31), 4.75, false, true));
        assert!(allowed(c(1.31), 4.35, true, true));
        assert!(!allowed(c(1.31), 4.35, false, true));
        assert!(!allowed(c(1.31), 6., true, true));
    }
}
