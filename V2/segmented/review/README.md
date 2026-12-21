# Keyboard Keyboard V2 · two-layer PCB review

**Prototype only. Hold fabrication.** Open [the Seed3 carrier](../sidecar/sidecar.kicad_pro) or [the deck](../controller/controller.kicad_pcb). [Routing detail in SVG](carrier.svg) · [Assembly list](../parts.tsv) · [Verification](../verify.md)

![KiCad carrier drawing with routed copper and side plug gauge](carrier.png)

## Board changes

- [All seven boards](boards.tsv) use front and back copper only, modeled at 35 µm. Five rigid 1 mm rows were four layers. The 1 mm control deck was six. The 1.2 mm carrier combines Seed3, protected power, USB and stereo I/O. Keep the five ribbons, mounting pattern on the six full-width boards and the original DIN positions. Do not populate the old rear, inlet or standalone Seed PCBs.
- Relative to revision `0fecdda`, the carrier shrank from 176 to 143 mm at the same 52.3 mm depth. H4 moved 33 mm to (165.97, 80.59) mm. Update its support before assembly. Vias per set fell from 1,553 to 1,308. Rectangular board area for 100 sets fell from 7.892 to 7.719 m² before panel waste. Request a fresh panel quote for the long strips. Area alone cannot establish the cheapest panelization.
- Use the [new J31 schedule](../sidecar/harness.tsv) for the compact 2.54 mm row spacing. Fit only the 23 specified connections. Pins 16/17, 38/39 are among the omissions. VIN now goes directly to A1.39. The unused 3V3 branch is gone. All [86 single-pad nets](single.tsv) have zero traces. See [net statistics](nets.tsv).
- J60 is the sole exterior USB-C for power and MIDI. Use a 5 V source advertising 3 A. R74 enables automatic power-up. Leave J69 vacant unless replacing R74 with a switch. J71 serves the low-power indicator. No battery. See [port pins](../sidecar/ports.tsv) and [protection checks](../rear/qualification.md).

## Service access

A1 is rotated 90° at (27.88, 87.90) mm on the carrier. The Rev 5 Seed model's mating lip is at local X 25.17125 mm. The left edge is at 26.17000 mm. That gives **0.999 mm overhang** versus 37.72 mm inset previously. The connector faces left inside the case. Rear USB-C and both audio jacks remain flush. See [installed coordinates](../case/recess/depth.tsv).

Moving straight to the edge hit a shell rib. Shifting 7.5 mm toward the keys cleared it. The [mesh test](../case/programmer.rs) uses the supplied shell, Seed and deck exports. Its 22 × 12 × 7 mm plug envelope with 0.5 mm padding clears installation and 10 mm withdrawal. Verify the actual overmold, cable bend, headers and tolerances. For isolated Seed bench work disconnect external USB, J31, J32 and J33 before connecting service USB. Do not feed both ports.

**[ST-Link removal fails](../case/recess/programmer.tsv).** There is 11.13 mm above the module. The seated plug clears by 3.11 mm and its ribbon by 4.10 mm. Lifting them 5 mm intersects the deck by 1.89 and 0.90 mm. Pre-connect the ribbon before fitting the deck and disconnect at the programmer end. A removable deck or a lower-profile lead needs physical confirmation. The shell/deck screen omits unavailable driver package models away from the gauge. The previous SolidCraft assembly is historical.

## Electrical checks

