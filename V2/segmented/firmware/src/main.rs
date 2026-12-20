//! Segmented Keyboard Keyboard V2. Five strips with three analog returns per strip.
#![no_main]
#![no_std]

use panic_rtt_target as _;

mod calibration;
#[cfg(feature = "haptic")]
mod clunk;
mod constants;
mod corner;
#[path = "../../../../keyboard_keyboard/code/src/display/mod.rs"]
mod display;
mod engine;
mod hardware;
mod midi;
#[path = "../../../../keyboard_keyboard/code/src/settings.rs"]
mod settings;
#[path = "../../../../keyboard_keyboard/code/src/switch.rs"]
mod switch;
mod types;
#[cfg(feature = "usb")]
mod usb;
mod zones;
#[cfg(not(feature = "usb"))]
mod usb {
    pub type Link = ();
    pub fn service(_: &mut Link) {}
}
#[path = "../../../../keyboard_keyboard/code/src/velocity.rs"]
mod velocity;
#[cfg(feature = "usb")]
mod wire;

#[rtic::app(
    device = stm32h7xx_hal::stm32,
    peripherals = true,
    dispatchers = [DMA1_STR2, DMA1_STR3, DMA1_STR4, DMA1_STR5, DMA1_STR6]
)]
mod app {
    use crate::constants::*;
    use crate::hardware::{i2c_bus_recovery, scan, set_mux_channel, AdcPins, MuxRaw};
    use crate::midi::MidiSender;
    use crate::settings::{Settings, NUM_SETTINGS_ITEMS};
    use crate::switch::{ChannelFilter, SwitchEvent, SwitchState};
    use crate::types::{DisplayState, LastEvent, LcdDisplay};

    use libdaisy::gpio::*;
    use libdaisy::logger;
    use libdaisy::{audio, system};
    use stm32h7xx_hal::time::MilliSeconds;

    use libdaisy::hal::{
        adc::{self, Adc, AdcSampleTime, Resolution},
        gpio::{Output, PushPull},
        prelude::*,
        serial::{config::Config as SerialConfig, Rx, SerialExt},
        stm32,
        time::U32Ext,
        timer,
    };
    use log::{info, warn};

    use fugit::RateExtU32;
    use ssd1306::{prelude::*, I2CDisplayInterface, Ssd1306};
    use stm32h7xx_hal::i2c::I2cExt;

    const ADC_SAMPLE_TIME: AdcSampleTime = AdcSampleTime::T_1;
    const ADC_RESOLUTION: Resolution = Resolution::TwelveBit;

    // ── Shared resources ──────────────────────────────────────────────────────
    #[shared]
    struct Shared {
        tick_ms: u32,
        switch_states: [SwitchState; NUM_SWITCHES],
        baselines: [u16; NUM_SWITCHES],
        event_queue: heapless::spsc::Queue<(usize, SwitchEvent), EVENT_QUEUE_CAPACITY>,
        flush_pending: bool,
        midi_tx_flag: bool,
        display_state: DisplayState,
        splash_done: bool,
        settings: Settings,
        settings_active: bool,
        settings_selected: usize,
        recalibrate_pending: bool,
    }

    // ── Local resources ───────────────────────────────────────────────────────
    #[local]
    struct Local {
        audio: audio::Audio,
        usb_link: crate::usb::Link,
        adc: Adc<stm32::ADC1, adc::Enabled>,
        adc_pins: AdcPins,
        enb_a: Daisy4<Output<PushPull>>, // ROW0 (ENB_A)
        enb_b: Daisy3<Output<PushPull>>, // ROW1 (ENB_B)
        enb_c: Daisy2<Output<PushPull>>, // ROW2 (ENB_C)
        trigger: Daisy10<Output<PushPull>>,
        rows_ready: bool,
        zone_lockout: [u8; 10],
        corner: crate::corner::Encoder,
        rail_fault: bool,
        pot_last_cc: [u8; NUM_POTS],
        s0: Daisy7<Output<PushPull>>,   // MUX_SELECT_0
        s1: Daisy8<Output<PushPull>>,   // MUX_SELECT_1
        s2: Daisy9<Output<PushPull>>,   // MUX_SELECT_2
        led1: Daisy6<Output<PushPull>>, // active-low — MIDI TX flash
        led2: Daisy5<Output<PushPull>>, // active-low — MIDI RX flash
        led3: Daisy1<Output<PushPull>>, // active-low — heartbeat
        timer2: timer::Timer<stm32::TIM2>,
        mux_raw: MuxRaw,
        midi_sender: MidiSender,
        midi_rx: Rx<stm32::USART1>,
        parser: crate::engine::Parser,
        synth: crate::engine::Engine,
        filters: [ChannelFilter; NUM_SWITCHES],
        velocity_filters: [ChannelFilter<VELOCITY_FILTER_SIZE>; NUM_SWITCHES],
        dynamic_baselines: [u16; NUM_SWITCHES],
        last_pitch_bend: u16,
        last_vibrato_cc: u8,
        led1_off_at: u32,
        led2_off_at: u32,
        display: Option<LcdDisplay>,
    }

