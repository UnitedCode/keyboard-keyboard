use crate::constants::{MUX_CHANNELS, NUM_MUXES};

use libdaisy::gpio::*;
use libdaisy::hal::{
    adc::{self, Adc},
    gpio::{Analog, Output, PushPull},
    prelude::*,
    stm32,
};

pub type AdcPins = (
    Daisy15<Analog>,
    Daisy16<Analog>,
    Daisy17<Analog>,
    Daisy18<Analog>,
    Daisy19<Analog>,
);

pub type MuxRaw = [[u16; MUX_CHANNELS]; NUM_MUXES];

/// Drive the three mux select lines to address channel `ch` (0–7).
#[inline(always)]
pub fn set_mux_channel(
    ch: usize,
    s0: &mut Daisy7<Output<PushPull>>,
    s1: &mut Daisy8<Output<PushPull>>,
    s2: &mut Daisy9<Output<PushPull>>,
) {
    if ch & 0b001 != 0 {
        s0.set_high()
    } else {
        s0.set_low()
    }
    if ch & 0b010 != 0 {
        s1.set_high()
    } else {
        s1.set_low()
    }
    if ch & 0b100 != 0 {
        s2.set_high()
    } else {
        s2.set_low()
    }
}

/// Select one row on all three controller muxes.
#[inline(always)]
pub fn set_row(
    idx: u8,
    enb_a: &mut Daisy4<Output<PushPull>>,
    enb_b: &mut Daisy3<Output<PushPull>>,
    enb_c: &mut Daisy2<Output<PushPull>>,
) {
    if idx & 0b001 != 0 {
        enb_a.set_high()
    } else {
        enb_a.set_low()
    }
    if idx & 0b010 != 0 {
        enb_b.set_high()
    } else {
        enb_b.set_low()
    }
    if idx & 0b100 != 0 {
        enb_c.set_high()
    } else {
        enb_c.set_low()
    }
}

/// Visit all 40 addresses in the same order for boot and normal scanning.
pub fn scan(
    adc: &mut Adc<stm32::ADC1, adc::Enabled>,
    pins: &mut AdcPins,
    select: (
        &mut Daisy7<Output<PushPull>>,
        &mut Daisy8<Output<PushPull>>,
        &mut Daisy9<Output<PushPull>>,
    ),
    row: (
        &mut Daisy4<Output<PushPull>>,
        &mut Daisy3<Output<PushPull>>,
        &mut Daisy2<Output<PushPull>>,
    ),
    raw: &mut MuxRaw,
    pots: &mut [[u16; 8]; 2],
) {
    for ch in 0..8 {
        set_mux_channel(ch, select.0, select.1, select.2);
        for r in 0..5 {
            set_row(r as u8, row.0, row.1, row.2);
            cortex_m::asm::delay(480 * crate::constants::SETTLE_US);
            raw[3 * r][ch] = adc.read(&mut pins.0).unwrap_or(0u32) as u16;
            raw[3 * r + 1][ch] = adc.read(&mut pins.1).unwrap_or(0u32) as u16;
            raw[3 * r + 2][ch] = adc.read(&mut pins.2).unwrap_or(0u32) as u16;
            if r == 0 {
                pots[0][ch] = adc.read(&mut pins.3).unwrap_or(0u32) as u16;
                pots[1][ch] = adc.read(&mut pins.4).unwrap_or(0u32) as u16;
            }
        }
    }
}

/// Pulse SCL 9× as GPIO then send a STOP condition to release any I2C device
/// holding SDA low after a reset. Call this before handing the pins to the I2C
/// peripheral.
pub fn i2c_bus_recovery(scl: &mut Daisy11<Output<PushPull>>, sda: &mut Daisy12<Output<PushPull>>) {
    scl.set_high();
    sda.set_high();
    cortex_m::asm::delay(480 * 10);
    for _ in 0..9 {
        scl.set_low();
        cortex_m::asm::delay(480 * 5);
        scl.set_high();
        cortex_m::asm::delay(480 * 5);
    }
    // STOP condition: SDA rises while SCL is high
    scl.set_low();
    cortex_m::asm::delay(480 * 5);
    sda.set_low();
    cortex_m::asm::delay(480 * 5);
    scl.set_high();
    cortex_m::asm::delay(480 * 5);
    sda.set_high();
    cortex_m::asm::delay(480 * 10);
}