| Check | Result and boundary |
|---|---|
| [KiCad 9.0.8](../case/recess/kicad.tsv) | Zero ERC and DRC errors, opens or schematic mismatches. Review 150 footprint differences and one symbol warning. [Library geometry](../pads.tsv) covers 2,250 pad and hole entries on 703 footprints. |
| [Hot row paths](../row-power.tsv) | Lowest 3.1604 V and largest ground lift 13.86 mV against 3.10 V and 16 mV limits. [Shared deck and row traces](../distribution.tsv) include row currents, omit parallel pour assistance and exclude other loads on the return. |
| [Carrier paths](../case/recess/routes.tsv) | Longer J60–F60–U60–J62 positive path drops 124.29 mV at 1.60 A, down from 137.39 mV. Excludes devices, return and cables. Scope the complete loop at startup and at peak load. |
| [USB data](usb-return.tsv) | D− and D+ total 30.252 and 30.275 mm including fanout. No vias. All 1,174 interior samples over back ground, excluding 1.2 mm endpoint regions. Confirm stackup impedance, return continuity and eye on a coupon or board. |
| [Parallel tracks](parallel.tsv) | No remaining same-layer runs ≥3 mm with edge gap ≤1 mm for the previous SEL1/ADC2 on row 1, ROW2/R1_2 or POT_ADC0/H5R_SD on deck. AUDIO_OUT_1 still parallels haptic trigger and SDA for about 21 mm, down from about 31 mm. Measure audio noise with haptics and bus active. [1.8 kΩ bus estimate](../controller/i2c.tsv) reaches 275 ns. |
| [Stray field](../case/recess/stray.tsv) | Worst combined estimate 8.05 counts at HE81. [Eddy sensitivity](../rear/eddy.tsv) gives 0.04492 mW and 2.425 µT for a hypothetical 10 mm radius loop at 2 MHz and 10 µT. These are screening models. Measure pickup on the printed support with actual leads, speaker and shields. |

## Instrument replay

[Seven netlists](../virtual.txt) covered 115 port/power pins, five ribbons, 100 Hall inputs, 12 pots, encoder, audio and fault injection. All 100 transitions paired in individual, chord and pickup trials with zero stray or stuck events. Deliberately crossed leads and weak strikes were rejected.

The [normal](../arm.txt), [moving startup](../moving.txt), [bare](../controller/magnetic-arm.txt), [half field](../controller/half-field-arm.txt) and [shielded](../controller/shield-arm.txt) ARM runs used the haptic firmware on the Rev 4 proxy with the same active connections before final layout and pin naming edits. All paired 90 musical notes. The modeled shield cut peak pickup from 3.762 to 1.621 mV. [Travel sensitivity](../shield/playing.tsv) still warrants per-key calibration. The USB+haptic firmware built separately. The proxy lacks the USB peripheral, so [11 USB host tests and 15 power/heat tests](usb.txt) supplement the ARM runs. Concurrent USB, DIN, AUX, 90 panel notes, ten haptic zones and accessory drew a modeled peak of 1.418 A.

[Closed-case stress](../rear/play.tsv) at 40 °C ambient with a 100 mW speaker, 50 mA accessory and all ten zones pulsed together for 15 ms every 24 ms reached **1.468 A peak, 5.872 W, 48.38 °C air and 67.50 °C hottest part**. Blocked cooling reached 49.95 °C air against 50 °C. With blocked cooling and either 10% poorer thermal links or 83% converter efficiency, air exceeded the limit at 50.11 or 50.24 °C. With links removed the model reached 50.82 °C air and 85.31 °C on a part. Continuous drive is an overload control. Confirm the heat paths on the smaller carrier and soak a closed prototype before release.

## Repeat before ordering

Run the [instrument checks](../verify.md) and [thermal replay](../rear/qualification.md#reproduce). Saved GND fills use a conservative grid. Refill with B in native KiCad, inspect isolated copper and stitching, then repeat DRC and these checks from V2/segmented with T set to a temporary directory.

```sh
rustc --edition 2024 -O review/layout.rs -o "$T/layout"
"$T/layout"
rustc --edition 2024 -O sidecar/return.rs -o "$T/return"
"$T/return" > review/usb-return.tsv
```

For the access check, export ASCII STL with KiCad's native coordinates to T as controller.stl (deck with models), sidecar.stl (only A1 with the resolved Rev 5 model) and ref.stl (shell via case/import.rs). Compile case/programmer.rs with the same flags and run the binary with arguments `"$T" --kicad`. It intentionally returns failure after recording the blocked ST-Link motion. Check the real connector fit, ground drop and Hall/noise margins as part of the [bench plan](../bench.md).
