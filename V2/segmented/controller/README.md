# V2 control deck · ten haptic channels

> **v2.1.2** · [Optional motor positions and motor-free build](../release/haptics.md). Earlier placement and field trials below use the old positions.

[Open PCB](controller.kicad_pcb) · [Schematic](controller.kicad_sch) · [Parts](../parts.tsv) · [Reproduce](../verify.md)

**Prototype only.** The ten drivers fit on the underside of the two-layer controller. The five sensor strips, Seed3 carrier, board outlines, mount holes and row ribbons are unchanged. No separate driver board. Use two removable motor tabs per row support and connect the speaker to the floating J9 pair on the back of the controller.

![Underside viewed from the rear edge. Reading from the left, the right bank appears first.](drivers.png)

## Assembly

[Speaker or temperature-controlled fan](fan.md) · Speaker builds leave J90, U90–92, R490–491 and C490–492 empty. Reserve the accessory budget and leave J9 and the J10 shunt out for the fan build.

The pad with the white index mark is pin 1. Use the actual pad numbers in KiCad to check polarity. The zone labels refer to the player's left and right. **J40 is the supply. J41–J50 are ten separate bridge outputs.** Never ground or common either motor lead. Twist each pair, keep it away from Hall ICs and analog lines, anchor it to the support and leave slack for assembly. The present fit model does not route the leads or check the lid.

| Row | Left driver / pads | Right driver / pads | Bus port and decoder output |
|---|---|---|---|
| 1 | U40 / J41 | U41 / J42 | 0 |
| 2 | U42 / J43 | U43 / J44 | 1 |
| 3 | U44 / J45 | U45 / J46 | 2 |
| 4 | U46 / J47 | U47 / J48 | 3 |
| 5 | U48 / J49 | U49 / J50 | 4 |

