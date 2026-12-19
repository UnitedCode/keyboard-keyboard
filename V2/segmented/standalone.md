# Playing Keyboard Keyboard V2

[Seed3 carrier](seed/README.md) · [Full wiring](README.md) · [Synth example](listen.wav) · [ARM output with silent AUX](standalone.wav) · [Pilot plan](bench.md)

**Engineering build only.** The five row boards and the full-width deck retain their original outlines. Only the carrier changes electrically in this revision. The rear speaker, battery, display, haptic module and headphone option mount to the case. Reserve their volumes in the actual shell before approving any order.

![Standalone signal and power paths](wiring.svg)

## Getting sound

With the display, harness, all five strips and controller attached, start with hands off the keys, J10 open and a high-impedance monitor at J2. Leave AUX and MIDI disconnected. The onboard engine should play immediately after startup calibration. For the rear speaker, power down, attach the floating speaker pair and close J10 after the dummy-load tests. No computer or synth return is needed.

| Connection | Wiring and behavior |
|---|---|
| J1 | Stereo line input, tip left, ring right, common sleeve. Limit the source to the [Seed3 input range](https://daisy.nyc3.cdn.digitaloceanspaces.com/products/seed3/Daisy_Seed3_datasheet.pdf#page=4). No mic bias. |
| J2 | Stereo line output with local voices centered and independent AUX channels at 0.35 gain. Software clips the mix to ±0.40 full scale. RV1 sends CC7 on the melody channel. It does not mute the AUX return or drums. |
| J9 | Rear passive 4 Ω speaker via two wires, pin 1 OUT−, pin 2 OUT+. Keep both terminals isolated from ground. Route the twisted pair away from magnets and analog inputs. Opposite stereo phases cancel in the mono sum. |
| J10 | Open for hardware speaker mute. Use a normally closed isolated jack switch here for automatic speaker mute on headphone insertion. Do not put the jack contacts in the speaker path. |
| Headphones | Optional powered [TPA6132 board](https://pmdway.com/products/tpa6132-differential-balance-headphone-amplifier-board-with-socket) after J2, with a dual-gang audio volume control ahead of the module. Verify input reference and gain on the exact module. Bench it separately before budgeting its supply. J2 is line level. Never use J9 for headphones. |
| J3 | Pin 1 deck 3.3 V, 2 ground, 3 SDA, 4 SCL. Fit a [128 × 64 SSD1306](https://learn.adafruit.com/monochrome-oled-breakouts/wiring-128x64-oleds) configured for 0x3C. Check module pin order and pull-ups at 400 kHz before connecting. The added lower area displays engine status and voice. |
| J11 | Logic only. Pin 1 trigger through 1 kΩ, 2 ground. Fit the optional driver below. |

The [Rust synth](firmware/src/engine.rs) handles 12 simultaneous voices, velocity, program, bend, sustain, channel volume and all-notes-off. Programs repeat triangle, pulse and saw every three numbers. Percussion uses a low oscillator and noise table. These are simple waveforms and can alias at high notes. The push encoder steps programs and requests all notes off. USB, DIN and the local keys have independent note ownership. Panel panic also sends CC123 externally. A sensor reference fault mutes the full internal mix until restart.

## Battery and power

Use **one** enclosed, protected pack with a fixed 5 V output. The internal [Voltaic V50](https://voltaicsystems.com/V50/) is the evaluation candidate. Use one fixed 5 V USB-A output in always-on mode. Keep the pack’s USB-C PD port disconnected during use. The listing names 47 Wh in its title and 48 Wh in the specifications. The budget uses the smaller number. Charge through its own charging port with the instrument switched off and disconnected, following the pack instructions. No bare cells, custom charger, higher-voltage PD triggers or parallel sources. Fit a restrained, removable, ventilated nonconductive tray away from U3, U4, speaker and screw tips. Allow connector and removal space. Confirm actual SKU, dimensions, approvals, thermal limits and capacity with the supplier. The pack is still unqualified.

```text
fixed 5 V pack ─ fuse ─ master switch ─ J32 ─ U31 ┬─ Seed3 VIN
                                                  └─ J33 ─ J8 ┬─ analog / MIDI / amp
                                                               └─ U4 ─ deck / strips / J3
Seed3 I/O ─ J31 ─ 25-wire keyed breakout ─ deck A1 holes
```

Use a short, keyed harness with a fuse near the source. Evaluate a 1.25 A time-delay fuse against actual inrush and wire limits. Use only a regulated 5 V bench source in place of the pack during first article testing. [U31](https://www.ti.com/lit/ds/symlink/lm66100.pdf) is an LM66100 ideal diode with CE sensing VOUT, status grounded and local ceramic bypass on both sides. It provides reverse protection with finite response and reverse-current thresholds. It does not regulate, limit shorts, charge cells or sequence the logic rails. J32 and J33 are JST PH, pin 1 positive. Use a PH to Micro-Fit harness to J8. Insulate J31 pins 38 and 39 individually.

[Seed3 documentation, pp. 10–11](https://daisy.nyc3.cdn.digitaloceanspaces.com/products/seed3/Daisy_Seed3_datasheet.pdf#page=10) permits USB and VIN together on the module. USB alone can keep the processor running after the deck shuts down. For the assembled prototype turn on instrument power before attaching USB and unplug USB before removing instrument power. Until backfeed tests pass, use the isolated carrier for USB development. A firmware mute alone cannot stop current through unpowered I/O. Never apply the wider module VIN range to J32.

### Power and thermal screen

The [180 cases](power.tsv) model five sources, four audio and actuator loads, three ambient temperatures and three enclosure thermal resistances. The [solver](power.rs) balances both branches, including path losses. It budgets 270–360 mA for sensors, 200–400 mA Seed3 equivalent at 3.3 V, 85–135 mA deck peripherals, 15 mA average or 150 mA peak haptic allowance and 100 mW speaker output. External headphones and charging are excluded.

| At 25 °C and 3 K/W | Pack current | J8 | Internal air | Model runtime |
|---|---:|---:|---:|---:|
| Playing, occasional clicks | 473 mA | 4.921 V | 32.9 °C | 15.2 h |
| Stress, occasional clicks | 827 mA | 4.828 V | 40.1 °C | 7.9 h |
| Stress, continuous click load | 947 mA | 4.801 V | 42.3 °C | 6.9 h |

These are estimates using 47 Wh, an 85% reserve-adjusted capacity factor and 82–90% pack conversion efficiency. The pack's own temperature can exceed the estimated case air. Target ≤3 K/W at 25 °C, ≤65 mΩ combined source, fuse and switch loop, ≤40 mΩ J33 to deck loop, and measure the pack itself. At 5 K/W the stress click case reaches 53.9 °C air, above the 50 °C project screen. A 4.90 V source under stress misses U4's 4.75 V target. Reject that setup. The 2 W abuse case fails, even with only 3 K/W. Keep the monitor limited. The simulator's linear speaker result of 0.267 W at 1 Vrms scales to about 0.086 W for a worst-case full-time square signal at the software ceiling using the Seed3 1 Vrms sine reference. Measure differential output, turn-on transients and temperature. There is no independent output limiter.

## Haptic option

Use an [Adafruit DRV2605L breakout](https://learn.adafruit.com/adafruit-drv2605-haptic-controller-breakout/pinouts) and a [VG1036001D](https://www.vybronics.com/coin-vibration-motors/lra/v-g1036001d) 175 Hz, 2 Vrms Z-axis LRA as a trial pair. Split J3 to provide the four 3.3 V bus connections. J11 goes to IN/TRIG and ground. Only the driver outputs connect to the LRA. This replaces the earlier dual-resonance study for this trial.

With the haptic feature, the firmware configures address 0x5A before the display. The [profile](firmware/src/clunk.rs) selects LRA feedback, [library 6, click 1 and external edge triggering](https://www.ti.com/lit/ds/symlink/drv2605l.pdf). Voltage and clamp bytes are provisional. Characterize and calibrate on the fixture under current limit before installation. Verify GO, diagnostic status, current, peak and RMS voltage against the actuator data. Mount on a removable bracket on the case, outside the key field. Measure all 100 baselines and repeat held chords with driver, speaker and both running. The driver may merge fast strikes. The virtual test checks register traffic and trigger timing. It cannot establish the tactile result.

## MIDI and virtual coverage

The panel drives DIN and, with the USB feature, the USB-C MIDI port. DIN input now parses channel messages and running status into local voices. No MIDI thru loop. USB implements the [USB MIDI 2.0 class](https://www.usb.org/sites/default/files/USB%20MIDI%20v2_0.pdf) with a legacy alternate setting and one bidirectional UMP group. The implementation covers note on/off, control, program and pitch bend. Internal controls retain 7-bit velocity and 14-bit pitch resolution. The [UMP stream handler](https://amei.or.jp/midistandardcommittee/MIDI2.0/MIDI2.0-DOCS/M2-104-UM_v1-1-1_UMP_and_MIDI_2-0_Protocol_Specification.pdf#page=32) answers endpoint, identity, name, product instance, configuration and function block queries. MIDI-CI, JR timestamps, per-note controllers and SysEx remain outside the implementation. The legacy DIN sockets carry MIDI 1.0 only. Budget up to 500 mA of host power for the Seed3 on USB even with the instrument powered. Verify actual current sharing and suspend draw. Use assigned USB and MIDI identifiers before distribution. The development pair is a placeholder.

[Reproduce tests](verify.md). The ARM run uses a Rev4 proxy and the actual seven KiCad netlists. [Daisy documents pin compatibility](https://docs.daisy.audio/hardware/Seed3/) and [the same audio configuration](https://community.daisy.audio/t/seed3-is-here/9440?page=2). The virtual board lacks the Seed3 codec and USB peripheral model. A separate software USB bus exercises the compiled class logic. The [musical example](listen.wav) uses the production synth on the host with panel, DIN and UMP events. Only [this other capture](standalone.wav) comes from executing the ARM image. No physical prototype measurements are claimed.
