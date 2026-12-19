//! Voice state belongs only to the audio interrupt. Each input has a distinct note lifetime.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Event(pub u8, pub u8, pub u8);
pub const PANEL: u8 = 0;
pub const DIN: u8 = 1;
#[allow(dead_code)]
pub const USB: u8 = 2;

#[derive(Default)]
pub struct Parser {
    status: u8,
    first: Option<u8>,
}
impl Parser {
    pub fn feed(&mut self, b: u8) -> Option<Event> {
        match b {
            0xff => {
                *self = Self::default();
                Some(Event(b, 0, 0))
            }
            0xf8..=0xfe => None,
            0x80..=0xf7 => {
                self.status = if b < 0xf0 { b } else { 0 };
                self.first = None;
                None
            }
            _ if self.status == 0 => None,
            _ if matches!(self.status >> 4, 12 | 13) => Some(Event(self.status, b, 0)),
            _ => {
                if let Some(n) = self.first.take() {
                    Some(Event(self.status, n, b))
                } else {
                    self.first = Some(b);
                    None
                }
            }
        }
    }
}
#[derive(Clone, Copy, Default)]
struct Voice {
    src: u8,
    ch: u8,
    key: u8,
    wave: u8,
    phase: u32,
    step: u32,
    level: f32,
    target: f32,
    held: bool,
}
#[derive(Clone, Copy)]
struct Channel {
    patch: u8,
    volume: f32,
    bend: f32,
    range: u8,
    rpn: [u8; 2],
    sustain: bool,
}
pub struct Engine {
    v: [Voice; 12],
    channels: [[Channel; 16]; 3],
    pub drums: u8,
}
impl Engine {
    pub fn new() -> Self {
        Self {
            v: [Voice::default(); 12],
            channels: [[Channel {
                patch: 0,
                volume: 0.8,
                bend: 1.,
                range: 2,
                rpn: [127; 2],
                sustain: false,
            }; 16]; 3],
            drums: 9,
        }
    }
    pub fn silence(&mut self) {
        self.v.fill(Voice::default());
    }
    pub fn event(&mut self, src: u8, Event(s, n, v): Event) {
        let ch = s & 15;
        if s == 255 {
            for x in &mut self.v {
                if x.src == src {
                    x.level = 0.;
                    x.target = 0.;
                }
            }
            return;
        }
        let state = &mut self.channels[src as usize][ch as usize];
        let same = |x: &Voice| x.src == src && x.ch == ch;
        match s >> 4 {
            9 if v != 0 => {
                let i = self
                    .v
                    .iter()
                    .position(|x| same(x) && x.key == n)
                    .unwrap_or_else(|| {
                        self.v
                            .iter()
                            .enumerate()
                            .min_by_key(|(_, x)| ((x.target > 0.) as u8, (x.level * 65535.) as u16))
                            .unwrap()
                            .0
                    });
                let drum = ch == if src == PANEL { self.drums } else { 9 };
                let wave = if drum {
                    if n <= 36 {
                        3
                    } else {
                        4
                    }
                } else {
                    state.patch % 3
                };
                let pitch = match wave {
                    3 => 35,
                    4 => n.saturating_add(48).min(127),
                    _ => n,
                };
                self.v[i] = Voice {
                    src,
                    ch,
                    key: n,
                    wave,
                    phase: 0,
                    step: step(pitch),
                    level: if drum { v as f32 / 127. } else { 0. },
                    target: v as f32 / 127.,
                    held: true,
                };
            }
            8 | 9 => {
                for x in self.v.iter_mut().filter(|x| same(x) && x.key == n) {
                    x.held = false;
                    if !state.sustain {
                        x.target = 0.;
                    }
                }
            }
            11 => match n {
                7 => state.volume = v as f32 / 127.,
                64 => {
                    state.sustain = v >= 64;
                    if !state.sustain {
                        for x in self.v.iter_mut().filter(|x| same(x) && !x.held) {
                            x.target = 0.;
                        }
                    }
                }
                100 => state.rpn[1] = v,
                101 => state.rpn[0] = v,
                6 if state.rpn == [0, 0] => state.range = v.min(24),
                120 | 123 => {
                    state.sustain = false;
                    for x in self.v.iter_mut().filter(|x| same(x)) {
                        *x = Voice::default();
                    }
                }
                _ => {}
            },
            12 => state.patch = n,
            14 => {
                let ratio = ((n as i32 + 128 * v as i32) - 8192) as f32 / 8192.;
                let t = ratio * state.range as f32 * 0.057762265;
                state.bend = 1. + t * (1. + t * (0.5 + t * (1. / 6. + t * (1. / 24. + t / 120.))));
            }
            _ => {}
        }
    }
    // Hold pitch for one DMA block and interpolate the envelope across it.
    // 12 * 127 * 65536 < 2^31, including a full-velocity unison.
    pub fn render(&mut self, buf: &mut [i32; 128]) {
        buf.fill(0);
        for x in &mut self.v {
            if x.level == 0. && x.target == 0. {
                continue;
            }
            let c = &self.channels[x.src as usize][x.ch as usize];
            let advance = (x.step as f32 * c.bend) as u32;
            let mut phase = x.phase;
            let mut gain = (x.level * c.volume * 65536.) as i32;
            x.level += (x.target - x.level) * if x.target > 0. { 0.85 } else { 0.5 };
            if x.wave >= 3 {
                x.target *= if x.wave == 3 { 0.91 } else { 0.79 };
            }
            let delta = ((x.level * c.volume * 65536.) as i32 - gain) / 128;
            let data = &WAVES[x.wave as usize];
            for a in buf.iter_mut() {
                phase = phase.wrapping_add(advance);
                gain += delta;
                *a += data[(phase >> 24) as usize] as i32 * gain;
            }
            x.phase = phase;
            if x.target < 0.0002 && x.level < 0.0002 {
                *x = Voice::default();
            }
        }
    }
}
pub fn mix(sample: i32, l: f32, r: f32) -> (f32, f32) {
    let mono = sample as f32 * (0.125 / (128. * 65536.));
    let channel = |a: f32| (mono + 0.35 * a).clamp(-0.40, 0.40);
    (channel(l), channel(r))
}
const WAVES: [[i8; 256]; 5] = {
    let mut waves = [[0i8; 256]; 5];
    let mut rng = 0x12345678u32;
    let mut i = 0;
    while i < 256 {
        let p = i as i32 - 128;
        waves[0][i] = (127 - 2 * if p < 0 { -p - 1 } else { p }) as i8;
        waves[1][i] = if p < 0 { -88 } else { 88 };
        waves[2][i] = p as i8;
        waves[3][i] = waves[0][i];
        rng ^= rng << 13;
        rng ^= rng >> 17;
        rng ^= rng << 5;
        waves[4][i] = (rng >> 24) as i8;
        i += 1;
    }
    waves
};
// MIDI 60..71 phase increments for 48,014.312 frames/s.
fn step(key: u8) -> u32 {
    let base = [
        261.62557, 277.18262, 293.66477, 311.12698, 329.62756, 349.22824, 369.99442, 391.99544,
        415.3047, 440., 466.16376, 493.8833,
    ];
    let middle = (base[(key % 12) as usize] * (4294967296.0f32 / 48014.312)) as u32;
    (((middle as u64) << (key / 12)) >> 5) as u32
}