    // ── init ──────────────────────────────────────────────────────────────────
    #[init]
    fn init(ctx: init::Context) -> (Shared, Local, init::Monotonics) {
        logger::init();

        let mut core = ctx.core;
        let device = ctx.device;

        #[allow(unused_mut)]
        let mut ccdr = system::System::init_clocks(device.PWR, device.RCC, &device.SYSCFG);
        #[cfg(feature = "usb")]
        ccdr.peripheral
            .kernel_usb_clk_mux(stm32h7xx_hal::rcc::rec::UsbClkSel::Hsi48);
        let mut system = libdaisy::system_init!(core, device, ccdr, BLOCK_SIZE);
        #[cfg(not(feature = "usb"))]
        let usb_link = ();
        #[cfg(feature = "usb")]
        let usb_link = {
            crate::usb::init(stm32h7xx_hal::usb_hs::USB1::new(
                device.OTG1_HS_GLOBAL,
                device.OTG1_HS_DEVICE,
                device.OTG1_HS_PWRCLK,
                system.gpio.daisy29.take().unwrap().into_alternate::<12>(),
                system.gpio.daisy30.take().unwrap().into_alternate::<12>(),
                ccdr.peripheral.USB1OTG,
                &ccdr.clocks,
            ))
        };

        let mut s0 = system
            .gpio
            .daisy7
            .take()
            .expect("daisy7")
            .into_push_pull_output();
        let mut s1 = system
            .gpio
            .daisy8
            .take()
            .expect("daisy8")
            .into_push_pull_output();
        let mut s2 = system
            .gpio
            .daisy9
            .take()
            .expect("daisy9")
            .into_push_pull_output();

        let mut adc_pins = (
            system.gpio.daisy15.take().expect("daisy15").into_analog(),
            system.gpio.daisy16.take().expect("daisy16").into_analog(),
            system.gpio.daisy17.take().expect("daisy17").into_analog(),
            system.gpio.daisy18.take().expect("daisy18").into_analog(),
            system.gpio.daisy19.take().expect("daisy19").into_analog(),
        );

        let mut enb_a = system
            .gpio
            .daisy4
            .take()
            .expect("daisy4")
            .into_push_pull_output();
        let mut enb_b = system
            .gpio
            .daisy3
            .take()
            .expect("daisy3")
            .into_push_pull_output();
        let mut enb_c = system
            .gpio
            .daisy2
            .take()
            .expect("daisy2")
            .into_push_pull_output();
        let mut trigger = system
            .gpio
            .daisy10
            .take()
            .expect("daisy10")
            .into_push_pull_output();
        trigger.set_low();
        enb_a.set_low();
        enb_b.set_low();
        enb_c.set_low();

        let mut adc = system.adc1.enable();
        adc.set_resolution(ADC_RESOLUTION);
        adc.set_sample_time(ADC_SAMPLE_TIME);

        cortex_m::asm::delay(480 * 50_000);

        // ── Boot calibration ──────────────────────────────────────────────────
        let mut history = [[0u16; CALIBRATION_SAMPLES]; NUM_SWITCHES];

        let mut rail_fault = false;
        let mut frame = [[0; 8]; NUM_MUXES];
        for sample in 0..CALIBRATION_SAMPLES {
            let mut pots = [[0; 8]; 2];
            scan(
                &mut adc,
                &mut adc_pins,
                (&mut s0, &mut s1, &mut s2),
                (&mut enb_a, &mut enb_b, &mut enb_c),
                &mut frame,
                &mut pots,
            );
            rail_fault |= !crate::corner::rails_valid(pots[1][3], frame[0][7]);
            for (i, &(m, s)) in SWITCH_MAP.iter().enumerate() {
                history[i][sample] = frame[m as usize][s as usize];
            }
        }
        let mut baselines = [0u16; NUM_SWITCHES];
        let mut filters = [ChannelFilter::new(); NUM_SWITCHES];
        let mut velocity_filters = [ChannelFilter::new(); NUM_SWITCHES];
        for (switch_idx, &(mux, ch)) in SWITCH_MAP.iter().enumerate() {
            let avg = crate::calibration::resting(&mut history[switch_idx]);
            baselines[switch_idx] = avg;
            filters[switch_idx].prime(avg);
            velocity_filters[switch_idx].prime(avg);
            if DIAG_LOGGING {
                info!(
                    "baseline switch={} mux={} ch={} val={}",
                    switch_idx, mux, ch, avg
                );
            }
        }

        // ── MIDI UART ─────────────────────────────────────────────────────────
        let midi_tx_pin = system
            .gpio
            .daisy13
            .take()
            .expect("daisy13")
            .into_alternate::<7>();
        let midi_rx_pin = system
            .gpio
            .daisy14
            .take()
            .expect("daisy14")
            .into_alternate::<7>();
        let midi_serial = device
            .USART1
            .serial(
                (midi_tx_pin, midi_rx_pin),
                SerialConfig {
                    baudrate: 31_250_u32.bps(),
                    ..SerialConfig::default()
                },
                ccdr.peripheral.USART1,
                &ccdr.clocks,
            )
            .unwrap();
        let (midi_tx, midi_rx) = midi_serial.split();
        let midi_sender = MidiSender::new(midi_tx, 0);

        // ── Timer2 @ 1 kHz ────────────────────────────────────────────────────
        let mut timer2 = stm32h7xx_hal::timer::TimerExt::timer(
            device.TIM2,
            MilliSeconds::from_ticks(1).into_rate(),
            ccdr.peripheral.TIM2,
            &ccdr.clocks,
        );
        timer2.listen(timer::Event::TimeOut);

        let mut led1 = system
            .gpio
            .daisy6
            .take()
            .expect("daisy6")
            .into_push_pull_output();
        let mut led2 = system
            .gpio
            .daisy5
            .take()
            .expect("daisy5")
            .into_push_pull_output();
        let mut led3 = system
            .gpio
            .daisy1
            .take()
            .expect("daisy1")
            .into_push_pull_output();
        led1.set_high();
        led2.set_high();
        led3.set_high();

        // ── I2C + SSD1306 ─────────────────────────────────────────────────────
        let mut scl = system
            .gpio
            .daisy11
            .take()
            .expect("daisy11")
            .into_push_pull_output();
        let mut sda = system
            .gpio
            .daisy12
            .take()
            .expect("daisy12")
            .into_push_pull_output();
        i2c_bus_recovery(&mut scl, &mut sda);
        let scl = scl
            .into_alternate::<4>()
            .internal_pull_up(true)
            .set_open_drain();
        let sda = sda
            .into_alternate::<4>()
            .internal_pull_up(true)
            .set_open_drain();
        #[allow(unused_mut)]
        let mut i2c = device.I2C1.i2c(
            (scl, sda),
            400_u32.kHz(),
            ccdr.peripheral.I2C1,
            &ccdr.clocks,
        );
        crate::midi::FAULT.store(rail_fault, core::sync::atomic::Ordering::Relaxed);
        #[cfg(not(feature = "haptic"))]
        let rows_ready = false;
        #[cfg(feature = "haptic")]
        let rows_ready = {
            use stm32h7xx_hal::hal::blocking::i2c::Write;
            let ok = crate::clunk::configure(|addr, data| i2c.write(addr, data).is_ok());
            if !ok {
                warn!("row haptics unavailable");
            }
            ok
        };
        let display = Some(
            Ssd1306::new(
                I2CDisplayInterface::new_custom_address(i2c, 0x3C),
                DisplaySize128x64,
                DisplayRotation::Rotate0,
            )
            .into_buffered_graphics_mode(),
        );
        display_update::spawn().ok();

        set_mux_channel(0, &mut s0, &mut s1, &mut s2);
        info!(
            "keyboard_keyboard ready: {} switches, {} muxes",
            NUM_SWITCHES, NUM_MUXES
        );

        (
            Shared {
                tick_ms: 0,
                switch_states: core::array::from_fn(|i| {
                    let mut state = SwitchState::new();
                    state.set_calibration(crate::velocity::SWITCH_CALIBRATIONS[i]);
                    state
                }),
                baselines,
                event_queue: heapless::spsc::Queue::new(),
                flush_pending: false,
                midi_tx_flag: false,
                display_state: DisplayState::new(),
                splash_done: false,
                settings: Settings::default(),
                settings_active: false,
                settings_selected: 0,
                recalibrate_pending: false,
            },
            Local {
                audio: system.audio,
                usb_link,
                adc,
                adc_pins,
                enb_a,
                enb_b,
                enb_c,
                trigger,
                rows_ready,
                zone_lockout: [0; 10],
                corner: crate::corner::Encoder::default(),
                rail_fault,
                pot_last_cc: [255u8; NUM_POTS],
                s0,
                s1,
                s2,
                led1,
                led2,
                led3,
                timer2,
                mux_raw: [[0u16; MUX_CHANNELS]; NUM_MUXES],
                midi_sender,
                midi_rx,
                parser: Default::default(),
                synth: crate::engine::Engine::new(),
                filters,
                velocity_filters,
                dynamic_baselines: baselines,
                last_pitch_bend: 0x2000,
                last_vibrato_cc: 0,
                led1_off_at: 0,
                led2_off_at: 0,
                display,
            },
            init::Monotonics(),
        )
    }

