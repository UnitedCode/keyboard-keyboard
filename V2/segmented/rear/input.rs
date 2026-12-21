//! Protected USB-C supply. Shared by the audio replay and the thermal sweep.
//! All resistances are hot loop allowances in ohms. Voltages in V, power in W.
pub const ILIM_MIN: f64 = 1.800 / 1.001;
pub const ILIM_MAX: f64 = 2.200 / 0.999;
pub const INPUT_A: f64 = 0.008; // R73 up to 2.53 mA plus comparator, shunt, eFuse, dividers
const RUN_A: f64 = 0.002; // LED
pub const R_FUSE: f64 = 0.030;
// VBUS and fused path to U60 on the two-layer carrier. Limits checked against routed copper.
pub const PRE: f64 = R_FUSE + 0.024 + 0.055;
pub const POST: f64 = 0.060 + 0.012 + 0.022 + 0.040; // U60, copper, return, pair
                                                     // Bound all carrier distribution with the long VIN branch, including J32 input copper.
pub const CARRIER_OHMS: f64 = 0.145;
pub const CABLE: f64 = 0.150;
pub const ETA_MIN: f64 = 0.85;
pub const MIN_V: f64 = 4.75;
pub const HAP_R: f64 = 0.50; // entire deck tree in series plus paired leads
pub fn threshold(high: f64, level: f64, sign: f64) -> f64 {
    let top = high * (1. + 0.001 * sign);
    level * (1. + top / (10000. * (1. - 0.001 * sign))) + sign * top * 1e-7
}
pub fn allowed(cc: [f64; 2], v: f64, running: bool, closed: bool) -> bool {
    let detect = 1.225 * 100. / 102.43;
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
    for cc in [[0.61, 0.], [0., 1.16], [1.16, 0.], [0., 0.61]] {
        let run = allowed(cc, 4.75, true, true);
        assert!(amber_ma(4.75, true, run, 2.4) > 1.);
    }
    for cc in [[1.31, 0.], [0., 1.31]] {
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
}
pub fn solve(v: f64, cable: f64, rail: f64, load: f64, h: f64, eta: f64) -> Option<Point> {
    // Upper voltage root of P=V*(Vs-V)/R for the feed and each branch.
    let root = |s: f64, r: f64, p: f64| 0.5 * (s + (s * s - 4. * r * p).sqrt());
    let hap = root(rail, HAP_R, h);
    let out = load / rail + h / hap;
    let p = out * rail / eta;
    let upstream = cable + PRE;
    let input = root(
        v - upstream * (INPUT_A + RUN_A) - POST * RUN_A,
        upstream + POST,
        p,
    );
    let source = p / input + INPUT_A + RUN_A;
    let bus = v - source * upstream;
    if !input.is_finite() || input <= 0. || !out.is_finite() {
        return None;
    }
    let converter = p - out * rail;
    // Both rails dissipate inside the shell. Cable heat is external.
    let heat =
        bus * INPUT_A + PRE * source.powi(2) + POST * (source - INPUT_A).powi(2) + input * RUN_A;
    assert!(((v - cable * source) * source - heat - p).abs() < 1e-7);
    Some(Point {
        source,
        bus,
        input,
        out,
        hap,
        heat,
        converter,
    })
}
impl Point {
    pub fn passes(&self) -> bool {
        self.source < ILIM_MIN
            && self.bus > threshold(28000., 1.116, 1.)
            && self.bus < threshold(37400., 1.183, -1.)
            && self.input >= 3.54
            && self.out <= 1.60
            && (2.0..=5.2).contains(&self.hap)
    }
}
#[test]
fn overload_and_disconnection() {
    assert!(solve(4.75, 2., 4.85, 4., 1.5, 0.85).is_none());
    assert!(!solve(4.75, CABLE, 4.85, 6., 1.5, 0.85).unwrap().passes());
    assert!(solve(4.75, CABLE, 4.85, 4., 1.5, 0.85).unwrap().passes());
    assert!(!allowed([1.7, 0.], 5., true, false));
    assert!(!allowed([0., 0.], 5., true, true));
    assert!(ILIM_MAX < 3.);
}

#[test]
fn protection_values_match_fitted_board() {
    let parts = include_str!("../sidecar/ports.tsv");
    for (part, expected) in [
        ("U60", "TPS259470LRPW"),
        ("U61", "TLV1702ID"),
        ("Q60", "2N7002"),
        ("Q61", "2N7002"),
        ("R73", "2k2"),
        ("D65", "TPD2E2U06DCKR"),
        ("D62", "LM4040A12DBZ"),
        ("R60", "1k65_0.1%"),
        ("R61", "37k4_0.1%"),
        ("R62", "10k_0.1%"),
        ("R63", "28k0_0.1%"),
        ("R64", "10k_0.1%"),
        ("R68", "5k10"),
        ("R69", "5k10"),
        ("R70", "2k43_0.1%"),
        ("R71", "100k_0.1%"),
        ("C61", "4n7_50V"),
    ] {
        assert!(
            parts
                .lines()
                .any(|r| r.starts_with(&format!("{part}\t{expected}\t"))),
            "{part}"
        );
    }
    for line in include_str!("../case/recess/routes.tsv").lines().skip(1) {
        let f: Vec<_> = line.split('\t').collect();
        if f[2] != "35" {
            continue;
        }
        let limit = match f[1] {
            "F60-U60" => 55.,
            "U31-Seed" => 108.,
            "U60-J62" => 12.,
            "J60-left-F60" | "J60-right-F60" => 24.,
            _ => panic!(),
        };
        assert!(f[3].parse::<f64>().unwrap() <= limit, "{}", f[1]);
    }
}
#[test]
fn cc_and_delayed_undervoltage_release() {
    for flip in [false, true] {
        let c = |a| if flip { [0., a] } else { [a, 0.] };
        assert!(!allowed(c(1.16), 5., false, true));
        assert!(allowed(c(1.31), 4.75, false, true));
        assert!(allowed(c(1.31), 4.35, true, true));
        assert!(!allowed(c(1.31), 4.35, false, true));
        assert!(!allowed(c(1.31), 6., true, true));
    }
}
