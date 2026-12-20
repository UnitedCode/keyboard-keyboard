//! Linear mono summing network and floating speaker load. Iterator input is in volts.
pub const RATE: f64 = 48014.0;
pub const OHMS: f64 = 8.; // One SparkFun COM-09151 on J9. Nominal resistive approximation.
pub fn speaker(samples: impl Iterator<Item = f64>) -> Vec<f64> {
    // Two equal 560k resistors combine the sources. The 100 nF coupling capacitor
    // sees their parallel resistance plus the amplifier's assumed 10k input.
    let resistance = 560e3 / 2. + 10e3;
    let decay = (-1. / (RATE * resistance * 100e-9)).exp();
    let mut cap = 0.;
    samples
        .map(|v| {
            let difference = v - cap;
            cap += difference * (1. - decay);
            let btl = 15. * 10e3 / resistance * difference;
            btl * btl / OHMS
        })
        .collect()
}

#[test]
fn settled_full_scale_reversal() {
    // The coupling capacitor can approximately double the AC excursion.
    let peak = 0.40 * std::f64::consts::SQRT_2;
    let worst = speaker(std::iter::repeat_n(-peak, 24000).chain([peak]))
        .into_iter()
        .fold(0., f64::max);
    assert!((0.042..0.045).contains(&worst));
}
