# Keyboard Keyboard V2 · instrument bench plan

**First build goal** — hear two rows play cleanly, then find out whether a case-mounted clunk improves timing or touch. This is an unbuilt, 40-position Hall sensor prototype. The [full instrument](../../README.md) and V1 remain unchanged. No measurements have been taken. Keep the order on hold through step 1.

[Full-size cutouts](fit.svg) · [PCB parts by reference](components.tsv) · [Key worksheet](key-log.tsv) · [Bench worksheet](runs.tsv) · [MIDI passage](exercise.mid) · [Performance worksheet](takes.tsv)

## 1 · Prove the fit before ordering

1. Print the **raw SVG** on landscape A2 at actual size or tile at 100%. Both rulers must measure 100 mm. Cut out each strip separately. Transfer to rigid 1 mm blanks for a load and cable check. Keep the original outline. The separation of the rows on the sheet has no assembly significance.
2. Measure the actual steel across the rows. For chord length L and center depth d, compare L²/(8d) + d/2 to the provisional [Mod Mmm](https://github.com/dcpedit/mod-mmm#the-build-stack) inner radius of 276.635 mm. Check at left, center and right. Fit the [two seats](../support.svg) using the [board and carrier models](../README.md#mechanical-fit) at a common origin. Each 447.04 × 19.20 mm board stays **flat**. Target 20.5505 mm of arc between centers, 4.3267° relative tilt and 4 mm underside-to-steel clearance at each center. The modeled minimum bare gap is 1.322 mm. Recalculate the seats if the measured plate differs.
3. Match all ten 3 mm mount holes. Use insulating lands, a rigid switch plate and captive retention along row 2, including the left end. Its two screws are both near the right. Check full key travel at ends and center with adjacent keys depressed. Include screws, insulation, rear latches, strain relief and the lower ribbon passing beneath row 2. Reject contact, binding, rocking or visible board flex under playing force.
4. Trial one actual magnetic switch, cap and loose sensor at the installed stack height over the steel. Verify pin spacing, magnet polarity, package sensing face, sensor depth, clearance and usable signal through the stroke per step 4. The CAD switch is a proxy. Review the [footprint warnings](../README.md#verification-record) against exact part drawings, check the fab's long-board flatness tolerance and repeat ERC, DRC and net checks before release. Document any mismatch and hold the build until resolved.

## 2 · Prepare one pair

| Item | Quantity and selection |
|---|---|
| Sensor boards | One each of [row 2](../row-2/row-2.kicad_pcb) and [row 3](../row-3/row-3.kicad_pcb), 1 mm finished four-layer FR-4, In1 ground and In2 3.3 V. Retain the KiCad stack and factory electrical test. |
| Underside assembly | 40 DRV5053RAQDBZR, 6 SN74LV4051APWR, 46 × 100 nF and 40 × 4.7 nF 0402 capacitors (candidate X7R ≥10 V), 2 Hirose FH12-12S-0.5SH. Use [placements by reference](components.tsv) with each board's own designators. |
| Mechanics | 40 qualified magnetic switches, 38 × 1U and 2 × 1.5U caps (MX30, MX43), carrier, plate, dielectric barrier and retention hardware sized to the measured stack. |
| Interface | Two 12-way 0.5 mm FFCs and matching breakouts. Confirm contact side, thickness and insertion depth against [Hirose](https://www.hirose.com/en/product/p/CL0586-0704-0-55). Choose shortest lengths that allow service. |
| Instruments | Current-limited supply, DMM, scope with short ground connections, logic analyzer, temperature probes, six-channel 12-bit ADC logger with three 3.3 V outputs or a separately programmed Daisy Seed. For sound, use timestamped MIDI capture, a fixed velocity-sensitive synth patch and headphones. |
| Optional feedback | Removable bracket, [candidate actuator and separate driver](../haptics.md), differential probe, accelerometer and field meter. Test the wired speaker through an external amp. Neither strip carries the amp, speaker or motor. |

Support the long boards through paste printing and reflow. Populate the underside per supplier profiles, keeping switches, ribbons and caps out of reflow. Inspect mux pin 1, solder bridges, socket anchors and sensor orientation under magnification. On the [DRV5053 DBZ](https://www.ti.com/lit/ds/symlink/drv5053.pdf), 1 is supply, 2 output and 3 ground. With power disconnected verify continuity from each breakout to its local pads, no rail short and no contact with the steel. Mark cable ends after testing.

## 3 · Power one strip at a time

Each J1 goes to its own breakout. Switch off before changing connections. Use one qualified 3.3 V domain with common ground. Avoid driving an unpowered device, feeding a Seed regulator output or backfeeding USB. Qualify controller power and startup sequencing before connecting it.

| J1 on each strip | Hookup |
|---|---|
| 1, 4, 8, 12 | Connect all to ground |
| 2, 3 | Both to regulated 3.3 V |
| 5, 6, 7 | SEL0, SEL1, SEL2 shared to D7, D8, D9 respectively, low bit first |
| 9, 10, 11 | Row 2 to A0, A1, A2. Row 3 to A3, A4, A5. Keep all six outputs independent. |

Start with row 3 alone, no magnets, controller or audio. Hold selects low with pull-downs so [mux inputs](https://www.ti.com/lit/ds/symlink/sn74lv4051a.pdf) stay defined. Probe outputs at high impedance. Set 3.3 V with an initial **100 mA limit for one strip alone**. Switch off for sustained limiting, unexplained current, rail collapse or a rapid local temperature rise. Inspect before repeating. Repeat independently on row 2.

| Sensors only at 3.3 V | Typical | Hot maximum budget |
|---|---:|---:|
| Row 3, 18 | 48.6 mA | 64.8 mA |
| Row 2, 22 | 59.4 mA | 79.2 mA |
| Pair, 40 | 108 mA / 356 mW | 144 mA / 475 mW |

These [sensor estimates](../../analysis/README.md) exclude muxes, controller and feedback. Size the combined supply and protection after measuring each load. Log connector and far-end voltage relative to local ground, current, ripple and ambient, sensor, regulator and driver temperatures at startup, 5, 15 and 30 minutes. Repeat enclosed under sustained chords with audio and feedback. Provisional screens are ≤100 mV DC drop per strip, ≤15 °C rise at sensors and <1 °C change in the final five minutes (also sample at minute 25). Extend if still warming. Stop before any component limit. Check regulator and driver thermal margins separately with their actual datasheets.

## 4 · Validate the musical signal chain

**Required before playing** — a scanner using the [row 2](../row-2/channels.tsv) and [row 3](../row-3/channels.tsv) maps plus a timestamped MIDI output path. The 100-key image uses different wiring. A logger alone can validate travel. No strip firmware or local synthesizer is supplied here.

- Sweep addresses 0–7 and sample six outputs per address. Check all eight unused positions read ground and ignore them. Start with 10 µs settling, then scope the largest adjacent voltage step and increase acquisition delay until readings match a long-settle reference within 2 counts on average. Target one complete scan per millisecond. Log actual period and worst jitter under MIDI load.
- Before magnets, check zero-field outputs against the [sensor spec](https://www.ti.com/lit/ds/symlink/drv5053.pdf) around 1.02 V. Install the switch plate and average 64 untouched frames per key. Log signed raw travel, filtered travel and baseline separately. Check monotonic motion without flattening at either rail. For a 12-bit 3.3 V ADC start with absolute excursions of 150 and 250 counts for velocity timing, release below 100. Seek at least 270 counts at bottom. Verify that fast strokes crossing both thresholds in one frame still produce valid velocities.
- Run 10 slow and 10 fast full strokes per key, including the row ends, then alternate adjacent keys, hold half travel, roll chords and release in reverse order. Require one activation and one release per stroke, correct identity and zero ghost, missed, doubled or stuck events. Test **raw** transitions on all 40 positions. Preserve [musical assignments](../../../keyboard_keyboard/code/src/constants.rs) for output. Controls such as HE76 (panic) must retain their intended function. Test panic separately with held notes.
- On HE33 repeat 10 strikes at each of three reproducible speeds with a guided plunger and travel reference. Require increasing median MIDI velocity, no zero-velocity attacks and no persistent saturation. Record threshold, MIDI dispatch and audio onset on a shared timebase with the same synth settings. Compare median and 95th percentile delays. Isolate scanner delay from synth attack and transport time.

## 5 · Isolate interference before trying the clunk

Use a fresh copy of [key-log.tsv](key-log.tsv) for each session and speaker setting. Run the same sequence in four conditions. Record shifts **before** recalibrating.

| Condition | What to change | What to look for |
|---|---|---|
| absent | Remove actuator | Sensor, neighbor and temperature baseline |
| installed_off | Mount actuator disconnected | Static magnetic offset and lost headroom |
| remote_drive | Drive away from case with comparable cable routing | Conducted noise and cable pickup |
| mounted_drive | Drive in final trial location | Combined vibration, magnetic and electrical effects |

Follow the [actuator limits and pulse procedure](../haptics.md). For the Alps candidate verify >20 mm from magnetic materials and <10 mT at the actuator before use. Stop if the case cannot meet these conditions. Keep it out of the 4 mm gap. Measure the differential drive and acceleration. Leave ≥50 ms idle after each burst. Trigger on a confirmed attack, coalesce simultaneous hits and never gate or delay MIDI to wait for feedback.

Start with the wired speaker removed, then repeat installed silent and at intended peak level through an external amplifier. Run 1,000 spaced bursts with keys untouched and repeat with held keys near threshold. Require ≤20 counts total peak disturbance from a fixed reference at constant travel, no unwanted events and no clipping. Repeat the stroke tests warm. Reject a setting if the driver changes note order, adds missed releases, shifts controlled median velocity by more than 5 MIDI units or increases 95th percentile dispatch delay by more than 1 ms. These are proposed prototype criteria. Preserve traces for failures.

## 6 · Does it help the player?

Import [exercise.mid](exercise.mid) at 120 BPM, 4/4, no transpose. Listen once, then mute the guide and use a one-bar count-in and click. Capture unquantized MIDI with a fixed patch, headphones, buffer and volume. The [score](exercise.tsv) starts at the first downbeat and uses the existing melody rows. Each take is eight seconds, 36 attacks.

| Bar | Play by HE number | Listen and measure |
|---|---|---|
| 1 | 33 34 35 18 19 18 35 34 | Eighth notes across both rows |
| 2 | 33 eight times, alternating soft and loud | Aim for velocities 40 and 100 |
| 3 | (33 35 19), (34 18 20), (15 34 19), (33 35 19) | Four quarter-note triads, measure first-to-last onset spread |
| 4 | 19 19 35 35 34 34 33 33 | Eighth-note retriggers with clean releases |

Practice both modes. Leave the bracket mounted. A disables drive and B enables the chosen waveform. Shuffle five AB and five BA pairs. Rest between pairs, keep all takes and record perceived control and how satisfying the clunk feels separately (1–7). The player can feel the condition, so expectation remains possible.

Use a common click clock and one fixed loopback latency correction. Match each attack once by pitch to the nearest expected onset within ±100 ms. Count unmatched targets and extras separately. Check every release. Preselect **median absolute timing error on bars 1 and 4** as primary. Log bar 2 mean absolute velocity error and bar 3 median chord spread. Flag incomplete takes and retain their errors. Store the raw MIDI and [take sheet](takes.tsv).

For a pilot, call timing promising only if all pairs are complete, B lowers timing error in ≥9 of 10 pairs with a median paired improvement ≥5 ms, total note errors do not rise, no notes stick, and median paired regressions stay within 5 velocity units and 3 ms chord spread. Report actual paired changes and range, including ties. Repeat on another day before committing to the actuator. A preferred feel alone supports a preference claim. Evidence of improved playing is specific to the player, passage and tested configuration.

## Reproduce the unfilled files

Copy logs elsewhere before running. From this directory, compile [prepare.rs](prepare.rs) with recent stable Rust. It expects these KiCad layouts and axis-aligned drill patterns. Review again after footprint or orientation changes.

```sh
rustc --edition 2024 prepare.rs -o /tmp/kkv2-prepare
/tmp/kkv2-prepare
rustc --edition 2024 --test prepare.rs -o /tmp/kkv2-prepare-tests
/tmp/kkv2-prepare-tests
```

The MIDI file is a reference performance generated from the score. All bench and player results remain unmeasured.
