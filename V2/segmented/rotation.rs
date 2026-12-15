//! Sample one revolution with 36 detents, two transitions per detent.
//! Sweep the phase relative to the ADC and the order of the two contacts.
use super::{corner::Encoder, Network, CORNER};
use std::fmt::Write;
fn turn(net: &mut Network, rpm: u32, reverse: bool, phase: f64, bounce: bool) -> (usize, usize) {
    let mut encoder = Encoder::default();
    let mut right = 0;
    let mut wrong = 0;
    let edge_ms = 60_000. / (72. * f64::from(rpm));
    let start = 10. + phase;
    for tick in 0..(start + 72. * edge_ms).ceil() as u32 + 12 {
        let mut slots = [0; 8];
        // Include an assumed 125 us skew between AM15 X0 and X1 at a 1 ms frame.
        for (sel, slot) in slots.iter_mut().enumerate().take(3) {
            let time = f64::from(tick) + sel as f64 * 0.125 - start;
            let mut transitions = (time / edge_ms).floor().clamp(0., 72.) as usize;
            let elapsed = time - transitions as f64 * edge_ms;
            // One short return to the old contact state just after each edge.
            if bounce && transitions != 0 && (0.25..1.25).contains(&elapsed) {
                transitions -= 1;
            }
            let ab = if reverse { [0, 2, 3, 1] } else { [0, 1, 3, 2] }[transitions % 4];
            let v = net.sample(0, sel, 4, 10e-6, |k| {
                assert_eq!(k, CORNER + sel);
                if ab & (1 << sel) != 0 {
                    0.
                } else {
                    3.3
                }
            });
            *slot = (v * 4095. / 3.3).round() as u16;
        }
        let (step, press) = encoder.sample(&slots);
        assert!(!press);
        if step != 0 {
            if (step < 0) == reverse {
                right += 1;
            } else {
                wrong += 1;
            }
        }
    }
    (right, wrong)
}
pub(super) fn sweep(mut net: Network) -> String {
    let mut table=String::from("rpm\tbounce\ttrials\texact_turns\tmin_correct_steps\tmax_correct_steps\twrong_direction_steps\n");
    for rpm in [15, 30, 60, 90, 120, 180, 240, 300, 360, 480, 600] {
        for bounce in [false, true] {
            let mut exact = 0;
            let mut wrong = 0;
            let mut bounds = (usize::MAX, 0);
            for phase in 0..16 {
                for reverse in [false, true] {
                    let (right, errors) =
                        turn(&mut net, rpm, reverse, f64::from(phase) / 16., bounce);
                    exact += usize::from((right, errors) == (36, 0));
                    wrong += errors;
                    bounds = (bounds.0.min(right), bounds.1.max(right));
                }
            }
            if rpm <= 120 {
                assert_eq!(exact, 32, "{rpm} rpm bounce={bounce}");
            }
            writeln!(
                table,
                "{rpm}\t{bounce}\t32\t{exact}\t{}\t{}\t{wrong}",
                bounds.0, bounds.1
            )
            .unwrap();
        }
    }
    table
}
