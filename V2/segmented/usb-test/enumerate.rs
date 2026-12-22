//! Run real class descriptors, control requests and bulk I/O with a local USB bus.
#[path = "../firmware/src/engine.rs"]
#[allow(dead_code)]
mod engine;
#[path = "../firmware/src/usb.rs"]
mod usb;
#[path = "../firmware/src/wire.rs"]
mod wire;
use engine::{Event, USB};
use std::sync::Mutex;
use usb_device::{UsbDirection, bus::PollResult, class_prelude::*};
mod midi {
    use super::*;
    pub static IN: Mutex<Vec<Event>> = Mutex::new(Vec::new());
    pub static OUT: Mutex<Option<Event>> = Mutex::new(None);
    pub fn receive(src: u8, e: Event) {
        assert_eq!(src, USB);
        IN.lock().unwrap().push(e)
    }
    pub fn output() -> Option<Event> {
        OUT.lock().unwrap().take()
    }
    pub fn clear_output() {
        output();
    }
}
#[derive(Default)]
pub struct Bus {
    event: Mutex<Option<PollResult>>,
    req: Mutex<Vec<u8>>,
    response: Mutex<Vec<u8>>,
}
impl UsbBus for Bus {
    fn alloc_ep(
        &mut self,
        d: UsbDirection,
        addr: Option<EndpointAddress>,
        _: EndpointType,
        _: u16,
        _: u8,
    ) -> usb_device::Result<EndpointAddress> {
        Ok(addr.unwrap_or(EndpointAddress::from_parts(1, d)))
    }
    fn enable(&mut self) {}
    fn reset(&self) {}
    fn set_device_address(&self, _: u8) {}
    fn write(&self, addr: EndpointAddress, b: &[u8]) -> usb_device::Result<usize> {
        self.response.lock().unwrap().extend(b);
        *self.event.lock().unwrap() = Some(PollResult::Data {
            ep_out: 0,
            ep_setup: 0,
            ep_in_complete: 1 << addr.index(),
        });
        Ok(b.len())
    }
    fn read(&self, _: EndpointAddress, out: &mut [u8]) -> usb_device::Result<usize> {
        let mut data = self.req.lock().unwrap();
        out[..data.len()].copy_from_slice(&data);
        let n = data.len();
        data.clear();
        Ok(n)
    }
    fn is_stalled(&self, _: EndpointAddress) -> bool {
        false
    }
    fn set_stalled(&self, addr: EndpointAddress, s: bool) {
        assert!(!s, "stall on {addr:?}")
    }
    fn suspend(&self) {}
    fn resume(&self) {}
    fn poll(&self) -> PollResult {
        self.event
            .lock()
            .unwrap()
            .take()
            .unwrap_or(PollResult::None)
    }
}
fn exchange(link: &mut usb::Link, setup: bool, data: &[u8]) -> Vec<u8> {
    let bus = link.0.bus();
    *bus.req.lock().unwrap() = data.to_vec();
    *bus.event.lock().unwrap() = Some(PollResult::Data {
        ep_out: if setup { 0 } else { 2 },
        ep_in_complete: 0,
        ep_setup: if setup { 1 } else { 0 },
    });
    for _ in 0..40 {
        usb::service(link);
        if link.0.bus().event.lock().unwrap().is_none() {
            break;
        }
    }
    std::mem::take(&mut *link.0.bus().response.lock().unwrap())
}
#[test]
fn enumerate_and_play() {
    let _guard = SERIAL.lock().unwrap();
    let mut link = usb::connect(Box::leak(Box::new(UsbBusAllocator::new(Bus::default()))));
    *link.0.bus().event.lock().unwrap() = Some(PollResult::Reset);
    usb::service(&mut link);
    let cfg = exchange(&mut link, true, &[128, 6, 0, 2, 0, 0, 255, 0]);
    assert_eq!(cfg.len(), u16::from_le_bytes([cfg[2], cfg[3]]) as usize);
    assert_eq!(cfg[4], 2);
    assert_eq!(cfg[8], 250); // USB 2 descriptor ceiling. Hardware gates on Type-C CC.
    assert_eq!(cfg[7] & 64, 0);
    let mut d = cfg.as_slice();
    let mut interfaces = vec![];
    let mut endpoints = vec![];
    while !d.is_empty() {
        let n = d[0] as usize;
        assert!(n >= 2);
        match d[1] {
            4 => interfaces.push((d[2], d[3], d[4])),
            5 => endpoints.push((n, d[2])),
            _ => {}
        }
        d = &d[n..];
    }
    assert_eq!(interfaces, [(0, 0, 0), (1, 0, 2), (1, 1, 2)]);
    assert_eq!(endpoints, [(9, 1), (9, 129), (7, 1), (7, 129)]);
    exchange(&mut link, true, &[0, 5, 2, 0, 0, 0, 0, 0]);
    exchange(&mut link, true, &[0, 9, 1, 0, 0, 0, 0, 0]);
    *midi::OUT.lock().unwrap() = Some(Event(0x90, 60, 127));
    assert_eq!(
        exchange(&mut link, false, &[9, 0x91, 69, 120]),
        [9, 0x90, 60, 127]
    );
    assert_eq!(midi::IN.lock().unwrap().pop(), Some(Event(0x91, 69, 120)));
    assert_eq!(
        exchange(&mut link, true, &[129, 6, 1, 0x26, 1, 0, 18, 0]),
        wire::GTB
    );
    exchange(&mut link, true, &[1, 11, 1, 0, 1, 0, 0, 0]);
    assert_eq!(exchange(&mut link, true, &[129, 10, 0, 0, 1, 0, 1, 0]), [1]);
    *midi::OUT.lock().unwrap() = Some(Event(0x90, 60, 127));
    assert_eq!(
        exchange(&mut link, false, &[0, 69, 0x91, 0x40, 0, 0, 0, 240]),
        [0, 60, 144, 64, 0, 0, 255, 255]
    );
    let mut s = engine::Engine::new();
    s.event(USB, midi::IN.lock().unwrap().pop().unwrap());
    let mut audio = [0; 128];
    s.render(&mut audio);
    assert!(audio.iter().any(|v| *v != 0));
    exchange(&mut link, false, &[0, 69, 0x81, 0x40, 0, 0, 0, 0]);
    s.event(USB, midi::IN.lock().unwrap().pop().unwrap());
    for _ in 0..20 {
        s.render(&mut audio)
    }
    assert_eq!(audio, [0; 128]);
}

