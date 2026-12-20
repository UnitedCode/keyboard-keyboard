# Segmented V2 · first article test

**Status — no hardware measurements yet.** The keyboard has 100 Hall positions, a top-left push encoder, 12 potentiometers and a standalone Seed3 synth. Use the [V2 connections](README.md#fit-and-interconnects) and [Seed cable map](seed/harness.tsv). The two-row fixture has different ADC wiring.

## Before ordering

- Measure the shell and switch plate at both ends and the center. Compare the [full-scale sheets](fit.svg) and [daughterboard template](seed/fit.svg) against rigid blanks. Dry-fit the [62 seats](seats.tsv) on the nonmagnetic frame with hardware up to 4 mm OD. Confirm all fasteners start freely and every board sits flat without preload. Check tool access before installing switches.
- Check R1–R5 labels, latch access, 6 mm cable depth and strain relief. Fit dummy flex tails with the intended stiffener length. Check both the short R1 gap and the close R2/R4 latches. Inspect R4 and R5 under intervening sensors. Watch the nearest post while moving R4 through its installation path. Record actual cut lengths including both inserted ends.
- Compare magnet polarity, rest counts, fully pressed counts and releases at supports and midspans. Repeat with adjacent keys held. Measure movement of board relative to switch plate under playing loads, especially over the longest gaps. If the frame flexes or causes false notes, add insulated support clear of the flex lanes and components before proceeding.
- Dry-fit the 15 mm encoder knob, stem, retention hardware and nearby M2 heads. Press while turning. No contact with the case through the full stroke. For the alternate switch, measure clearance to the frame, terminal insulation, lead diameter and strain relief at W1/W2. The front-panel adapter depends on the chosen switch.
- Check actual part drawings against the library warning list. Confirm the module revision, U2 symbol, U4 height and capacitive load, J31 loom indexing, cable exit, PCB stackup, plating, solder mask and assembly access. Qualify powered-off I/O and relative rail timing on a limited test fixture before populating an instrument. A failed check blocks release.

## Instrumentation and sequence

Use a current-limited bench source, inline current logging, DMM, oscilloscope with differential audio measurement, thermocouples, MIDI timestamp logger and a stereo line monitor and test source. Record the PCB revisions, firmware hash, harness lengths, supply limit and ambient with every run. Disconnect power before any cable changes.

1. Verify polarity and end-to-end harness continuity. Check J8.1 to A1.39 and U4.1, J8.2 to both grounds and U4.2, and U4.3 to each ribbon's two power contacts. A1.38 must be isolated from U4.3. Keep the Seed3 off the carrier during dummy-load tests. Use the carrier and insulate J31.38 and J31.39. Verify pack to J32, J33 to J8, U31 and U32 orientation, and the R31 and R32 values. Check that J33.1 is separate from J31.39. Confirm the switch interrupts only the fused positive supply at J32. Leave J10 open, J9 and J11 unplugged, USB disconnected.
2. Verify the 5 V source, regulated deck output and U4 using dummy loads before fitting the Seed. Complete the [supply checks](#supply-checks) below. Keep mux inputs defined in the fixture. Inspect startup and shutdown on both rails, with special attention to the independently powered pull-ups and ADC inputs. Connect both grounds before applying any supply. Check the exact module and peripheral limits. Stop if either domain drives an unpowered device. Firmware cannot prevent this condition.
3. After both rails pass, fit one Seed3 on the carrier with power off. Verify each row in isolation first. Repeat the deck test, adding one row at a time in numerical order. Power off between steps. Use a diagnostic fixture for incomplete assemblies since missing rows can leave analog inputs floating. For the instrument trial connect **all five** rows before booting the V2 image. Verify J8, A1.39, U4.3 and the last Hall supply on each strip. Log startup peaks and ripple with the display active. Investigate supply dips, resets, unexpected heating or a rail lockout before enabling audio.
4. Power up hands off. Capture every sensor's rest, bottom, noise, polarity and release at slow and fast strokes. Use the channel tables for the physical mapping. Check single notes, chords across five rows, repeated notes, sustained holds, voice buttons, menu, bend, vibrato, panic, calibration and each CC. Reject missing, duplicate, stray or stuck events. Compare timestamped output with [the virtual captures](README.md#virtual-instrument). A fault while real notes are held requires a separate bench trial. Stop on any uncommanded event or receiver that fails to silence.
5. Use a known MIDI patch list. At program 0 turn one detent backward and expect 127, then forward to 0. Slowly turn 36 detents forward and back, then repeat at one and two turns per second. Count program changes and confirm exact return. Check direction, missed steps, reversals, moving while pushing and a long press. A push should produce one CC123 per channel, with no repeats while held. With SW1 omitted and R14–16 fitted, expect no encoder messages from movement of the power harness. Never test rail interruption by hot-plugging the flex cables.
6. Verify sound with no USB, DIN or AUX first. Test a held DIN C5 and a stereo AUX return separately and together. Start with line out only. Measure the floating J9 differential signal with a suitable 4 Ω dummy load, then use a wired speaker. Begin at low gain and stay below the modeled 0.10 W monitor case during qualification. Verify the J10 mute, stereo return, clipping, noise and speaker placement. Test J11 separately with a high-impedance receiver, then the calibrated DRV2605L on the display bus with a case-mounted LRA. Compare static magnet offsets, dynamic pickup and false notes with each load off, alone and together.
7. At each load log temperatures through equilibrium in the closed shell. Include the pack itself, U31, U32, the Seed3 converter, U4, U3, a center Hall device, farthest Hall device, power connectors and switch. Compare with the [360-case estimate](power.tsv). Keep the pack below its own limits. Reject case air at or above 50 °C. Respect part-specific limits and stop before the 85 °C project ceiling or earlier signs of distress. Repeat the MIDI and noise tests after warmup. Keep 2 W disabled.

8. After validating partial power on a limited fixture, measure host current during enumeration, playback, suspend and wake. Test the isolated carrier before attaching the full harness. Verify a USB MIDI 1.0 host and a UMP host can both enumerate, change settings and play in and out. Hold notes on DIN and the keyboard while exercising USB chords, changing programs and redrawing the display. Look for lost releases, delayed scan frames and audio underruns. Record the OS and host software.

## Run record

| Configuration | Source / J8 / Seed V | U4 / farthest Hall V | Peak / steady mA | Ambient / hottest °C | Faults and MIDI observations |
|---|---|---|---|---|---|
| Fixture, dummy loads | | | | | |
| Deck, muted | | | | | |
| All strips, muted | | | | | |
| Encoder forward / reverse / push | | | | | |
| Alternate wired switch | | | | | |
| Speaker only | | | | | |
| Haptics only | | | | | |
| Both, closed case | | | | | |

Use [the haptics trial](../two-row/haptics.md) for a blinded comparison. Matching electrical triggers alone cannot establish that a player prefers the feel.

## Supply checks

Use the [power budget](power.md) and record both polarities of each load change. These are prototype acceptance targets.

1. Before assembly verify the pad orientation at U32, particularly VIN pin 1, VOUT pin 4 and FB pin 5. Inspect the center grounds. Measure effective capacitance under bias and verify the feedback resistor tolerances. Confirm pack leads, switch and fuse together stay under 85 mΩ hot. Require at most 60 mΩ and 300 nH for the complete output loop including traces. Use Kelvin probes at J32, U31, U32, J33, J8, U4 and the far row.
2. Test without the battery. Use a current-limited ramp, beginning at nominal 5 V with no Seed3 installed. Scope input surge and both outputs. Sweep the source through 4.75, 4.90, 5.00 and 5.25 V only on the bench. Stop on current limiting, overshoot outside part limits, oscillation or a collapsed rail. Check the U31 switch and body diode pulse limits separately. Never hot-plug a live ribbon.
3. Replace the deck with a programmable load at the end of its harness. Verify 5.155 V nominal and 5.060–5.251 V settled at J33. Sweep to 0.70 A, then step between 0.30 A and 0.70 A with 2 µs edges. Capture the first 100 µs and the complete recovery. Require at least 5.00 V steady at J8 and 4.90 V during steps. Reject peaks above 5.40 V at J33 or J8. Measure current response and verify the modeled 10 µs lag bound, input ripple and light-load noise.
4. Repeat startup with the actual deck and then the full instrument. With 4.75 V at the source, require at least 4.25 V at the Seed3, at least 3.10 V at every strip, no more than 1.25 A steady from the pack and at least 90% U32 efficiency at full load. Check the 3.3 V maximum against the actual peripheral ratings. Compare the first ADC read with settled U4 power on the scope. Check for backfeed on shutdown, including U32 output discharge. Qualify USB only after rail sequencing is safe.
5. Drive all 100 sensors, display and controls with the 100 mW speaker test, repeated clicks and a 50 mA dummy accessory load. Use a dummy current sink for the continuous 150 mA haptic stress case. Do not drive the actuator continuously for this test. Check converter dissipation, thermal equilibrium, bass notes, small-signal audio noise, ADC offsets and false triggers before approving the internal pack. Repeat at the intended maximum ambient.

## Closed case qualification

1. Use the [lower-case study](case/README.md) with a rigid dummy pack, the actual lid and representative cable assemblies. Verify peg location, tail trim, insertion order, stops and full travel at every key. Inspect witness film at the leg pivots, support clip, Seed3, pack, ribbon 4, jacks and control openings.
2. Qualify XL40L on one row. For every key a press must reduce voltage, with no saturation and adequate slow and fast thresholds. Check current at temperature, cable settling after opposite-rail steps, drift and worst chords. Exercise the LRA, display, converter and speaker simultaneously while measuring pickup. Confirm calibration after a hot restart.
3. With a current-limited external supply and inert pack simulator, emulate 0.469 W pack loss in the dummy. Measure total heat against 4.694 W. Log pack simulator core and skin, cavity, shell, Seed3, U31, U32, U4 and driver. Begin at 25 °C and proceed to 35 and 40 °C only while within [test limits](heat/README.md). Measure offsets to actual hot spots. Stop at any lower part limit, abnormal rise or instability.
4. Use a closed lid on a hard surface. Log every minute for six hours or longer through equilibrium and compare with the [time history](heat/soak.tsv). Repeat on tolerance extremes. Check hot plugging, partial power and brownout separately before connecting a host.
5. Require supplier temperature limits and protection, actual efficiency across discharge, assembly clearance and independent thermal shutdown before a monitored live pack trial. Do not charge inside the keyboard.
