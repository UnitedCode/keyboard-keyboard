//! Group 0 USB MIDI Streaming. USB carries each UMP word least-significant byte first.
use crate::engine::Event;
pub const GTB: [u8; 18] = [
    5, 0x26, 1, 18, 0, 13, 0x26, 2, 1, 0, 0, 1, 0, 0x11, 0, 0, 0, 0,
];
// MIDI Association bit replication preserves the centered controller value and endpoints.
fn scale(v: u32, bits: u32, to: u32) -> u32 {
    let mut out = v << (to - bits);
    if v > (1 << (bits - 1)) {
        let rep = v & ((1 << (bits - 1)) - 1);
        let mut left = to - bits;
        while left > 0 {
            let n = left.min(bits - 1);
            left -= n;
            out |= (rep >> (bits - 1 - n)) << left;
        }
    }
    out
}
pub fn encode(Event(s, n, v): Event, ump: bool) -> ([u8; 8], usize) {
    if !ump {
        return ([s >> 4, s, n, v, 0, 0, 0, 0], 4);
    }
    let (index, value) = match s >> 4 {
        8 | 9 => (n, scale(v.into(), 7, 16) << 16),
        12 => (0, (n as u32) << 24),
        14 => (0, scale(n as u32 + 128 * v as u32, 14, 32)),
        _ => (n, scale(v.into(), 7, 32)),
    };
    let [a, b, c, d] = value.to_le_bytes();
    ([0, index, s, 0x40, a, b, c, d], 8)
}
#[derive(Default)]
pub struct Decoder {
    word: [u8; 4],
    remaining: u8,
    replies: u8,
    filter: u8,
}
impl Decoder {
    pub fn word(&mut self, w: [u8; 4], ump: bool) -> Option<Event> {
        if !ump {
            return (w[0] == w[1] >> 4 && (8..=14).contains(&w[0]) && w[2] < 128 && w[3] < 128)
                .then_some(Event(w[1], w[2], w[3]));
        }
        if self.remaining == 0 {
            self.word = w;
            self.remaining = [0, 0, 0, 1, 1, 3, 0, 0, 1, 1, 1, 2, 2, 3, 3, 3][(w[3] >> 4) as usize];
            return (w[3] == 0x20 && (8..=14).contains(&(w[2] >> 4)) && w[1] < 128 && w[0] < 128)
                .then_some(Event(w[2], w[1], w[0]));
        }
        self.remaining -= 1;
        if self.word[3] == 0xf0 {
            if self.remaining == 2 {
                self.filter = w[0];
            }
            if self.remaining == 0 {
                let f = self.filter;
                match self.word[2] {
                    0 => {
                        self.replies |= f & 7;
                        if f & 8 != 0 {
                            self.replies |= 24;
                        }
                        if f & 16 != 0 {
                            self.replies |= 32;
                        }
                    }
                    5 => self.replies |= 32,
                    16 if matches!(self.word[1], 0 | 127) => {
                        self.replies |= (self.word[0] & 3) << 6
                    }
                    _ => {}
                }
            }
            return None;
        }
        let [_, n, s, mt] = self.word;
        if mt != 0x40 || n > 127 {
            return None;
        }
        let v = w[3] >> 1;
        match s >> 4 {
            9 => Some(Event(s, n, v.max(1))),
            8 | 11 => Some(Event(s, n, v)),
            12 => Some(Event(s, w[3] & 127, 0)),
            14 => {
                let b = u32::from_le_bytes(w) >> 18;
                Some(Event(s, (b & 127) as u8, (b >> 7) as u8))
            }
            _ => None,
        }
    }
}

// UMP 1.1 stream requests are four words and may span USB transactions. Keep a bit
// per reply so repeated host queries cannot grow an unbounded ISR queue.
impl Decoder {
    pub fn notification(&self) -> Option<(u8, [u8; 16])> {
        if self.replies == 0 {
            return None;
        }
        let id = self.replies.trailing_zeros() as u8;
        let mut b = [0; 16];
        b[0] = 0xf0;
        match id {
            0 => {
                b[1] = 1;
                b[2] = 1;
                b[3] = 1;
                b[4] = 0x81;
                b[6] = 2;
            } // one static block, MIDI 2 only
            1 => {
                b[1] = 2;
                b[5] = 0x7d;
                b[8] = 2;
                b[10] = 1;
                b[15] = 1;
            } // noncommercial development identity
            2 => {
                b[1] = 3;
                b[2..].copy_from_slice(b"Keyboard KB V2");
            }
            3 | 4 => {
                #[cfg(target_os = "none")]
                let unique = stm32h7xx_hal::signature::Uid::read();
                #[cfg(not(target_os = "none"))]
                let unique = &[0x5a_u8; 12];
                b[0] = if id == 3 { 0xf4 } else { 0xfc };
                b[1] = 4;
                for (i, &n) in unique.iter().enumerate() {
                    if (id == 3) == (i < 7) {
                        let k = 2 + 2 * (i % 7);
                        b[k] = b"0123456789ABCDEF"[(n >> 4) as usize];
                        b[k + 1] = b"0123456789ABCDEF"[(n & 15) as usize];
                    }
                }
            }
            5 => {
                b[1] = 6;
                b[2] = 2;
            } // current protocol, no JR timestamps
            6 => {
                b[1] = 0x11;
                b[2] = 0x80;
                b[3] = 3;
                b[5] = 1;
            } // active, bidirectional, group zero
            7 => {
                b[1] = 0x12;
                b[3..12].copy_from_slice(b"Keys + FX");
            }
            _ => unreachable!(),
        }
        for part in b.chunks_exact_mut(4) {
            part.reverse();
        }
        Some((id, b))
    }
    pub fn sent(&mut self, id: u8) {
        self.replies &= !(1 << id);
    }
}
