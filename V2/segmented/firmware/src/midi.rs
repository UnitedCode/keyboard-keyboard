use crate::engine::{Event, PANEL};
use core::cell::RefCell;
use cortex_m::interrupt::{free, Mutex};
use heapless::Deque;
use stm32h7xx_hal::{nb, prelude::*, serial::Tx, stm32};
type Pipe<T> = Mutex<RefCell<Deque<T, 128>>>;
static INPUT: Pipe<(u8, Event)> = Mutex::new(RefCell::new(Deque::new()));
#[cfg(feature = "usb")]
pub static OUTPUT: Pipe<Event> = Mutex::new(RefCell::new(Deque::new()));
pub static FAULT: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);
pub fn receive(src: u8, e: Event) {
    free(|cs| {
        let mut q = INPUT.borrow(cs).borrow_mut();
        if q.push_back((src, e)).is_err() {
            q.clear();
            for id in 0..3 {
                let _ = q.push_back((id, Event(255, 0, 0)));
            }
        }
    })
}
pub fn next() -> Option<(u8, Event)> {
    free(|cs| INPUT.borrow(cs).borrow_mut().pop_front())
}
pub struct MidiSender {
    tx: Tx<stm32::USART1>,
    channel: u8,
}
impl MidiSender {
    pub fn new(tx: Tx<stm32::USART1>, channel: u8) -> Self {
        Self { tx, channel }
    }
    pub fn set_channel(&mut self, ch: u8) {
        self.channel = ch & 15
    }
    fn send(&mut self, cmd: u8, n: u8, v: u8) {
        let s = cmd | self.channel;
        let e = Event(s, n & 127, v & 127);
        receive(PANEL, e);
        #[cfg(feature = "usb")]
        free(|cs| {
            let mut q = OUTPUT.borrow(cs).borrow_mut();
            if q.push_back(e).is_err() {
                q.clear();
                for ch in 0..16 {
                    let _ = q.push_back(Event(0xb0 | ch, 123, 0));
                }
            }
        });
        for &b in &[s, n & 127, v & 127][..if cmd == 0xc0 { 2 } else { 3 }] {
            nb::block!(self.tx.write(b)).ok();
        }
    }
    pub fn note_on(&mut self, n: u8, v: u8) {
        self.send(0x90, n, v)
    }
    pub fn note_off(&mut self, n: u8, v: u8) {
        self.send(0x80, n, v)
    }
    pub fn control_change(&mut self, n: u8, v: u8) {
        self.send(0xb0, n, v)
    }
    pub fn program_change(&mut self, n: u8) {
        self.send(0xc0, n, 0)
    }
    pub fn all_notes_off(&mut self) {
        self.control_change(123, 0)
    }
    pub fn pitch_bend(&mut self, v: u16) {
        self.send(0xe0, v as u8, (v >> 7) as u8)
    }
    pub fn set_pitch_bend_range(&mut self, n: u8) {
        for (cc, v) in [(101, 0), (100, 0), (6, n), (38, 0), (101, 127), (100, 127)] {
            self.control_change(cc, v)
        }
    }
}
#[cfg(feature = "usb")]
pub fn output() -> Option<Event> {
    free(|cs| OUTPUT.borrow(cs).borrow_mut().pop_front())
}
#[cfg(feature = "usb")]
pub fn clear_output() {
    free(|cs| OUTPUT.borrow(cs).borrow_mut().clear())
}
