# Keyboard Keyboard V2 · segmented instrument

**Five rigid row PCBs and one rear control PCB.** The [remote Seed option](seed/README.md) moves the module onto a separate carrier sized for the Model M daughterboard pocket. For the daughterboard build, leave the deck module off and fit one Seed on the carrier. The six-board version can also take the Seed directly. No bending or speaker extension. V1 is unchanged.

[Screw and cable map](mounts.svg) · [Mount locations](seats.tsv) · [Board angles](assembly.svg) · [Rigid 3D fit](assembly.stl) · [Full-scale print](fit.svg) · [Assembly list](parts.tsv) · [First article plan](bench.md) · [Virtual test results](#virtual-instrument) · [Firmware](firmware/src/main.rs)

[January sourcing plan for 100 instruments](sourcing/README.md) · [Pilot and production quantities](sourcing/quantities.tsv) · [Supplier quote request](sourcing/rfq.md)

![Six separate boards, exploded for visibility](six.png)

**Engineering prototype. Hold fabrication.** Verify the physical stack, source current and hot-case margins below. The KiCad views show separated boards with extra space for visibility, simplified switches, and no harness. The module is omitted. Use the 1:1 print for actual spacing.

| KiCad 9 project | Keys | Depth, mm | Tilt | Controller socket | Address table |
|---|---:|---:|---:|---|---|
| [Controller](controller/controller.kicad_pro) | 12 pots + SW1 | 50.239 | +11.851° | J21–25 | [Schematic](controller/controller.kicad_sch) |
| [Row 1](row-1/row-1.kicad_pro) | 21 | 19.20 | +4.239° | J21 | [Channels](row-1/channels.tsv) |
| [Row 2](row-2/row-2.kicad_pro) | 22 | 19.20 | −0.090° | J22 | [Channels](row-2/channels.tsv) |
| [Row 3](row-3/row-3.kicad_pro) | 18 | 19.20 | −4.417° | J23 | [Channels](row-3/channels.tsv) |
| [Row 4](row-4/row-4.kicad_pro) | 20 | 19.20 | −8.746° | J24 | [Channels](row-4/channels.tsv) |
| [Row 5](row-5/row-5.kicad_pro) | 19 | 28.900 | −13.076° | J25 | [Channels](row-5/channels.tsv) |

Use all five strip projects in this directory. The historical two-row fixture has a different mount pattern. Open each project separately. References are local to each PCB. The [parts table](parts.tsv) lists all footprints including mounting holes and both possible module sites. Order one Seed for the instrument. J11 is a pair of wire pads. Keep the repository intact for shared symbols, models and firmware modules.

![Rigid tangents, mounting holes and ribbon paths](assembly.svg)

## Fit and interconnects

The original developed envelope is 447.040 × 162.814 mm. All six 1 mm boards are full width. Four-layer row boards use ground and 3.3 V internal planes. The six-layer controller uses ground, 3.3 V, VIN and ground internally. The [fit check](fit.rs) compares all 100 switch centers, 100 sensor centers, 12 pots, J1–J5 and A1 to the original V2 datums. It poses each exported mesh rigidly at the [Mod Mmm center radius](https://github.com/dcpedit/mod-mmm#the-build-stack) of 272.135 mm, normalizing KiCad's 0.91 mm core export to 1 mm. The [closest modeled gap](fit.tsv) is 1.322 mm between rows 2 and 3. The front notches and rounded outer corners remain.

### Mounting without a steel backplate

Use a custom nonmagnetic frame with **nine M2 seats per strip and 17 on the deck**. Each 2.2 mm unplated hole takes a low-profile screw. Allow up to 4 mm diameter for both the insulated head and the mating post. Keep metal off the traces. Install screws before fitting the switches. Do not countersink the 1 mm laminate. Use clearance in the frame or floating nuts to accommodate the long hole pattern. Try a full-length blank before fixing the post locations.

![Mounting points and matching cable labels viewed from underneath](mounts.svg)

The [seat coordinates](seats.tsv) include local dimensions measured right and forward from each board's rear left bounding corner, looking from the keys. The frame columns use KiCad X, Y toward the rear and Z toward the keys. The central neutral tangent at Y = 121.231855 has Z = 0. Each seat touches the underside at the given Y and Z. Tilt the entire seat and screw axis with its board. The arc is a provisional key layout reference. No steel sheet is required. The separate Seed carrier retains its Mod Mmm pocket holes.

The [mechanical check](frame.rs) measures the installed holes against 14 mm square switch bases, via and pad locations, straight traces, board edges and component outlines. Maximum horizontal spacing is 67.40 mm on the strips and 63.90 mm on the deck. Each strip has a post within 5 mm of each end. Minimum modeled clearance from a centered 4 mm head to a switch or component is 0.439 mm. Confirm hardware tolerances, upper switch housings and driver access. Support the switch plate separately and measure deflection at midspan. This is a clearance model. Frame stiffness and load capacity are unverified.

The STL contains the bare PCBs only. Allow up to 1.157 mm departure from the nominal arc on the controller and 0.683 mm at the row 5 lip. Keep each set of seats coplanar. Check the shell, underside protrusions, jack access, magnet alignment and knob travel. A local underside Seed needs a deeper pocket.

### Row connectors

![Underside with five row sockets and five deck sockets](bottom.png)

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
- **Power-switch build** — Omit SW1 and retain all three 4.7 kΩ pull-ups. The [two 3 mm unplated wire holes](wires.png) marked SW are W1 and W2, 7 mm apart. Fit a separate, insulated, latching SPST switch on a case or plate adapter. Route fused low-voltage DC positive through W1 to the switch, then back through W2 to J8 pin 1. The ground lead goes directly to J8 pin 2. Use a DC-rated switch and insulated leads rated for the supply and inrush. Secure the harness and protect insulation from the holes. Keep the supply wiring completely separate from SW1. Opening J8 power does not disconnect a separately powered haptic driver.

AM15 X0, X1 and X2 read A, B and push through the second wiper ADC. Common, S2 and both metal tabs connect to ground. The [decoder](firmware/src/corner.rs) filters transitions, counts two edges per detent (36 detents, 18 pulses), rejects diagonal jumps and requires eight stable push samples. The signals share the 1 kHz scan. The [rotation sweep](rotation.tsv) tested 16 starting phases in both directions, with 125 µs contact sampling skew, with and without a 1 ms bounce. All 36 detents registered through 240 rpm. The bounce model missed steps at 300 rpm and produced some reversals at 480 rpm. These are synthetic cases. The sweep measures decoding only and excludes MIDI transmission. Confirm switch contact reliability at 3.3 V and measure the long traces under audio load.

## Virtual instrument

[KiCad checks](kicad.tsv) · [Footprint audit](pads.tsv) · [Electrical results](virtual.txt) · [Per-key transitions](presses.tsv) · [ARM normal boot](arm.txt) · [ARM moving keys at boot](moving.txt)

[Encoder MIDI](arm.mid) · [Power-switch option MIDI](moving.mid) · [Paired notes](notes.tsv)

Both 709 ms trials used the same compiled firmware with a direct Seed connection. The longest interval between live scans was 1.000271 ms. The largest spread from first to last Note On in a ten-note group was 8.640 ms on the simulated serial link. Each MIDI file reproduces the captured bytes with timestamps rounded to 0.5 ms. These short files exercise the controls and chords, with no recorded sound.

| Trial | Observed MIDI |
|---|---|
| Encoder installed | Turning one detent each way moved program 2 → 3 → 2. A single press sent CC123 to all 16 channels. |
| SW1 omitted, simulated moving keys at startup | No encoder messages. Forcing ADC readings to 1.65 V at 520 ms of live scanning sent CC123 to all 16 channels. No further notes appeared before the trial ended. |

The fault came after the note groups while the processor remained powered. CC123 requests All Notes Off and can leave sustained notes sounding. Test a real receiver with sustain held. The rail test does not simulate physically switching off the supply.

- KiCad 9.0.8 found zero ERC or DRC errors, opens or schematic parity issues across the six core boards and the optional seventh carrier. The core has 116 footprint warnings and one symbol warning (U2). The carrier has one footprint warning. The audit matched 1,768 pad and hole entries across 574 footprints to local libraries by type, number, local center, size, drill and angle modulo 180° after accounting for the back side. Mask, plating, courtyards, vendor tolerances, symbol semantics and ordered packages need review.
- [The network runner](instrument.rs) checks five actual ribbons in the schematic model, rejects reversed wiring and a row swap, exercises all 100 Hall channels individually and in ten-key groups, and drives the 12 wipers through low, mid and high. Rest is 1.02 V. A 785.714 mV drop over 6 ms models a strike, with 6 ms hold and 6 ms return. Both nominal and ±16 mV common pickup tests yielded 100 matched transitions with zero strays or stuck keys. A 90 mV stroke triggered none. These tests count all sensors including controls.
- The RC approximation uses a recovered source at each visit, 1 kΩ source resistance, 4.7 nF filter, two 100 Ω switches, previous bank voltage, and 70–110 pF lumped load. The remote test adds 60 pF. It excludes charge injection, nonlinear sensor recovery, PCB extraction and radiation. The EC11 test uses 4.8 kΩ and 125 pF plus the harness load. It also checks bounce, reversal, an illegal quadrature jump and a held push. The host test uses 10 µs settling and the firmware's filters, calibration tables and transition code.
- [Virtual Daisy](arm.rs) runs the compiled V2 Cortex-M7 image with a Rev4 profile. GPIO transitions address the netlist-derived network. The test supplies analog values at actual virtual ADC reads, captures UART output and J11 edges, feeds a 440 Hz stereo signal and checks OLED traffic and CPU fault registers. Each run covers 64 boot scans, nine groups of ten notes and the ten controls. These ARM traces were recorded before the mounting revision. The schematic circuits and firmware are unchanged. The network checks were repeated on the revised exports. Both runs returned 70 melodic and 20 drum note-ons, all 90 releases, 12 initial CC assignments, volume movement, program changes, bend in both directions, vibrato and all-channel panic. The splash runs longer than this trial. Display readability, DIN electrical timing and physical latency remain untested.
- A moving-key startup with mean calibration lost 20 releases. [Median calibration](firmware/src/calibration.rs) recovered all 90 in the repeat. Keep keys released during power-up. A held key spanning most of the 64 frames can still bias the baseline. Manual recalibration skips large deviations so the recalibration key cannot ordinarily set its own pressed value as idle.

## Power, heat, sound and feedback

[Power sweep](power.tsv) · [Hall estimates](hall.tsv) · [Split-supply model](power.rs) · [Haptic driver trial](../two-row/haptics.md)

**Power the complete instrument at J8 only.** The fused 5 V class harness feeds A1 VIN, U2, the speaker amplifier and a dedicated [Traco TSR 1-2433](https://www.tracopower.com/products/tsr1.pdf) 1 A converter on the controller. U4 supplies the 3.3 V plane, including all five rows and encoder pull-ups. Controller A1.38 is disconnected. Insulate J31.38 on the remote carrier. Disconnect the Seed from the instrument for USB service. Never use the wider Seed-only VIN range on this board.

The [DRV5053RA](https://www.ti.com/lit/ds/symlink/drv5053.pdf) array budgets 270 mA typical and 360 mA hot at 3.3 V. The [model](power.rs) adds 50/100 mA for other loads, 5 mA for extra muxes and 2.11 mA for the three encoder contacts closed. U4 supplies about 327/467 mA. Seed self-load is 200/400 mA at 3.3 V equivalent. Both converters use assumed 90/80% efficiency. The model counts delivered audio energy inside the case and excludes external haptic power. It uses 50 mW for MIDI, ignores muted amp draw and budgets 40 mW plus output divided by 80% or 82% for active audio. Local rises use assumed 40 K/W per converter, 115 K/W for U3 and 333.2 K/W for a Hall sensor.

| Remote Seed, 40 °C ambient, 5 K/W enclosure | Input | Seed VIN | Heat | Seed regulator | U4 | U3 |
|---|---:|---:|---:|---:|---:|---:|
| Typical, muted | 388 mA | 5.105 V | 1.985 W | 52.9 °C | 54.7 °C | 49.9 °C |
| Typical, 0.5 W audio | 519 mA | 5.094 V | 2.650 W | 56.2 °C | 58.0 °C | 72.2 °C |
| Stress, muted | 714 mA | 5.060 V | 3.637 W | 71.4 °C | 73.6 °C | 58.2 °C |
| Stress, 0.5 W audio | 847 mA | 5.050 V | 4.302 W | 74.7 °C | 76.9 °C | 80.5 °C |

These estimates assume 5.15 V at source, 0.08 Ω round trip through the fuse, switch and leads to J8, and 0.10 Ω extra to the remote Seed. Characterize a regulated 5 V class supply with 2 A capacity, a 1.25 A time-delay fuse as an initial candidate, and short wiring. Verify actual fuse limits, inrush and high-line behavior. The screen uses 5.0 V minimum at the [Seed](https://docs.daisy.audio/troubleshooting/#breadboarding), 4.75 V at U4, 1.25 A total, 1 A U4 output and an 85 °C project target. At 5.10 V and 0.08 Ω the 0.5 W stress case misses the Seed target by 1.4 mV. At 0.20 Ω it falls to 4.892 V. Reject long leads that miss the target. Do not compensate with a higher-voltage adapter. The 2 W stress model reaches 125.7 °C at U3. Keep J10 open for bring-up and qualify the monitor at low power. There is no hardware volume limiter.

**Partial power remains a release blocker.** AM15 X3 samples deck 3.3 V and row 1 ADC0 X7 samples ground. Boot requires valid references through calibration. A live failure latches scanning off, drops J11, flushes the pending queue and requests CC123 on every channel. Power-cycle with keys released to rearm. This detects some failures while the Seed is alive. It cannot guarantee shutdown on power loss, detect every missing ribbon, prevent GPIO backfeed or protect against excessive voltage. The [separate supervisor experiment](../../circuits/experiments/power-fault-guard/README.md) used different hardware. Check sequencing, return currents, GPIO and ADC limits, rail ripple and MIDI behavior with notes held. The [earlier thermal study](../analysis/README.md) applies to the single-board prototype.

The [PAM8302A](https://www.diodes.com/datasheet/download/PAM8302A.pdf) on the deck drives **only a wired speaker**. J9 pin 1 is OUT−, pin 2 OUT+. Both float relative to ground. Use a passive 4 Ω load. Leave J10 open to shut down, shunt to run. An ngspice linear model using the actual 270 kΩ summing resistors and 100 nF capacitors, 10 kΩ input and 15× differential gain predicts 0.267 W for identical 440 Hz, 1 Vrms channels. Opposite phases cancel. This excludes switching, distortion and clipping. Firmware sends MIDI and passes external stereo audio through to J2 and the monitor. Use a synth return at J1 to hear notes locally. There is no onboard voice synthesizer.

J11 is a logic output for a separately powered haptic driver. Pad 1 is PB5 through 1 kΩ, pad 2 ground. Coincident strikes merge into one pulse of about 1 ms. The driver must produce its own actuator waveform. The model reached 3.264 V into 1 MΩ and 200 pF. Neither the actuator nor its magnetic leakage or feel has been tested.

The tilted-row dipole screen sums all 99 other keys, 0.01 mT wire pickup and 0.0135 mT assumed speaker AC leakage at 100 mm. Peak modeled change is 10.77 counts against a provisional 20-count allocation. Verify actual magnet polarity, effects of frame materials and fasteners, speaker and haptic placement, ADC noise and pickup while playing.

## Bench sequence

1. Check both print rulers, cut each outline separately and try all seats and cables in the actual case. Include the [carrier template](seed/fit.svg) when moving A1. Confirm guide diameters and USB access.
2. With power off check every harness and absence of rail shorts. Use the switched and externally fused J8 harness described above. Check that A1.38 is isolated from U4 output and verify J31.38 is insulated. There is no onboard source selection or reverse protection. Keep USB disconnected while assembled.
3. Bring up the deck muted on a current-limited supply. Check rails, then add rows individually with power off between changes. Fit row 1 first for the low reference. Check firmware with all five connected and reboot with hands off. Record each sensor's rest and bottom counts, signed stroke, timing and releases. Check crossed ribbons only in simulation.
4. Compare MIDI captures to the ARM traces. Sweep all controls and repeat rapid chords, held notes, panic, power cycles and warm starts. Measure audio differentially at J9. Log temperatures through equilibrium in the closed case. Repeat with speaker and haptics disabled, then individually and together. Follow the [bench trial](../two-row/bench/README.md) for measurement methods, using the V2 mapping here.

See the [first article checklist](bench.md) and [reproduction instructions](verify.md). No manufacturing files have been released.