// Send both actual UART captures through the USB class in each direction.
// This exercises message translation, not UART-to-USB forwarding in the product.
#[test]
fn replay_keyboard() {
    let _guard = SERIAL.lock().unwrap();
    for file in [include_str!("../arm.txt"), include_str!("../moving.txt")] {
        for alt in [0, 1] {
            let mut link = usb::connect(Box::leak(Box::new(UsbBusAllocator::new(Bus::default()))));
            *link.0.bus().event.lock().unwrap() = Some(PollResult::Reset);
            usb::service(&mut link);
            exchange(&mut link, true, &[0, 5, 2, 0, 0, 0, 0, 0]);
            exchange(&mut link, true, &[0, 9, 1, 0, 0, 0, 0, 0]);
            exchange(&mut link, true, &[1, 11, alt, 0, 1, 0, 0, 0]);
            let mut notes = 0;
            let mut parser = engine::Parser::default();
            let mut synth = engine::Engine::new();
            let mut block = [0i32; 128];
            let mut energy = 0u64;
            for line in file.lines() {
                let Some((_, payload)) = line.split_once(" ns   ") else {
                    continue;
                };
                let e = payload
                    .split_whitespace()
                    .find_map(|s| parser.feed(u8::from_str_radix(s, 16).unwrap()))
                    .unwrap();
                if e.0 >> 4 == 9 {
                    notes += 1
                }
                *midi::OUT.lock().unwrap() = Some(e);
                usb::service(&mut link);
                let pkt = std::mem::take(&mut *link.0.bus().response.lock().unwrap());
                assert_eq!(pkt.len(), if alt == 1 { 8 } else { 4 });
                exchange(&mut link, false, &pkt);
                let got = midi::IN.lock().unwrap().pop().unwrap();
                assert_eq!(got, e);
                synth.event(USB, got);
                synth.render(&mut block);
                energy += block.iter().map(|a| a.unsigned_abs() as u64).sum::<u64>();
            }
            assert_eq!(notes, 90);
            assert!(energy > 0);
            for _ in 0..20 {
                synth.render(&mut block)
            }
            assert_eq!(block, [0; 128]);
        }
    }
}
static SERIAL: Mutex<()> = Mutex::new(());

