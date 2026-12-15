//! SW1 is a 36-detent, 18-pulse EC11. A/B and push are active low on AM15.
#[derive(Default)]
pub struct Encoder {
    previous: Option<usize>,
    candidate: usize,
    edges: i8,
    push_ms: u8,
    held: bool,
}

impl Encoder {
    /// Return one program step for two consistent transitions and a single
    /// panic edge after 8 ms. A diagonal jump discards partial motion.
    pub fn sample(&mut self, slots: &[u16; 8]) -> (i8, bool) {
        let mut step = 0;
        if !slots[..2].iter().any(|v| (1000..=3000).contains(v)) {
            let ab = usize::from(slots[0] < 1000) | (usize::from(slots[1] < 1000) << 1);
            if self.candidate == ab {
                if let Some(old) = self.previous.replace(ab) {
                    if old ^ ab == 3 {
                        self.edges = 0;
                    } else {
                        const DELTA: [i8; 16] =
                            [0, 1, -1, 0, -1, 0, 0, 1, 1, 0, 0, -1, 0, -1, 1, 0];
                        self.edges += DELTA[old * 4 + ab];
                        if self.edges.abs() == 2 {
                            step = self.edges / 2;
                            self.edges = 0;
                        }
                    }
                }
            } else {
                self.candidate = ab;
            }
        } else {
            self.candidate = 4;
        }
        let push = slots[2] < 1000;
        if push == self.held || (1000..=3000).contains(&slots[2]) {
            self.push_ms = 0;
        } else {
            self.push_ms += 1;
            if self.push_ms == 8 {
                self.push_ms = 0;
                self.held = push;
                return (step, push);
            }
        }
        (step, false)
    }
}

/// The high reference is AM15 X3 and the low reference is row 1 ADC0 X7.
/// This is a scan plausibility check, not a hardware power-good supervisor.
pub fn rails_valid(high: u16, low: u16) -> bool {
    high >= 3750 && low <= 250
}
