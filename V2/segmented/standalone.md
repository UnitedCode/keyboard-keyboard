# Playing Keyboard Keyboard V2

**[Rear panel and USB-C supply](rear/README.md)** · J4 and J5 are DIN wire landings. J80 and J81 are board-mounted stereo jacks. J69 is the optional remote switch.

[Seed3 carrier](case/recess/README.md) · [Full wiring](README.md) · [Synth example](listen.wav) · [ARM output with silent AUX](standalone.wav) · [Pilot plan](bench.md)

**Engineering build only.** The five row boards and the full-width deck retain their original outlines. See the [lower shell placement](case/README.md) for the revised harness and module heights. The rear speaker and display mount to the case. The ten motors mount to the row supports. Reserve their volumes in the actual shell before approving any order.

![Standalone signal and power paths](wiring.svg)

## Getting sound

With the display, harness, all five strips and controller attached, start with hands off the keys, J10 open and a high-impedance monitor at J81. Leave AUX and MIDI disconnected. The onboard engine should play immediately after startup calibration. For the rear speaker, power down, attach the floating speaker pair and close J10 after the dummy-load tests. No computer or synth return is needed.

| Connection | Wiring and behavior |
|---|---|
| J80 | Stereo line input, tip left, ring right, common sleeve. Limit the source to the [Seed3 input range](https://daisy.nyc3.cdn.digitaloceanspaces.com/products/seed3/Daisy_Seed3_datasheet.pdf#page=4). No mic bias. |
| J81 | Stereo line output with local voices centered and independent AUX channels at 0.35 gain. Software clips the mix to ±0.40 full scale. RV1 sends CC7 on the melody channel. It does not mute the AUX return or drums. |
| J9 | Rear passive SparkFun COM-09151 (8 Ω, 0.5 W) via two wires, pin 1 OUT−, pin 2 OUT+. Keep both terminals isolated from ground. Route the twisted pair away from magnets and analog inputs. Opposite stereo phases cancel in the mono sum. |
| J10 | Open for hardware speaker mute. Use a normally closed isolated jack switch here for automatic speaker mute on headphone insertion. Do not put the jack contacts in the speaker path. |
| J3 | Pin 1 deck 3.3 V, 2 ground, 3 SDA, 4 SCL. Fit a [128 × 64 SSD1306](https://learn.adafruit.com/monochrome-oled-breakouts/wiring-128x64-oleds) configured for 0x3C. Check module pin order and pull-ups at 400 kHz before connecting. The added lower area displays engine status and voice. |
| J11 | Logic only. Pin 1 trigger through 1 kΩ, 2 ground. The onboard decoders take this signal. |
| J40 | Separate 5 V pair from the regulated S13V20F5 output, pin 1 positive, pin 2 ground. |
| J41–50 | Floating LRA pairs in row order, left then right. Pin 1 OUT+, pin 2 OUT−. |

The [Rust synth](firmware/src/engine.rs) handles 12 simultaneous voices, velocity, program, bend, sustain, channel volume and all-notes-off. Programs repeat triangle, pulse and saw every three numbers. Percussion uses a low oscillator and noise table. These are simple waveforms and can alias at high notes. The push encoder steps programs and requests all notes off. USB, DIN and the local keys have independent note ownership. Panel panic also sends CC123 externally. A sensor reference fault mutes the full internal mix until restart.

## USB-C power

Plug into J60 on the [combined carrier](sidecar/sidecar.kicad_pro) using a regulated 5 V source advertising 1.5 A or 3 A through a C-to-C cable. Use a data-capable port and cable for USB MIDI. If the computer only supplies default USB current, steady amber is expected. Use a compatible wall supply at J60 and DIN for MIDI, or a powered data hub that advertises at least 1.5 A downstream. The light indicates unavailable power, not missing data.

```text
J60 → F60 → U60 → RUN ┬─ J32 shunt → Seed3 VIN
                      ├─ U32 → J33 → J8 → deck and rows
                      └─ J62 → S13V20F5 → J40 → U40–49 → ten floating motor pairs
J60 USB data → D65 → Seed3 USB1
Seed3 I/O → J31 → 23-wire soldered loom → deck J12 (14), J13 (3), J14 (6)
```

Use J60 alone. The switch bypass R74 is installed by default. Keep the onboard Seed socket empty. Steady amber indicates that the protected rail is unavailable with input present. Check the source first. Confirm [Seed3 pin functions](https://daisy.nyc3.cdn.digitaloceanspaces.com/products/seed3/Daisy_Seed3_datasheet.pdf#page=6) and test for data-line backfeed with power inhibited. Fit J32 for normal use. It has no ground pin. Never feed a supply into it.

### Power and thermal screen

See the [current USB-C qualification limits](rear/qualification.md) and [bench sequence](bench.md#closed-case-qualification). Keep the bottom clear. The 40 °C blocked-base prediction is too close to the air limit for release.

U32 targets 5.155 V. Verify J8 at U4 under load. See the [full load sweep](rear/play.tsv), [startup](ramp.tsv), [deck steps](transient.tsv), [input surges from ten simultaneous clicks](rear/clicks.tsv), [row estimates](row-power.tsv) and [instrument replay](monitor.txt).

### Optional fan

Only populate J90 with the [fan circuit](controller/fan.md) installed. Leave J10 open and J9 empty. Use J81 for line audio. J90 pin 1 is switched positive and pin 2 is ground. J9 carries differential audio only.

### SparkFun speaker

Use one [COM-09151](https://www.sparkfun.com/speaker-0-5w-8-ohm.html) on the [factory grille](case/README.md#occupied-space). U3 on the deck already amplifies the mono mix. Leave the [BOB-11044](https://www.sparkfun.com/sparkfun-mono-audio-amp-breakout-tpa2005d1.html) out. Never feed it from J9 or join amplifier outputs. The breakout can deliver 1.4 W into 8 Ω, above the speaker’s 0.5 W rating.

Keep the rear monitor within 100 mW during qualification. The existing 560 kΩ inputs give [33.43 mW](virtual.txt) into an ideal 8 Ω load at 440 Hz with 1 Vrms per channel in phase, or about 11 mW for a sustained square wave at the software ceiling. The [recorded standalone and fault runs](monitor.txt) peak at 11.38 and 11.11 mW in 48-frame windows. USB, DIN and AUX together reach 12.90 mW. These electrical estimates cannot predict perceived volume or bass in the shell.

Start with an 8 Ω dummy load. Check J9 with a differential probe for overshoot, startup transients and actual audio power after rejecting the class-D carrier. Neither speaker terminal may be grounded. There is no independent hardware limiter. Check calibration with the speaker installed, then play bass notes and hold each nearby key just below actuation. Log raw readings with the speaker muted, playing alone and playing with 1R.

## Haptic option

Use the [routed deck and Hall interference checks](controller/README.md) and [calibration procedure](battery/README.md#row-feedback-fixture). The optional firmware uses two bus switches at 0x70 and 0x71 and row decoders gated by J11 and SEL0. A single legacy breakout will fail the startup check. Keep this feature disabled on hardware until qualified.

## MIDI and virtual coverage

The panel drives DIN and, with the USB feature, the USB-C MIDI port. DIN input now parses channel messages and running status into local voices. No MIDI thru loop. USB implements the [USB MIDI 2.0 class](https://www.usb.org/sites/default/files/USB%20MIDI%20v2_0.pdf) with a legacy alternate setting and one bidirectional UMP group. The implementation covers note on/off, control, program and pitch bend. Internal controls retain 7-bit velocity and 14-bit pitch resolution. The [UMP stream handler](https://amei.or.jp/midistandardcommittee/MIDI2.0/MIDI2.0-DOCS/M2-104-UM_v1-1-1_UMP_and_MIDI_2-0_Protocol_Specification.pdf#page=32) answers endpoint, identity, name, product instance, configuration and function block queries. MIDI-CI, JR timestamps, per-note controllers and SysEx remain outside the implementation. The legacy DIN sockets carry MIDI 1.0 only. The USB 2.0 configuration reports bus power with a 500 mA descriptor field. The independent hardware detector requires a 3 A Type-C advertisement for the instrument. Validate attach, host current and suspend behavior. Use assigned USB and MIDI identifiers before distribution. The development pair is a placeholder.

[Reproduce tests](verify.md). The ARM run uses a Rev4 proxy and the seven core and carrier netlists. The protected supply and integrated ports are checked separately. [Daisy documents pin compatibility](https://docs.daisy.audio/hardware/Seed3/) and [the same audio configuration](https://community.daisy.audio/t/seed3-is-here/9440?page=2). The virtual board lacks the Seed3 codec and USB peripheral model. A separate software USB bus exercises the compiled class logic. The [musical example](listen.wav) uses the production synth on the host with panel, DIN and UMP events. Only [this other capture](standalone.wav) comes from executing the ARM image. No physical prototype measurements are claimed.
