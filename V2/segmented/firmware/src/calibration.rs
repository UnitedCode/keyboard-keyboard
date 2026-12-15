//! Resist partial keystrokes during the 64 startup frames, independent of magnet polarity.
//! A position held for most of calibration is indistinguishable from its rest position.
use crate::constants::CALIBRATION_SAMPLES;
pub fn resting(samples: &mut [u16; CALIBRATION_SAMPLES]) -> u16 {
    samples.sort_unstable();
    let upper = CALIBRATION_SAMPLES / 2;
    let lower = (CALIBRATION_SAMPLES - 1) / 2;
    ((u32::from(samples[lower]) + u32::from(samples[upper])) / 2) as u16
}
