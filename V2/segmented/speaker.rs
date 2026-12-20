//! Linear mono summing network and floating speaker load. Iterator input is in volts.
pub const RATE: f64 = 48014.0;
pub fn speaker(samples: impl Iterator<Item = f64>) -> Vec<f64> {
    // Two equal 270k resistors combine the sources. The 100 nF coupling capacitor
    // sees their parallel resistance plus the amplifier's assumed 10k input.
    let resistance = 270e3 / 2. + 10e3;
    let decay = (-1. / (RATE * resistance * 100e-9)).exp();
    let mut cap = 0.;
    samples
        .map(|v| {
            let difference = v - cap;
            cap += difference * (1. - decay);
            let btl = 15. * 10e3 / resistance * difference;
            btl * btl / 4.
        })
        .collect()
}
