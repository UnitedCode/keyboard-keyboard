# Keyboard Keyboard V2 · segmented instrument

**[Rear I/O, battery charging and play](rear/README.md)** · [KiCad project](rear/rear.kicad_pro) · [SolidCraft assembly](case/solidcraft.md) · [Power and heat](rear/play.tsv) · [Plug transitions](rear/handoff.tsv). This eight-board revision supersedes the earlier battery harness, converter placement and deck jack population in the drawings below. Use the rear wiring table for the current build.

**[SparkFun COM-09151 fit](case/README.md#occupied-space)** · The deck drives one 8 Ω speaker directly at J9. The revised battery position clears the factory grille. Confirm basket and clip clearance, Hall pickup and the [flat battery thermal interface](battery/README.md#flat-thermal-interface) before fabrication.

**[Printed backplate and shield trial](shield/README.md)** · [Factory grille position](case/README.md#occupied-space) · [Openings](shield/windows.svg). Prototype a single row before populating all ten haptic channels.

**Five flat key rows, a control deck, a [Seed3 daughterboard](seed/README.md) and a [rear power and audio board](rear/README.md).** The firmware generates its own sound. No computer, audio return or external synthesizer is required. [System map](wiring.svg) · [Hear the engine](listen.wav) · [Standalone wiring and limits](standalone.md). V1 is unchanged.

![Seed3 carrier with rear USB-C and protected power](seed/seed.png)

**[Ten onboard haptic drivers and Hall testing](controller/README.md)** · [PCB](controller/controller.kicad_pcb) · [Schematic](controller/controller.kicad_sch) · [Interference map](controller/hall-map.svg). [Shifting the ten actuator tabs](case/placement.md) reduced peak modeled pickup by 32% with the same key assignments. HE48 limits the unshielded motor budget. The actuator's actual field is unknown. Test light touches as well as full presses.

![Rear edge of the control deck with two banks of five drivers](controller/drivers.png)

**[Battery and paired row haptics](battery/README.md)** · [Placement](case/plan.svg) · [Trigger timing](battery/timing.svg) · [Pulsed load results](battery/pulses.tsv). Each musical key selects the closer motor on its row. With repeated chords, 15 ms drive windows, 100 mW audio, 40 °C ambient and weak cooling, the model predicts 50.7 °C at the pack with a 10 K/W path to the floor and 60.4 °C if that path is lost. The flat Enepower LIPB-103450-1S1P-22E and ten motor envelopes clear the sampled lower shell. The lid, mounts, driver operation, harness, actual thermal paths, protection, Hall pickup and feel still require physical verification. Hold fabrication.

The [separately regulated deck supply](power.md) raised the minimum modeled voltage from **4.806 V to 5.134 V** during the same standalone performance. The ten-zone model includes both logic banks on the deck and powers the motors separately from the guarded branch. [Playback plot](replay.svg) · [Power qualification before fabrication](bench.md#supply-checks)

[Screw and cable map](mounts.svg) · [Mount locations](seats.tsv) · [Board angles](assembly.svg) · [Rigid 3D fit](assembly.stl) · [Full-scale print](fit.svg) · [Assembly list](parts.tsv) · [First article plan](bench.md) · [Virtual test results](#virtual-instrument) · [Firmware](firmware/src/main.rs)

[January sourcing plan for 100 instruments](sourcing/README.md) · [Pilot and production quantities](sourcing/quantities.tsv) · [Supplier quote request](sourcing/rfq.md)

![Six separate boards, exploded for visibility](six.png)

**Engineering prototype. Hold fabrication.** Verify the physical stack, source current and hot-case margins below. The KiCad views show separated boards with extra space for visibility, simplified switches, and no harness. The six-board view omits the remote carrier and rear PCB. Use the 1:1 print for actual spacing.

| KiCad 9 project | Keys | Depth, mm | Tilt | Controller socket | Address table |
|---|---:|---:|---:|---|---|
| [Controller](controller/controller.kicad_pro) | 12 pots + SW1 | 50.239 | +11.851° | J21–25 | [Schematic](controller/controller.kicad_sch) |
| [Row 1](row-1/row-1.kicad_pro) | 21 | 19.20 | +4.239° | J21 | [Channels](row-1/channels.tsv) |
| [Row 2](row-2/row-2.kicad_pro) | 22 | 19.20 | −0.090° | J22 | [Channels](row-2/channels.tsv) |
| [Row 3](row-3/row-3.kicad_pro) | 18 | 19.20 | −4.417° | J23 | [Channels](row-3/channels.tsv) |
| [Row 4](row-4/row-4.kicad_pro) | 20 | 19.20 | −8.746° | J24 | [Channels](row-4/channels.tsv) |
| [Row 5](row-5/row-5.kicad_pro) | 19 | 28.900 | −13.076° | J25 | [Channels](row-5/channels.tsv) |

Use all five strip projects in this directory. The historical two-row fixture has a different mount pattern. Open each project separately. References are local to each PCB. The [parts table](parts.tsv) lists all footprints including mounting holes and both possible module sites. Order one Seed3 for the instrument. Deck A1 is a harness landing only. J11 monitors the trigger. J40 takes RUN from rear J63 and J41–50 go to the actuators. Keep the repository intact for shared symbols, models and firmware modules.

![Rigid tangents, mounting holes and ribbon paths](assembly.svg)

## Fit and interconnects

The original developed envelope is 447.040 × 162.814 mm. All six 1 mm boards are full width. Four-layer row boards use ground and 3.3 V internal planes. The six-layer controller uses ground, 3.3 V, VIN and ground internally. The [fit check](fit.rs) compares all 100 switch centers, 100 sensor centers, 12 pots, J1–J5 and A1 to the original V2 datums. It poses each exported mesh rigidly at the [Mod Mmm center radius](https://github.com/dcpedit/mod-mmm#the-build-stack) of 272.135 mm, normalizing KiCad's 0.91 mm core export to 1 mm. The [closest modeled gap](fit.tsv) is 1.322 mm between rows 2 and 3. The front notches and rounded outer corners remain.

### Mounting without a steel backplate

Use a black 3D-printed nonmagnetic polymer backplate with **nine M2 seats per strip and 17 on the deck**. Each 2.2 mm unplated hole takes a low-profile screw. Allow up to 4 mm diameter for both the insulated head and the mating post. Keep metal off the traces. Install screws before fitting the switches. Do not countersink the 1 mm laminate. Use clearance in the frame or floating nuts to accommodate the long hole pattern. Try a full-length blank before fixing the post locations.

![Mounting points and matching cable labels viewed from underneath](mounts.svg)

The [seat coordinates](seats.tsv) include local dimensions measured right and forward from each board's rear left bounding corner, looking from the keys. The frame columns use KiCad X, Y toward the rear and Z toward the keys. The central neutral tangent at Y = 121.231855 has Z = 0. Each seat touches the underside at the given Y and Z. Tilt the entire seat and screw axis with its board. The arc is a provisional key layout reference. No steel sheet is required. The separate Seed carrier retains its Mod Mmm pocket holes.

The [mechanical check](frame.rs) measures the installed holes against 14 mm square switch bases, via and pad locations, straight traces, board edges and component outlines. Maximum horizontal spacing is 67.40 mm on the strips and 63.90 mm on the deck. Each strip has a post within 5 mm of each end. Minimum modeled clearance from a centered 4 mm head to a switch or component is 0.439 mm. Confirm hardware tolerances, upper switch housings and driver access. Support the switch plate separately and measure deflection at midspan. This is a clearance model. Frame stiffness and load capacity are unverified.

The STL contains the bare PCBs only. Allow up to 1.157 mm departure from the nominal arc on the controller and 0.683 mm at the row 5 lip. Keep each set of seats coplanar. Check the shell, underside protrusions, jack access, magnet alignment and knob travel. Leave the deck module off.

### Row connectors

![Connector layout before driver population, five row sockets and five deck sockets](bottom.png)

Use five [Hirose FH12 bottom-contact](https://www.hirose.com/product/p/CL0586-0704-0-55) 12-way 0.5 mm pitch links. Both ends are underneath. The deck sockets face the rows, rotated 180°. Use same-face contacts, no twist, and verify **row J1 pin n to deck pin 13 − n** before applying power. Both 3.3 V pins and all returns must connect. Fit 0.30 mm contact ends compatible with the socket drawing. Match the underside R1–R5 labels on both ends. All five links run straight across the width coordinate with no crossovers. From underneath with the rear edge up, the deck sockets read **R2, R4, R3, R1, R5** from left to right. R2 and R4 are the closest pair at 12.5 mm center spacing. Insert and lock the cables while both sides of each board are accessible, then seat the strips without pulling the latches.

The first strip's J1 moved 8.65 mm toward the player. This increases its center spacing from 11.233 to 19.883 mm. Leave the five cable lanes open through the frame, with 7 mm width and at least 6 mm depth below the local board underside. The closest post edge is 1.05 mm outside the R4 lane. Keep wider boss bases and strain relief out of this space. Allow separate access for latches and connector bodies.

| Cable | Deck | Center pitch, mm | Modeled path between mouths, mm | Depth below PCB, mm |
|---|---|---:|---:|---:|
| R1 | J21 | 19.883 | 11.536 | 2.322 |
| R2 | J22 | 31.798 | 23.530 | 2.548 |
| R3 | J23 | 52.348 | 44.304 | 2.917 |
| R4 | J24 | 72.907 | 65.658 | 4.396 |
| R5 | J25 | 93.476 | 86.633 | 4.820 |

**Measure before ordering flex.** The [route estimates](ribbons.tsv) exclude inserted lengths and manufacturing allowance. The [sampled cable centerlines](flex-paths.tsv) use the same frame coordinates as the seats. The model assumes a mouth 4.4 mm from footprint origin, cable center 1 mm below the solder side, 2 mm straight beyond each mouth and a 0.30 mm thickness envelope. It fits a smooth curve tangent to the tails with a further 1.2 mm drop for R4 and R5 under intervening components. The tightest modeled radius is 5.52 mm on R1. R4 and R5 have at least 2.02 mm modeled clearance to sensor envelopes assuming 1.65 mm component height and 0.3 mm lateral allowance beyond the lane. Confirm insertion, exposed contacts, stiffener length, bend radius, abrasion and slack with a real cable supplier and mock-up. R1 may need a custom short flex.

| Row J1 | 1 | 2–3 | 4 | 5–7 | 8 | 9–11 | 12 |
|---|---|---|---|---|---|---|---|
| Signal | GND | 3.3 V | GND | SEL0–2 | GND | ADC0–2 | GND |
| Deck J21–25 | 12 | 11, 10 | 9 | 8–6 | 5 | 4–2 | 1 |

Each row has three always-enabled SN74LV4051A switches. AM16–18 select the row together using A1 pads 5, 4, 3. A1 pads 8–10 select the channel on all rows and pot muxes. The Seed sequentially samples three returns at pads 22–24 and both pot banks at 25–26. Unused inputs are grounded. The old U1 decoder and shared A11 route are gone. The [V1 issue review](../README.md#revision-review) records the earlier wiring, heat and connector problems.

## Top-left control

[Print just this corner](corner.svg) at 100% on Letter or A4. The upper drawing is actual size. The lower detail is enlarged.

![Approximate 15 mm push knob and two wire holes](encoder.png)

The [Alps Alpine EC11E18244AU](https://tech.alpsalpine.com/e/products/detail/EC11E18244AU/) at SW1 uses the [Mod Mmm top-left key datum](https://github.com/dcpedit/mod-mmm/blob/228b78df25835c51398d56bd28dee304df039c78/pcb/pcb.kicad_pcb). From the top-left bounding corner it sits at (14.478, 20.158055) mm. The pad A origin is offset from the shaft. The [scale print](fit.svg) marks the center and the 15 mm knob envelope. Verify the 20 mm shaft height, knob skirt, 0.5 mm push travel, solder tabs, nearby M2 heads and Model M plate opening. The render uses an approximate knob and body.

- **Encoder build** — Fit SW1 and R14–16. Rotation changes the melody program 0–127 with wraparound, one step per detent. The existing three voice buttons also set the current program. Each program change releases notes on that channel. Push sends MIDI CC123 on all 16 channels. These assignments are firmware choices. Check the direction and behavior with the target synthesizer.
- **Power-switch build** — Omit SW1 and retain all three 4.7 kΩ pull-ups. The [two 3 mm unplated wire holes](wires.png) marked SW are W1 and W2, 7 mm apart. Fit a separate, insulated, latching SPST switch on a case or plate adapter. Route the fused 1S lead through W1 to the switch, then back through W2 to the guard input. The guarded output feeds J40 and the boost input. Only boosted 5 V reaches J32. Use a common return. Use a DC-rated switch and insulated leads rated for the supply and inrush. Secure the harness and protect insulation from the holes. Keep the supply wiring completely separate from SW1. Use a rear master switch with the encoder fitted.

AM15 X0, X1 and X2 read A, B and push through the second wiper ADC. Common, S2 and both metal tabs connect to ground. The [decoder](firmware/src/corner.rs) filters transitions, counts two edges per detent (36 detents, 18 pulses), rejects diagonal jumps and requires eight stable push samples. The signals share the 1 kHz scan. The [rotation sweep](rotation.tsv) tested 16 starting phases in both directions, with 125 µs contact sampling skew, with and without a 1 ms bounce. All 36 detents registered through 240 rpm. The bounce model missed steps at 300 rpm and produced some reversals at 480 rpm. These are synthetic cases. The sweep measures decoding only and excludes MIDI transmission. Confirm switch contact reliability at 3.3 V and measure the long traces under audio load.

## Virtual instrument

[KiCad checks](kicad.tsv) · [Footprint audit](pads.tsv) · [Electrical results](virtual.txt) · [Per-key transitions](presses.tsv) · [ARM normal boot](arm.txt) · [ARM moving keys at boot](moving.txt)

[Encoder MIDI](arm.mid) · [Power-switch option MIDI](moving.mid) · [Paired notes](notes.tsv)

The [test fixture](arm.rs) uses the carrier path with 60 pF extra per return. The normal trial has silent audio input. The other trial mixes stereo AUX and a held DIN note before injecting a sensor supply fault. See [Cortex-M capture](standalone.wav), [normal trace](arm.txt) and [fault trace](moving.txt). The .mid files contain serial events only.

| Trial | Observed MIDI |
|---|---|
| Encoder installed | Turning one detent each way moved program 2 → 3 → 2. A single press sent CC123 to all 16 channels. |
| SW1 omitted, simulated moving keys at startup | No encoder messages. Forcing ADC readings to 1.65 V at 520 ms of live scanning sent CC123 to all 16 channels. No further notes appeared before the trial ended. |

Both ARM runs returned 70 melody and 20 percussion note pairs across nine ten-note groups. Maximum spacing between the first and last serial Note On of a group was 9.662 ms. The longest scan interval was 1.005425 ms. These timings describe the simulated processor and UART. They do not measure key-to-sound latency.

Each run captured 34,018 stereo frames and ended with 400 silent frames. With AUX silent the internal synth reached 0.08838 full-scale RMS over the measurement interval. Both runs used the lower half of the OLED, sent 100 driver setup writes and triggered the expected 30 zone pulses across nine groups. The [combined replay](monitor.txt) applies the audio and trigger times of both runs to the original and regulated deck supplies. The [new regulator](power.md) also passed the 4.75 V source test at full continuous load. The [fault run audio](moving.wav) includes a held DIN note and stereo AUX before the forced sensor fault.

The fault came after the note groups while the processor remained powered. CC123 requests All Notes Off and can leave sustained notes sounding. Test a real receiver with sustain held. The rail test does not simulate physically switching off the supply.

- KiCad 9.0.8 found zero ERC or DRC errors, opens or schematic parity issues across the six core boards and the Seed3 carrier. The core has 116 footprint warnings and one symbol warning (U2). The carrier has one footprint warning. The audit matched 2,115 pad and hole entries across 663 footprints to local libraries by type, number, local center, size, drill and angle modulo 180° after accounting for the back side. Mask, plating, courtyards, vendor tolerances, symbol semantics and ordered packages need review.
- [The network runner](instrument.rs) checks five actual ribbons in the schematic model, rejects reversed wiring and a row swap, exercises all 100 Hall channels individually and in ten-key groups, and drives the 12 wipers through low, mid and high. Rest is 2.18 V at zero field. A 359.676 mV drop over 6 ms models a strike, with 6 ms hold and 6 ms return. Both nominal and ±16 mV common pickup tests yielded 100 matched transitions with zero strays or stuck keys. A 90 mV stroke triggered none. These tests count all sensors including controls.
- The RC approximation uses a recovered source at each visit, 1 kΩ source resistance, 51 pF filter, two 100 Ω switches, previous bank voltage, and 70–110 pF lumped load. The remote test adds 60 pF. It excludes charge injection, nonlinear sensor recovery, PCB extraction and radiation. The EC11 test uses 4.8 kΩ and 125 pF plus the harness load. It also checks bounce, reversal, an illegal quadrature jump and a held push. The host test uses 10 µs settling and the firmware's filters, calibration tables and transition code.
- [Virtual Daisy](arm.rs) uses the Rev4 profile as a processor and audio proxy. It checks netlist-driven ADC samples, all 90 musical keys, controls, J11 pulses, DRV2605L register writes and SSD1306 traffic. USB runs separately on a host bus fixture. Hardware timing, codec behavior, battery, speaker, actuator and magnetic measurements remain open.
- A moving-key startup with mean calibration lost 20 releases. [Median calibration](firmware/src/calibration.rs) recovered all 90 in the repeat. Keep keys released during power-up. A held key spanning most of the 64 frames can still bias the baseline. Manual recalibration skips large deviations so the recalibration key cannot ordinarily set its own pressed value as idle.

## Power, heat, sound and feedback

[Regulated power design](power.md) · [Power sweep](power.tsv) · [Hall estimates](hall.tsv) · [Split-supply model](power.rs) · [Haptic driver trial](standalone.md#haptic-option)

Use the [Seed3 power path, monitoring limits and battery instructions](standalone.md). The instrument accepts only switched, fused 5 V at J32. J33 feeds J8. Do not power the deck or strips through the Seed.

**Partial power remains a release blocker.** AM15 X3 samples deck 3.3 V and row 1 ADC0 X7 samples ground. Boot requires valid references through calibration. A live failure latches scanning off, drops J11, flushes the pending queue and requests CC123 on every channel. Power-cycle with keys released to rearm. This detects some failures while the Seed is alive. It cannot guarantee shutdown on power loss, detect every missing ribbon, prevent GPIO backfeed or protect against excessive voltage. The [separate supervisor experiment](../../circuits/experiments/power-fault-guard/README.md) used different hardware. Check sequencing, return currents, GPIO and ADC limits, rail ripple and MIDI behavior with notes held. The [earlier thermal study](../analysis/README.md) applies to the single-board prototype.

J1 is a stereo line input. J2 carries the mix of synth and AUX. J9 drives one floating SparkFun COM-09151 via two wires. Leave J10 open for mute, shunt to run. Read the [audio limits](standalone.md) before connection.

J11 strobes the row and side decoders after the ADC scan. Its logic model reached 3.264 V into 1 MΩ and 200 pF. See the [ten-zone trial](battery/README.md#row-feedback-fixture).

The [installed field screen](case/field.tsv) places the wired speaker at the factory grille on the player’s right, nominally at least 41.5 mm from any sensor. Scaling assumed leakage from 0.5 mT at 30 mm by inverse distance cubed, the worst combined change from the speaker, wiring and 99 other keys is 7.18 counts. The [100 mm reference](hall.tsv) gives 3.42 counts. The 20-count allocation must also cover the actuator, power wiring, converters, magnet tolerances and drift. Measure these before freezing the frame.

## Bench sequence

1. Check both print rulers, cut each outline separately and try all seats and cables in the actual case. Include the [carrier template](seed/fit.svg) for the remote A1. Confirm guide diameters and USB access.
2. With power off check every harness and absence of rail shorts. Use the switched and externally fused J32 harness described above. Check that A1.38 is isolated from U4 output and verify J31.38 and J31.39 are insulated. Check U31 and U32 orientation and keep J33 output only. Keep USB disconnected while assembled.
3. Bring up the deck muted on a current-limited supply. Check rails, then add rows individually with power off between changes. Fit row 1 first for the low reference. Check firmware with all five connected and reboot with hands off. Record each sensor's rest and bottom counts, signed stroke, timing and releases. Check crossed ribbons only in simulation.
4. Compare MIDI captures to the ARM traces. Sweep all controls and repeat rapid chords, held notes, panic, power cycles and warm starts. Measure audio differentially at J9. Log temperatures through equilibrium in the closed case. Repeat with speaker and haptics disabled, then individually and together. Follow the [bench trial](../two-row/bench/README.md) for measurement methods, using the V2 mapping here.

See the [first article checklist](bench.md) and [reproduction instructions](verify.md). No manufacturing files have been released.