- J40.1 takes the regulated 5 V output directly from the S13V20F5 on a dedicated pair. J40.2 is common ground. Use the [rear power board](../rear/README.md). Never connect J40 to J60, RUN or Seed VIN. Verify the haptic rail remains below 5.2 V during hot plug, startup and load release.
- [DRV2605LDGSR](https://www.ti.com/lit/ds/symlink/drv2605l.pdf#page=5) pin 10 takes HAP_5V, pin 6 is deliberately open and EN follows deck 3.3 V. Each driver has 1 µF on REG and 2.2 µF on VDD. Select ceramics with the required effective capacitance after DC bias and temperature derating. C425 is 10 µF at J40. Check ripple, inrush, PWM, braking and the path through the ground plane with real loads. J41–50 pin 1 goes to OUT+ and pin 2 to OUT−.
- U50/U51 are [TCA9548A](https://www.ti.com/lit/ds/symlink/tca9548a.pdf) switches at 0x70 and 0x71. The firmware enables one port at a time to configure each 0x5A driver, then disconnects the branches. The display stays upstream. R400–419 pull up the individual segments at 4.7 kΩ. R420/421 hold RESET high. R422/423 are 1.8 kΩ on SCL/SDA. Check the display and module for extra parallel pull-ups.
- U52/U53 are [74HC238](https://assets.nexperia.com/documents/data-sheet/74HC_HCT238.pdf) decoders. ROW0–2 select a row, SEL0 and its [inversion at U54](https://www.ti.com/lit/ds/symlink/sn74lvc1g04.pdf) select the side. Both banks require a J11 high pulse. J11 is a logic test point. Confirm one selected IN/TRIG pulse per strobe, including during address changes and resets. The [trial profile](../firmware/src/clunk.rs) still needs actuator calibration.

## Electrical checks

[Saved KiCad checks](../kicad.tsv) · [Routed lengths](copper.tsv) · [ngspice rise times](i2c.tsv)

KiCad 9.0.8 finds zero errors, opens or schematic mismatches. The controller retains one symbol warning and 10 footprint library warnings. The geometry audit checks all installed pad shapes, centers and drills against library pads. The saved fills use both outer layers. Refill in the native editor and repeat DRC before fabrication. The netlist test checks driver pins, supplies, passives, bus channels, decoder outputs and ten output pairs. Deliberate side and row swaps must fail.

The firmware uses 400 kHz I²C. A lumped ngspice model tests 30–70% release time with both banks isolated and with each port selected. The [Fast-mode limit is 300 ns](https://www.ti.com/lit/an/slva689/slva689.pdf). The model uses summed PCB lengths, 0.12 or 0.18 pF/mm, 60 or 120 pF additional upstream load, 15 pF per selected device and a 10 Ω switch. With the heavier load the original 2.2 kΩ control reached 336 ns on the isolated bus. The 1.8 kΩ design peaked at 275 ns. Both values were tested separately in ngspice. The ARM emulator uses ideal bus transactions. Check actual harness capacitance, sink current, pull-ups and propagation on the assembled deck.

## Hall interference

See the [optional local shields and printed backplate trial](../shield/README.md). The following results are the unshielded control.

**Both closed-loop runs returned all 90 musical note pairs.** The lower field preserved the serial note timestamps. Neither field was transparent to velocity. These comparisons use the same ARM image, strikes and boot conditions.

| Assumed peak per actuator at 10 mm | Largest injected signal | Velocities changed by one step | Largest Note On shift | Largest Note Off shift |
|---|---:|---:|---:|---:|
| 0.10 mT | 1.8810 mV | 5 of 90 | 0 | 0 |
| 0.20 mT | 3.7620 mV | 9 of 90 | 5.73026 ms | 35 ns |

Compared with the [previous geometry](https://github.com/UnitedCode/keyboard-keyboard/tree/950ad8f/V2/segmented/controller), the peak injection fell 31%, while the note deltas stayed identical. Relative to the motor-off trace, [0.10 mT](half-field-controls.tsv) changed three pitch bend values by up to 76 of 16,383 steps. [0.20 mT](note-controls.tsv) changed four bends by up to 77 steps and one modulation value by one.

At 0.20 mT, channel 1 pitch 66 went from first to sixth in the second chord's serial transmission. Its Note On changed from 227.050274 to 232.780534 ms. Serial order can amplify a small threshold change. This difference does not measure the latency of the internal synth. The host sweep below uses frame timestamps, so use the ARM traces for serial timing.

![Predicted added counts at all 100 sensors](hall-map.svg)

[ARM control](../arm.txt) · [Injected ARM trace](magnetic-arm.txt) · [Note changes](note-deltas.tsv) · [Half-field trace](half-field-arm.txt) · [Half-field changes](half-field-deltas.tsv) · [Sweep](pickup.tsv) · [Mount tolerances](placement.tsv)

The [VG0825001U](https://www.vybronics.com/coin-vibration-motors/lra/v-g0825001u) is rated at 1.2 Vrms, 240 Hz and up to 80 mA at rated drive. Its published specifications do not establish leakage at the sensor. **0.10 and 0.20 mT at 10 mm are test inputs.** A field at 10 mm refers to one motor's peak change along the Hall sensitivity axis, relative to the motors-off calibration. A DC bias already present at calibration can still affect headroom and travel. The model assumes a linear, unsaturated [XL40L](https://www.xlsemi.com/datasheet/XL40-EN.pdf#page=5) at its upper 3.3 V sensitivity of 22.25 mV/mT for interference.

1. The [case solver](../case/check.rs) computes [1,000 center distances](../case/coupling-mm.tsv) from the tilted geometry. Each contribution scales as (10 mm / distance)³. The [placement sweep](placement.tsv) adds the strongest one through ten contributions at every sensor, bounds every subset and subtracts the existing [neighbor, wiring and speaker allowance](../case/field.tsv) from the 20-count drift budget. It also tries exponents 2 and 4, and contracts every distance as a conservative error bound. This is a sensitivity study. Real near-field orientation, magnets, screws, motor leads and key movement need measurements.
2. In [Virtual Daisy](../arm.rs) the actual firmware GPIO strobes excite modeled motors, which feed back into subsequent ADC reads. The signal starts at peak, lasts 15 ms at full envelope and then halves every 80 ms. A new strike resets that channel. The timing is deliberately conservative and does not reconstruct the driver's ROM waveform. The Rev4 processor proxy runs the haptic image with the Seed3 harness model. It checks MIDI, sensor scans, sound, display traffic, 100 setup writes and the expected 30 zone triggers.
3. The separate [host sweep](../magnetic.rs) exercises all 100 switch states including the control positions with the firmware filters, hysteresis, calibration and debounce. It replays recorded strobes at four starting phases on a 1 ms grid. Additional tests impose a 15 ms unidirectional change from all ten motors at once. That step is a fault stimulus. It is intentionally different from the alternating drive. Only the actuator contribution enters the ADC in these comparisons. Other source estimates are added separately for the 20-count check.

With the [revised tab positions](../case/placement.md), HE48 on row 4 limits the combined budget. At 0.20 mT, ten aligned contributions add 4.67 counts there. With the speaker at the factory grille, the largest combined estimate is 9.50 counts at a different position. HE63 has the shortest individual distance at 10.98 mm. The all-motor 20-count limit is about 0.727 mT per motor at 10 mm. Shortening each separation by 1 mm reduces that estimate to 0.558 mT. **That limit does not protect a key already near actuation.**

At 0.20 mT the four-phase replay passed the full-stroke and 145-count partial-touch checks. The idle alternating test passed too. At that same partial touch, five counts below threshold, the aligned step went from 12 unintended activations to zero at nominal geometry. The [four mounting offsets](corners.tsv) still produced one to six unintended activations at 0.20 mT and none at 0.10 mT. The [distance stress test](mount-sensitivity.tsv) gives two at 0.20 mT when every gap shrinks by just 0.05 mm. The idle step at 8 mT triggered nine positions as a positive control. These are sensitivity tests across 100 positions.

## Bench gates

1. Check the [power sequence](../bench.md) and continuity with no cell installed. Use a dummy supply on the guarded branch. Confirm polarity, rail isolation, J11 held low at reset and no simultaneous bus selection. Scope the farthest bus and trigger endpoints and correlate each output with its pad label.
2. With the final support, screws and keys, measure all rest and bottom counts before and after fitting unpowered motors. Calibrate hands off. Record a three-axis field map at 10 mm and at the Hall faces with single clicks, braking, repeats and ten-zone chords. Start with HE48, HE49, HE62, HE63 and HE75. Compare against a remote motor on the same leads and a dummy load to separate mechanical, magnetic and conducted effects.
3. Repeat with the speaker on, keys held near both thresholds and slow releases. Log raw and filtered readings, peak drift, velocity, note order and missing, stray or stuck events. Use 0.10 mT per motor at 10 mm as a provisional screening target only. Require less than 20 combined counts and no unintended events under the measured tolerances. Move or isolate the offending tab and repeat if it fails. Avoid suppressing scans during clicks, which could hide a second played note.
4. Verify actual peak current, pulse energy, driver temperature, closed-case heat and strain relief. The earlier [thermal estimates](../battery/README.md) assume 150 mW per active channel and do not resolve the revised PCB's hot spots. Confirm installed leads and case lid clearance before ordering boards.
