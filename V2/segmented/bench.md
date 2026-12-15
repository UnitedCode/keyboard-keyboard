# Segmented V2 · first article test

**Status — no hardware measurements yet.** The keyboard has 100 Hall positions, a top-left push encoder, 12 potentiometers and an external MIDI instrument. Use the [V2 connections](README.md#fit-and-interconnects) and [Seed cable map](seed/harness.tsv). The two-row fixture has different ADC wiring.

## Before ordering

- Measure the shell and switch plate at both ends and the center. Compare the [full-scale sheets](fit.svg) and [daughterboard template](seed/fit.svg) against rigid blanks. Dry-fit the [62 seats](seats.tsv) on the nonmagnetic frame with hardware up to 4 mm OD. Confirm all fasteners start freely and every board sits flat without preload. Check tool access before installing switches.
- Check R1–R5 labels, latch access, 6 mm cable depth and strain relief. Fit dummy flex tails with the intended stiffener length. Check both the short R1 gap and the close R2/R4 latches. Inspect R4 and R5 under intervening sensors. Watch the nearest post while moving R4 through its installation path. Record actual cut lengths including both inserted ends.
- Compare magnet polarity, rest counts, fully pressed counts and releases at supports and midspans. Repeat with adjacent keys held. Measure movement of board relative to switch plate under playing loads, especially over the longest gaps. If the frame flexes or causes false notes, add insulated support clear of the flex lanes and components before proceeding.
- Dry-fit the 15 mm encoder knob, stem, retention hardware and nearby M2 heads. Press while turning. No contact with the case through the full stroke. For the alternate switch, measure clearance to the frame, terminal insulation, lead diameter and strain relief at W1/W2. The front-panel adapter depends on the chosen switch.
- Check actual part drawings against the library warning list. Confirm the module revision, U2 symbol, U4 height and capacitive load, J31 header key, cable exit, PCB stackup, plating, solder mask and assembly access. Qualify powered-off I/O and relative rail timing on a limited test fixture before populating an instrument. A failed check blocks release.

## Instrumentation and sequence

Use a current-limited bench source, inline current logging, DMM, oscilloscope with differential audio measurement, thermocouples, MIDI timestamp logger and a synth with audio return. Record the PCB revisions, firmware hash, harness lengths, supply limit and ambient with every run. Disconnect power before any cable changes.

1. Verify polarity and end-to-end harness continuity. Check J8.1 to A1.39 and U4.1, J8.2 to both grounds and U4.2, and U4.3 to each ribbon's two power contacts. A1.38 must be isolated from U4.3. Fit one Seed. For the remote build insulate J31.38. Confirm the switch interrupts only the fused positive supply. Leave J10 open, J9 and J11 unplugged, USB disconnected.
2. Verify the 5 V source and U4 using dummy loads before fitting the Seed. Keep mux inputs defined in the fixture. Inspect startup and shutdown on both rails, with special attention to the independently powered pull-ups and ADC inputs. Check the exact module and peripheral limits. Stop if either domain drives an unpowered device. Firmware cannot prevent this condition.
3. Verify each row in isolation first. Repeat the deck test, adding one row at a time in numerical order. Power off between steps. Use a diagnostic fixture for incomplete assemblies since missing rows can leave analog inputs floating. For the instrument trial connect **all five** rows before booting the V2 image. Verify J8, A1.39, U4.3 and the last Hall supply on each strip. Log startup peaks and ripple with the display active. Investigate supply dips, resets, unexpected heating or a rail lockout before enabling audio.
4. Power up hands off. Capture every sensor's rest, bottom, noise, polarity and release at slow and fast strokes. Use the channel tables for the physical mapping. Check single notes, chords across five rows, repeated notes, sustained holds, voice buttons, menu, bend, vibrato, panic, calibration and each CC. Reject missing, duplicate, stray or stuck events. Compare timestamped output with [the virtual captures](README.md#virtual-instrument). A fault while real notes are held requires a separate bench trial. Stop on any uncommanded event or receiver that fails to silence.
5. Use a known MIDI patch list. At program 0 turn one detent backward and expect 127, then forward to 0. Slowly turn 36 detents forward and back, then repeat at one and two turns per second. Count program changes and confirm exact return. Check direction, missed steps, reversals, moving while pushing and a long press. A push should produce one CC123 per channel, with no repeats while held. With SW1 omitted and R14–16 fitted, expect no encoder messages from movement of the power harness. Never test rail interruption by hot-plugging the flex cables.
6. Use an external synthesizer for sound. Start with line out only. Measure the floating J9 differential signal with a suitable 4 Ω dummy load, then use a wired speaker. Begin at low gain and stay below the modeled 0.5 W monitor case during qualification. Verify the J10 mute, stereo return, clipping, noise and speaker placement. Test J11 separately with a high-impedance receiver, then a separately powered driver and case-mounted actuator. Compare static magnet offsets, dynamic pickup and false notes with each load off, alone and together.
7. At each load log temperatures through equilibrium in the closed shell. Include the Seed converter, U4, U3, a center Hall device, farthest Hall device, power connectors and switch. Compare with the [270-case estimate](power.tsv). Respect part-specific limits and stop before the 85 °C project ceiling or earlier signs of distress. Repeat the MIDI and noise tests after warmup. Keep 2 W disabled.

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