#[test]
fn discovery() {
    let _guard = SERIAL.lock().unwrap();
    let mut link = usb::connect(Box::leak(Box::new(UsbBusAllocator::new(Bus::default()))));
    *link.0.bus().event.lock().unwrap() = Some(PollResult::Reset);
    usb::service(&mut link);
    exchange(&mut link, true, &[0, 5, 2, 0, 0, 0, 0, 0]);
    exchange(&mut link, true, &[0, 9, 1, 0, 0, 0, 0, 0]);
    exchange(&mut link, true, &[1, 11, 1, 0, 1, 0, 0, 0]);
    assert!(exchange(&mut link, false, &[1, 1, 0, 240, 31, 0, 0, 0]).is_empty());
    let pkt = exchange(&mut link, false, &[0; 8]);
    assert_eq!(pkt.len(), 96);
    assert_eq!(&pkt[..8], &[1, 1, 1, 240, 0, 2, 0, 129]);
    assert_eq!(
        pkt.chunks_exact(16).map(|p| p[2]).collect::<Vec<_>>(),
        [1, 2, 3, 4, 4, 6]
    );
    assert_eq!([pkt[51], pkt[67]], [0xf4, 0xfc]);
    let fb = exchange(
        &mut link,
        false,
        &[3, 127, 16, 240, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    );
    assert_eq!(fb.len(), 32);
    assert_eq!(&fb[..8], &[3, 128, 17, 240, 0, 0, 1, 0]);
    assert_eq!(fb[18], 0x12);
    assert!(
        exchange(
            &mut link,
            false,
            &[3, 1, 16, 240, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]
        )
        .is_empty()
    );
    let cfg = exchange(
        &mut link,
        false,
        &[0, 2, 5, 240, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    );
    assert_eq!(&cfg[..4], &[0, 2, 6, 240]);
}

#[path = "../rear/input.rs"]
mod input;
#[path = "../pack.rs"]
mod pack;
#[path = "../power.rs"]
mod power;

// Combine time-stamped panel traffic, simultaneous USB and DIN notes, AUX,
// measured strobes with assumed 15 ms pulses and accessory. No STM32 USB timing model.
#[test]
fn concurrent_inputs_under_load() {
    play_assembly(false);
}
#[test]
fn concurrent_fan_under_load() {
    play_assembly(true);
}
fn play_assembly(fan: bool) {
    let _guard = SERIAL.lock().unwrap();
    let mut link = usb::connect(Box::leak(Box::new(UsbBusAllocator::new(Bus::default()))));
    *link.0.bus().event.lock().unwrap() = Some(PollResult::Reset);
    usb::service(&mut link);
    exchange(&mut link, true, &[0, 5, 2, 0, 0, 0, 0, 0]);
    exchange(&mut link, true, &[0, 9, 1, 0, 0, 0, 0, 0]);
    exchange(&mut link, true, &[1, 11, 1, 0, 1, 0, 0, 0]);
    midi::IN.lock().unwrap().clear();
    let mut stream = include_str!("../arm.txt")
        .lines()
        .filter_map(|line| {
            let (t, packet) = line.split_once(" ns   ")?;
            let mut p = engine::Parser::default();
            let e = packet
                .split_whitespace()
                .find_map(|v| p.feed(u8::from_str_radix(v, 16).unwrap()))
                .unwrap();
            Some((t.parse::<u64>().unwrap(), e))
        })
        .peekable();
    let mut synth = engine::Engine::new();
    let mut din = engine::Parser::default();
    let mut panel = 0;
    let mut sounded = 0;
    let mut hottest = 0f64;
    let mut worst = 6f64;
    let mut block = [0; 128];
    let mut output = Vec::new();
    for b in 0..300 {
        // Hold both external notes across all nine ten-key groups.
        if b == 68 || b == 188 {
            let on = b == 68;
            let status = if on { 0x90 } else { 0x80 };
            let velocity = if on { 110 } else { 0 };
            let e = Event(status | 3, 67, velocity);
            let (packet, n) = wire::encode(e, true);
            exchange(&mut link, false, &packet[..n]);
            let got = midi::IN.lock().unwrap().pop().unwrap();
            assert_eq!(got, e);
            synth.event(USB, got);
            for byte in [status | 4, 43, velocity] {
                if let Some(note) = din.feed(byte) {
                    synth.event(engine::DIN, note);
                }
            }
        }
        let ns = b as u64 * 128 * 1_000_000_000 / 48014;
        while stream.peek().is_some_and(|(time, _)| *time <= ns) {
            let (_, e) = stream.next().unwrap();
            if e.0 >> 4 == 9 {
                panel += 1;
            }
            synth.event(engine::PANEL, e);
            *midi::OUT.lock().unwrap() = Some(e);
            usb::service(&mut link);
            let got = std::mem::take(&mut *link.0.bus().response.lock().unwrap());
            assert_eq!(got, wire::encode(e, true).0);
        }
        synth.render(&mut block);
        if (75..165).contains(&b) && block.iter().any(|v| *v != 0) {
            sounded += 1;
        }
        for (i, v) in block.iter().enumerate() {
            let t = (b * 128 + i) as f32 / 48014.;
            let aux = if b < 245 {
                0.25 * (std::f32::consts::TAU * 440. * t).sin()
            } else {
                0.
            };
            let (left, right) = engine::mix(*v, aux, aux);
            output.push(f64::from((left + right) * 0.5) * std::f64::consts::SQRT_2);
        }
    }
    assert_eq!(panel, 90);
    assert_eq!(stream.next(), None);
    assert!(sounded >= 85);
    assert_eq!(block, [0; 128]);
    let mut peak_usb = 0_f64;
    let pulses = pack::events(include_str!("../arm.txt"));
    let mut max_active = 0;
    let mut start_peak = 0_f64;
    for (i, window) in speaker::speaker(output.into_iter()).chunks(48).enumerate() {
        let t = i as u64 * 48 * 1_000_000_000 / 48014;
        let count = pack::active_mask(&pulses, t, t + 1_000_000, 15).count_ones() as usize;
        max_active = max_active.max(count);
        let watts = window.iter().sum::<f64>() / window.len() as f64;
        let h = count as f64 * pack::ACTIVE_W + (10 - count) as f64 * pack::IDLE_W;
        let point = input::solve(
            input::MIN_V,
            input::CABLE,
            4.85,
            if fan {
                // Bench stress keeps the accessory at steady fan speed.
                power::fan_branch(pack::LOGIC_A, power::UI_A, power::FAN_RUN_A, true)
            } else {
                power::play_branch(watts, pack::LOGIC_A)
            },
            h,
            input::ETA_MIN,
        )
        .unwrap();
        assert!(point.passes());
        peak_usb = peak_usb.max(point.source);
        if fan {
            // Slide the spin-up window over every recorded haptic combination.
            let starting = input::solve(
                input::MIN_V,
                input::CABLE,
                4.85,
                power::fan_branch(pack::LOGIC_A, power::UI_A, power::FAN_START_A, false),
                h,
                0.83,
            )
            .unwrap();
            assert!(starting.passes() && starting.seed >= input::SEED_PLAY_MIN);
            start_peak = start_peak.max(starting.source);
        }
        hottest = hottest.max(watts);
        worst = worst.min(point.j8);
    }
    assert!(hottest > 0.005 && hottest <= 0.10 && worst >= 5.);
    assert_eq!(max_active, 10);
    if fan {
        println!(
            "USB + DIN + AUX + {panel} panel notes, line mix active, J10 open, fan + accessory {peak_usb:.4} A, spin-up without accessory {start_peak:.4} A"
        );
        return;
    }
    println!(
        "USB + DIN + AUX + {panel} panel notes, zone replay and accessory, {hottest:.5} W peak, {worst:.4} V minimum J8, USB-C timed ten-zone peak {peak_usb:.4} A"
    );
}
#[path = "../speaker.rs"]
mod speaker;