    #[idle]
    fn idle(_ctx: idle::Context) -> ! {
        loop {
            // Sleep between interrupts. TIM2, audio DMA and MIDI remain live.
            cortex_m::asm::wfi();
        }
    }

    #[task(priority=3,local=[usb_link])]
    fn usb_poll(ctx: usb_poll::Context) {
        crate::usb::service(ctx.local.usb_link);
    }
    // Priority 1 — below process_events so a slow display never blocks key events.
    // First spawn: init hardware + show splash. Subsequent spawns: redraw.
    #[task(
        local  = [display, initialized: bool = false],
        shared = [display_state, settings, settings_active, settings_selected],
        priority = 1,
        capacity = 2
    )]
    fn display_update(mut ctx: display_update::Context) {
        let Some(disp) = ctx.local.display.as_mut() else {
            return;
        };
        if !*ctx.local.initialized {
            match disp.init() {
                Ok(()) => {
                    *ctx.local.initialized = true;
                    crate::display::draw_splash(disp);
                    crate::types::footer(disp, "STANDALONE", "12 VOICES   48 kHz");
                    info!("display ok");
                }
                Err(_) => warn!("display not found"),
            }
            return;
        }

        let state = ctx.shared.display_state.lock(|s| *s);
        if state.recalibrating {
            crate::display::draw_recalibrating(disp);
            crate::types::footer(disp, "HALL SENSORS", "Release all keys");
            return;
        }

        let active = ctx.shared.settings_active.lock(|a| *a);
        if active {
            let selected = ctx.shared.settings_selected.lock(|s| *s);
            let settings = ctx.shared.settings.lock(|s| *s);
            crate::display::draw_settings(disp, selected, &settings);
            crate::types::footer(disp, "ARROWS TO EDIT", "Release to play");
        } else {
            crate::display::draw_main(disp, &state);
            let settings = ctx.shared.settings.lock(|s| *s);
            crate::types::footer(
                disp,
                ["TRIANGLE", "PULSE", "SAW"][settings.melody_program as usize % 3],
                "STEREO + AUX",
            );
        }
    }

    #[task(binds = DMA1_STR1, priority = 8, local = [audio,synth], shared = [settings])]
    fn audio_handler(mut ctx: audio_handler::Context) {
        let engine = ctx.local.synth;
        engine.drums = ctx.shared.settings.lock(|s| s.drum_channel);
        while let Some((src, event)) = crate::midi::next() {
            engine.event(src, event);
        }
        let fault = crate::midi::FAULT.load(core::sync::atomic::Ordering::Relaxed);
        if fault {
            engine.silence();
        }
        let mut buf = [0i32; 128];
        engine.render(&mut buf);
        let mut i = 0;
        ctx.local.audio.for_each(|l, r| {
            let v = buf[i];
            i += 1;
            if fault {
                (0., 0.)
            } else {
                crate::engine::mix(v, l, r)
            }
        });
    }

    // ── 1 kHz scan loop ───────────────────────────────────────────────────────
    #[task(
        binds = TIM2,
        local  = [timer2, adc, adc_pins, enb_a, enb_b, enb_c, trigger,rows_ready, zone_lockout, corner,rail_fault, pot_last_cc, s0, s1, s2, mux_raw, filters, velocity_filters, dynamic_baselines,
                  last_pitch_bend, last_vibrato_cc, led1, led2, led3, midi_rx,parser,
                  led1_off_at, led2_off_at,
                  recalibrate_show_until: u32 = 0,
                  recalibrate_flashing: bool = false],
        shared = [tick_ms, switch_states, baselines, event_queue, midi_tx_flag, splash_done,
                  settings_active, recalibrate_pending, display_state, flush_pending],
        priority = 15
    )]
    fn timer_handler(mut ctx: timer_handler::Context) {
        ctx.local.timer2.clear_irq();
        #[cfg(feature = "usb")]
        usb_poll::spawn().ok();

        let now = ctx.shared.tick_ms.lock(|t| {
            *t = t.wrapping_add(1);
            *t
        });

        if now % 2000 == 0 {
            info!("tick={}", now);
        }

        if now == SPLASH_DURATION_MS {
            ctx.shared.splash_done.lock(|d| *d = true);
            display_update::spawn().ok();
        }

        // A failed scan reference latches until a clean reboot. Do not learn new baselines.
        if *ctx.local.rail_fault {
            return;
        }
        // Anchor for drift clamping — the last boot/recalibration snapshot, never
        // touched by per-tick tracking.
        let anchor_baselines = ctx.shared.baselines.lock(|b| *b);
        let settings_active = ctx.shared.settings_active.lock(|a| *a);
        let mut pending: heapless::Vec<(usize, SwitchEvent), { MAX_SCAN_EVENTS + 2 }> =
            heapless::Vec::new();

        // ── ADC scan ──────────────────────────────────────────────────────────
        let mut pots = [[0; 8]; 2];
        scan(
            ctx.local.adc,
            ctx.local.adc_pins,
            (ctx.local.s0, ctx.local.s1, ctx.local.s2),
            (ctx.local.enb_a, ctx.local.enb_b, ctx.local.enb_c),
            ctx.local.mux_raw,
            &mut pots,
        );
        if !crate::corner::rails_valid(pots[1][3], ctx.local.mux_raw[0][7]) {
            *ctx.local.rail_fault = true;
            crate::midi::FAULT.store(true, core::sync::atomic::Ordering::Relaxed);
            ctx.local.trigger.set_low();
            // Reuse the queue-loss recovery path to flush, then release all channels.
            ctx.shared.flush_pending.lock(|flag| *flag = true);
            process_events::spawn().ok();
            return;
        }
        // ── Switch state machine ───────────────────────────────────────────────
        let mut pb_filt_down = ctx.local.dynamic_baselines[PITCH_BEND_DOWN];
        let mut pb_filt_up = ctx.local.dynamic_baselines[PITCH_BEND_UP];
        let mut vib_filt_a = ctx.local.dynamic_baselines[VIBRATO_A];
        let mut vib_filt_b = ctx.local.dynamic_baselines[VIBRATO_B];

        ctx.shared.switch_states.lock(|states| {
            for (switch_idx, &(mux, ch)) in SWITCH_MAP.iter().enumerate() {
                let raw = ctx.local.mux_raw[mux as usize][ch as usize];
                let filtered = ctx.local.filters[switch_idx].feed(raw);
                let velocity_filtered = ctx.local.velocity_filters[switch_idx].feed(raw);

                // When settings is open the four arrow keys become digital plunger switches;
                let is_analog = switch_idx == PITCH_BEND_DOWN
                    || switch_idx == PITCH_BEND_UP
                    || switch_idx == VIBRATO_A
                    || switch_idx == VIBRATO_B;

                if is_analog && !settings_active {
                    if switch_idx == PITCH_BEND_DOWN {
                        pb_filt_down = filtered;
                    } else if switch_idx == PITCH_BEND_UP {
                        pb_filt_up = filtered;
                    } else if switch_idx == VIBRATO_A {
                        vib_filt_a = filtered;
                    } else {
                        vib_filt_b = filtered;
                    }
                } else if let Some(event) = states[switch_idx].update(
                    filtered,
                    velocity_filtered,
                    ctx.local.dynamic_baselines[switch_idx],
                    now,
                    switch_idx,
                ) {
                    pending.push((switch_idx, event)).ok();
                }

                // Idle-state baseline tracking: absorb slow drift on floating /
                // unconnected inputs without ever corrupting an active-press baseline.
                let at_rest = if is_analog && !settings_active {
                    filtered.abs_diff(ctx.local.dynamic_baselines[switch_idx]) < RELEASE_DELTA
                } else {
                    states[switch_idx].is_idle()
                        && filtered.abs_diff(ctx.local.dynamic_baselines[switch_idx])
                            < RELEASE_DELTA
                };
                if at_rest {
                    let db = &mut ctx.local.dynamic_baselines[switch_idx];
                    let tracked = ((*db as u32 * (BASELINE_TRACKING_ALPHA - 1) + filtered as u32)
                        / BASELINE_TRACKING_ALPHA) as u16;
                    // Clamp to the boot/recalibration anchor so sustained crosstalk from a
                    // held chord can never drift a neighboring baseline far enough to cause
                    // a phantom trigger once the chord releases.
                    let anchor = anchor_baselines[switch_idx];
                    *db = tracked.clamp(
                        anchor.saturating_sub(BASELINE_DRIFT_MAX),
                        anchor.saturating_add(BASELINE_DRIFT_MAX),
                    );
                }
            }
        });

        // ── Pitch bend (rate-limited, only when settings is closed) ───────────
        if !settings_active && now % PITCH_BEND_INTERVAL_MS == 0 {
            let delta_down = pb_filt_down.abs_diff(ctx.local.dynamic_baselines[PITCH_BEND_DOWN]);
            let delta_up = pb_filt_up.abs_diff(ctx.local.dynamic_baselines[PITCH_BEND_UP]);
            let pb_value = if delta_down < RELEASE_DELTA && delta_up < RELEASE_DELTA {
                0x2000u16
            } else {
                let bend_down = (delta_down.min(PITCH_BEND_MAX_DELTA) as u32 * 0x2000
                    / PITCH_BEND_MAX_DELTA as u32) as u16;
                let bend_up = (delta_up.min(PITCH_BEND_MAX_DELTA) as u32 * 0x1FFF
                    / PITCH_BEND_MAX_DELTA as u32) as u16;
                (0x2000u16.saturating_sub(bend_down))
                    .saturating_add(bend_up)
                    .min(0x3FFF)
            };
            if pb_value.abs_diff(*ctx.local.last_pitch_bend) >= PITCH_BEND_HYSTERESIS {
                *ctx.local.last_pitch_bend = pb_value;
                pending
                    .push((0, SwitchEvent::PitchBend { value: pb_value }))
                    .ok();
            }
        }

        // ── DIAG logging ──────────────────────────────────────────────────────
        if DIAG_LOGGING && now % LOG_INTERVAL_MS == 0 {
            let (lk_mux, lk_ch) = SWITCH_MAP[LOG_SWITCH];
            let lk_filt = ctx.local.filters[LOG_SWITCH].last_output();
            let lk_base = ctx.local.dynamic_baselines[LOG_SWITCH];
            info!(
                "DIAG HE{} raw={} filt={} base={} delta={:+}",
                HE_NUM[LOG_SWITCH],
                ctx.local.mux_raw[lk_mux as usize][lk_ch as usize],
                lk_filt,
                lk_base,
                lk_filt as i32 - lk_base as i32,
            );
            info!(
                "X4: R1B0={} R1B1={} R1B2={} R2B0={} R2B1={}",
                ctx.local.mux_raw[0][4],
                ctx.local.mux_raw[1][4],
                ctx.local.mux_raw[2][4],
                ctx.local.mux_raw[3][4],
                ctx.local.mux_raw[4][4],
            );
        }

        // ── Vibrato → CC1 (dead zone + rate-limited, only when settings closed) ─
        if !settings_active && now % VIBRATO_INTERVAL_MS == 0 {
            let max_delta = vib_filt_a
                .abs_diff(ctx.local.dynamic_baselines[VIBRATO_A])
                .max(vib_filt_b.abs_diff(ctx.local.dynamic_baselines[VIBRATO_B]))
                .saturating_sub(VIBRATO_DEAD_ZONE);
            let cc_val =
                ((max_delta.min(VIBRATO_MAX_DELTA) as u32 * 127 / VIBRATO_MAX_DELTA as u32) as u8)
                    .min(127);
            if cc_val.abs_diff(*ctx.local.last_vibrato_cc) >= VIBRATO_HYSTERESIS {
                *ctx.local.last_vibrato_cc = cc_val;
                pending
                    .push((
                        0,
                        SwitchEvent::PotChange {
                            cc: 1,
                            value: cc_val,
                        },
                    ))
                    .ok();
            }
        }

        let (delta, pressed) = ctx.local.corner.sample(&pots[1]);
        if delta != 0 {
            let index = if delta > 0 {
                PROGRAM_NEXT
            } else {
                PROGRAM_PREVIOUS
            };
            pending
                .push((index, SwitchEvent::NoteOn { velocity: 127 }))
                .ok();
        }
        // Reuse the HE76 handler for a second, dedicated All Notes Off key.
        if pressed {
            pending
                .push((ALL_NOTES_OFF_KEY, SwitchEvent::NoteOn { velocity: 127 }))
                .ok();
        }

        // ── Pot scan (100 Hz) ─────────────────────────────────────────────────
        if now % POT_SCAN_MS == 0 {
            for (pot_idx, &(dec_idx, mux_ch, cc)) in POT_MAP.iter().enumerate() {
                let raw = u32::from(pots[(dec_idx - 4) as usize][mux_ch as usize]);
                let cc_val = (POT_ADC_MAX.saturating_sub(raw) * 127 / POT_ADC_MAX).min(127) as u8;
                if cc_val.abs_diff(ctx.local.pot_last_cc[pot_idx]) >= POT_CC_HYSTERESIS {
                    ctx.local.pot_last_cc[pot_idx] = cc_val;
                    pending
                        .push((0, SwitchEvent::PotChange { cc, value: cc_val }))
                        .ok();
                }
            }
        }

        // J11 gates the two decoder banks between scans. SEL0 selects the side.
        if *ctx.local.rows_ready {
            let mut zones = 0_u16;
            for &(i, ref e) in pending.iter() {
                if (i < VOICE_KEY_A || (DRUM_SWITCH_START..NUM_SWITCHES).contains(&i))
                    && matches!(e, SwitchEvent::NoteOn { .. })
                {
                    zones |= 1 << crate::zones::ZONE[i];
                }
            }
            // Coalesce a chord per physical actuator, independently of the opposite side.
            for (zone, remaining) in ctx.local.zone_lockout.iter_mut().enumerate() {
                *remaining = remaining.saturating_sub(1);
                if *remaining == 0 && zones & (1 << zone) != 0 {
                    *remaining = 24;
                    crate::hardware::set_mux_channel(
                        zone & 1,
                        ctx.local.s0,
                        ctx.local.s1,
                        ctx.local.s2,
                    );
                    crate::hardware::set_row(
                        (zone / 2) as u8,
                        ctx.local.enb_a,
                        ctx.local.enb_b,
                        ctx.local.enb_c,
                    );
                    cortex_m::asm::delay(480);
                    ctx.local.trigger.set_high();
                    cortex_m::asm::delay(480 * 2);
                    ctx.local.trigger.set_low();
                    cortex_m::asm::delay(480);
                }
            }
        }
        // ── LEDs ──────────────────────────────────────────────────────────────
        let tx_fired = ctx
            .shared
            .midi_tx_flag
            .lock(|f| core::mem::replace(f, false));
        if tx_fired {
            *ctx.local.led1_off_at = now.wrapping_add(50);
        }
        if now.wrapping_sub(*ctx.local.led1_off_at) > 0x8000_0000u32 {
            ctx.local.led1.set_low();
        } else {
            ctx.local.led1.set_high();
        }

        while let Ok(byte) = ctx.local.midi_rx.read() {
            if let Some(event) = ctx.local.parser.feed(byte) {
                crate::midi::receive(crate::engine::DIN, event);
            }
            *ctx.local.led2_off_at = now.wrapping_add(50);
        }
        if now.wrapping_sub(*ctx.local.led2_off_at) > 0x8000_0000u32 {
            ctx.local.led2.set_low();
        } else {
            ctx.local.led2.set_high();
        }

        if now % 1000 < 500 {
            ctx.local.led3.set_low();
        } else {
            ctx.local.led3.set_high();
        }

        // ── Snapshot recalibration ────────────────────────────────────────────
        let do_recal = ctx
            .shared
            .recalibrate_pending
            .lock(|p| core::mem::replace(p, false));
        if do_recal {
            // Keep held controls (including HE75) and notes out of the idle snapshot.

            for i in 0..NUM_SWITCHES {
                let current = ctx.local.filters[i].last_output();
                if current.abs_diff(ctx.local.dynamic_baselines[i]) >= RELEASE_DELTA {
                    continue;
                }
                ctx.local.dynamic_baselines[i] = current;
                ctx.local.filters[i].prime(current);
                ctx.local.velocity_filters[i].prime(current);
            }
            ctx.shared
                .baselines
                .lock(|b| *b = *ctx.local.dynamic_baselines);
            *ctx.local.recalibrate_show_until = now.wrapping_add(RECALIBRATE_FLASH_MS);
            *ctx.local.recalibrate_flashing = true;
            info!("recalibration done tick={}", now);
        }

        // Clear recalibrating display after timeout
        if *ctx.local.recalibrate_flashing
            && now.wrapping_sub(*ctx.local.recalibrate_show_until) < 0x8000_0000u32
        {
            *ctx.local.recalibrate_flashing = false;
            ctx.shared.display_state.lock(|s| s.recalibrating = false);
            display_update::spawn().ok();
        }

        if !pending.is_empty() {
            let mut overflow = false;
            ctx.shared.event_queue.lock(|queue| {
                for item in pending {
                    overflow |= queue.enqueue(item).is_err();
                }
            });
            if overflow {
                ctx.shared.flush_pending.lock(|flag| *flag = true);
            }
            process_events::spawn().ok();
        }
    }

    // ── MIDI output ───────────────────────────────────────────────────────────
    #[task(
        shared = [event_queue, midi_tx_flag, display_state, splash_done,
                  settings, settings_active, settings_selected, recalibrate_pending, flush_pending],
        local  = [midi_sender],
        priority = 2,
        capacity = 32
    )]
    fn process_events(mut ctx: process_events::Context) {
        // Snapshot shared settings state — write back mutations after draining the queue.
        let mut settings = ctx.shared.settings.lock(|s| *s);
        let mut active = ctx.shared.settings_active.lock(|a| *a);
        let mut selected = ctx.shared.settings_selected.lock(|s| *s);

        let was_active = active;
        let mut settings_dirty = false;
        let mut nav_dirty = false;
        let mut did_send = false;
        let mut new_display_event: Option<LastEvent> = None;
        let mut new_volume: Option<u8> = None;

        // Return an owned event before doing any UART or display work. The
        // queue's ceiling is priority 15: transmitting while holding its lock
        // masks the 1 kHz scan interrupt for the duration of a MIDI burst.
        loop {
            if ctx
                .shared
                .flush_pending
                .lock(|flag| core::mem::replace(flag, false))
            {
                // Lost releases can strand sounding notes. Discard the stale
                // ordered stream and recover at the receiver, outside the lock.
                ctx.shared
                    .event_queue
                    .lock(|queue| while queue.dequeue().is_some() {});
                warn!("Queue or rail fault, clearing pending events and sounding notes");
                for channel in 0..16 {
                    ctx.local.midi_sender.set_channel(channel);
                    ctx.local.midi_sender.all_notes_off();
                }
                active = false;
                nav_dirty = true;
                new_display_event = Some(LastEvent::Clear);
                did_send = true;
                continue;
            }
            let Some((switch_idx, event)) = ctx.shared.event_queue.lock(|queue| queue.dequeue())
            else {
                break;
            };
            // ── Settings open / close (hold HE74) ────────────────────────
            if switch_idx == SETTINGS_OPEN {
                match event {
                    SwitchEvent::NoteOn { .. } => {
                        active = true;
                        nav_dirty = true;
                    }
                    SwitchEvent::NoteOff => {
                        active = false;
                        nav_dirty = true;
                    }
                    _ => {}
                }
                continue;
            }

            // ── HE71–73: voice select → Program Change on melody channel ──
            if matches!(
                switch_idx,
                VOICE_KEY_A | VOICE_KEY_B | VOICE_KEY_C | PROGRAM_PREVIOUS | PROGRAM_NEXT
            ) {
                if matches!(event, SwitchEvent::NoteOn { .. }) {
                    let pc = if switch_idx == PROGRAM_PREVIOUS {
                        settings.melody_program.wrapping_sub(1) & 127
                    } else if switch_idx == PROGRAM_NEXT {
                        (settings.melody_program + 1) & 127
                    } else if switch_idx == VOICE_KEY_A {
                        VOICE_PC_A
                    } else if switch_idx == VOICE_KEY_B {
                        VOICE_PC_B
                    } else {
                        VOICE_PC_C
                    };
                    settings.melody_program = pc;
                    settings_dirty = true;
                    info!("Voice select PC={} ch={}", pc, settings.melody_channel + 1);
                    ctx.local.midi_sender.set_channel(settings.melody_channel);
                    ctx.local.midi_sender.all_notes_off();
                    ctx.local.midi_sender.program_change(pc);
                    ctx.shared
                        .display_state
                        .lock(|s| s.current_voice = Some(pc));
                    display_update::spawn().ok();
                    did_send = true;
                }
                continue;
            }

            // ── HE75: snapshot recalibration ──────────────────────────────
            if switch_idx == RECALIBRATE_KEY {
                if matches!(event, SwitchEvent::NoteOn { .. }) {
                    ctx.shared.recalibrate_pending.lock(|p| *p = true);
                    ctx.shared.display_state.lock(|s| s.recalibrating = true);
                    display_update::spawn().ok();
                    info!("recalibration requested");
                }
                continue;
            }

            // ── HE76: all notes off (CC 123) on all 16 channels ───────────
            if switch_idx == ALL_NOTES_OFF_KEY {
                if matches!(event, SwitchEvent::NoteOn { .. }) {
                    info!("All Notes Off — all 16 channels");
                    for ch in 0..16u8 {
                        ctx.local.midi_sender.set_channel(ch);
                        ctx.local.midi_sender.all_notes_off();
                    }
                    did_send = true;
                }
                continue;
            }

            // ── Settings navigation (arrow keys hijacked) ─────────────────
            if active {
                if matches!(event, SwitchEvent::NoteOn { .. }) {
                    match switch_idx {
                        SETTINGS_NAV_PREV => {
                            selected = (selected + NUM_SETTINGS_ITEMS - 1) % NUM_SETTINGS_ITEMS;
                            nav_dirty = true;
                        }
                        SETTINGS_NAV_NEXT => {
                            selected = (selected + 1) % NUM_SETTINGS_ITEMS;
                            nav_dirty = true;
                        }
                        SETTINGS_VAL_UP => {
                            settings.adjust(selected, 1);
                            settings_dirty = true;
                            nav_dirty = true;
                        }
                        SETTINGS_VAL_DOWN => {
                            settings.adjust(selected, -1);
                            settings_dirty = true;
                            nav_dirty = true;
                        }
                        _ => {}
                    }
                }
                continue;
            }

            // ── Normal MIDI routing ────────────────────────────────────────
            let he = HE_NUM[switch_idx];
            let is_drum =
                switch_idx >= DRUM_SWITCH_START && switch_idx < DRUM_SWITCH_START + DRUM_NOTE.len();
            let (raw_note, channel) = if is_drum {
                (
                    DRUM_NOTE[switch_idx - DRUM_SWITCH_START],
                    settings.drum_channel,
                )
            } else {
                (SWITCH_TO_NOTE[switch_idx], settings.melody_channel)
            };
            if raw_note == 0 {
                continue;
            }

            // Apply octave offset to melody keys; clamp to valid MIDI range.
            let note = if is_drum {
                raw_note
            } else {
                let offset = (settings.octave as i16 - 4) * 12;
                (raw_note as i16 + offset).clamp(1, 127) as u8
            };

            ctx.local.midi_sender.set_channel(channel);
            match event {
                SwitchEvent::NoteOn { velocity } => {
                    info!(
                        "NoteOn  HE{} ch={} note={} vel={}",
                        he,
                        channel + 1,
                        note,
                        velocity
                    );
                    ctx.local.midi_sender.note_on(note, velocity);
                    new_display_event = Some(LastEvent::Note { note });
                }
                SwitchEvent::NoteOff => {
                    info!("NoteOff HE{} ch={} note={}", he, channel + 1, note);
                    ctx.local.midi_sender.note_off(note, 0);
                    new_display_event = Some(LastEvent::Clear);
                }
                SwitchEvent::PotChange { cc, value } => {
                    info!("CC{} = {}", cc, value);
                    ctx.local.midi_sender.control_change(cc, value);
                    new_display_event = Some(LastEvent::Cc { num: cc, value });
                    if cc == 7 {
                        new_volume = Some((value as u32 * 10 / 127) as u8);
                    }
                }
                SwitchEvent::PitchBend { value } => {
                    info!("PitchBend value={}", value);
                    ctx.local.midi_sender.pitch_bend(value);
                }
            }
            did_send = true;
        }

        // ── Write back mutations ───────────────────────────────────────────────
        if settings_dirty {
            ctx.shared.settings.lock(|s| *s = settings);
        }
        if nav_dirty {
            ctx.shared.settings_active.lock(|a| *a = active);
            ctx.shared.settings_selected.lock(|s| *s = selected);
        }

        // ── Handle open / close transition ────────────────────────────────────
        if was_active != active {
            // Kill held notes on every channel — covers old channel, new channel, and any
            // channel that was active before settings was opened.
            for ch in 0..16u8 {
                ctx.local.midi_sender.set_channel(ch);
                ctx.local.midi_sender.all_notes_off();
            }
            ctx.local.midi_sender.set_channel(settings.melody_channel);
            ctx.local.midi_sender.pitch_bend(0x2000);
            did_send = true;

            if !active {
                // Settings just closed — push updated parameters to the synth.
                ctx.local.midi_sender.set_channel(settings.melody_channel);
                ctx.local
                    .midi_sender
                    .set_pitch_bend_range(settings.pitch_bend_range);
                ctx.local
                    .midi_sender
                    .program_change(settings.melody_program);
                ctx.local.midi_sender.set_channel(settings.drum_channel);
                ctx.local.midi_sender.program_change(settings.drum_program);
            }
        }

        // ── Update display ─────────────────────────────────────────────────────
        let done = ctx.shared.splash_done.lock(|d| *d);
        if done && (new_display_event.is_some() || nav_dirty || was_active != active) {
            ctx.shared.display_state.lock(|s| {
                // Keep main-screen channel labels in sync with settings.
                s.melody_channel = settings.melody_channel;
                s.drum_channel = settings.drum_channel;
                match new_display_event {
                    Some(LastEvent::Clear) => s.last_event = None,
                    Some(ev) => s.last_event = Some(ev),
                    None => {}
                }
                if let Some(vol) = new_volume {
                    s.volume_level = Some(vol);
                }
            });
            display_update::spawn().ok();
        }

        if did_send {
            ctx.shared.midi_tx_flag.lock(|f| *f = true);
        }
    }
}
