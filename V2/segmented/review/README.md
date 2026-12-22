# Keyboard Keyboard V2 · two-layer PCB review

**Prototype only. Hold fabrication.** Open [the Seed3 carrier](../sidecar/sidecar.kicad_pro) or [the deck](../controller/controller.kicad_pcb). [Routing detail in SVG](carrier.svg) · [Assembly list](../parts.tsv) · [Verification](../verify.md)

![KiCad carrier drawing with routed copper and side plug gauge](carrier.png)

## Ground planes and deck cleanup

[KiCad views of both faces](views/index.html) · [Ground polygons and new vias](views/ground.svg) · [Return distance by board](planes.tsv)

The deck inherited a complete Seed footprint for the cable to the carrier. That left an obsolete module outline, unused plated holes and two redundant power stubs. There is now one Seed footprint, A1 on the carrier. Its 23 active connections go to these solder pads.

| Deck | Use | Carrier J31 |
|---|---|---|
| J12.1–14 | LEDs, mux selects, haptic trigger, I²C and MIDI | 2–15 |
| J13.1–3 | Speaker mix inputs L, R and return | 18–20 |
| J14.1–6 | Three row ADCs, two control ADCs and return | 22–26, 40 |

The panel MIDI sockets keep their physical locations. J4 has pads 2 and 4. J5 has 2, 3 and 4. The changes remove 17 holes at each loom end and five at the MIDI tails, plus 79.73 mm of track from the deck. J90 and its switching parts are optional. Leave them empty on the speaker build.

KiCad 9 regenerated both GND pours on all seven PCBs. The first pass exposed three narrow connections on the back of the deck, one at J22. Increasing that zone's minimum fill width to 0.30 mm cleared all three without relaxing the 0.20 mm clearance. Other ground pours retain 0.20 mm minimum fill. The seven power pours use 0.22 mm. Solid pad connections remain. Check solderability of hand-wired ground pads on a sample.

The 54 new 0.60/0.30 mm ground vias sit where copper overlaps on both faces. The [geometry check](planes.rs) tests each center and four points at radius 0.28 mm on each face. It compares distance from each of 833 non-ground vias to the nearest GND via or plated ground pad with and without the added stitches. The 7 mm screen is a layout objective. The count above it dropped from 124 to 2. The largest distance dropped from 21.25 to 9.15 mm. Inspect ENC_PUSH at (99.25, −158.894) and R5_2 at (326.5, −170.519) on the deck. The latter carries a sensor return signal. Check ADC settling and noise during haptic pulses. No USB samples missed their ground reference.

These are straight-line distances. Copper slots can still force a detour. The voltage screen below uses routed tracks alone and gives the same result before and after stitching. No gain in supply voltage, heat or immunity is credited. Check populated prototypes for ground offset, eye margin, settling, audio pickup and Hall errors. The field screen does not solve distributed current or eddy currents in the pours.

![KiCad ground pours with added vias](views/ground.png)

## Board changes

- [All seven boards](boards.tsv) use front and back copper only. The rows and deck use 35 µm copper. Specify the carrier at 70 µm nominal and 60 µm minimum finished on each face. The heavier copper needs a separate quote and impedance review. Five rigid 1 mm rows were four layers. The 1 mm control deck was six. The 1.2 mm carrier combines Seed3, protected power, USB and stereo I/O. Keep the five ribbons, mounting pattern on the six full-width boards and the original DIN positions. Do not populate the old rear, inlet or standalone Seed PCBs.
- Relative to revision `0fecdda`, the carrier shrank from 176 to 143 mm at the same 52.3 mm depth. H4 moved 33 mm to (165.97, 80.59) mm. Update its support before assembly. Vias per set fell from 1,553 to 1,390 using the revised count. The previous 1,371 omitted seven existing ground vias. The thermal pass adds twelve. Rectangular board area for 100 sets fell from 7.892 to 7.719 m² before panel waste. Request a fresh panel quote for the long strips. Area alone cannot establish the cheapest panelization.
- Use the [new J31 schedule](../sidecar/harness.tsv) for the compact 2.54 mm row spacing. Fit only the 23 specified connections. Pins 16/17, 38/39 are among the omissions. J32 isolates A1.39 for service. Fit the shunt for normal use. The unused 3V3 branch is gone. All [49 single-pad nets](single.tsv) have zero traces. See [net statistics](nets.tsv).
- J60 is the sole exterior USB-C for power and MIDI. Use a 5 V source advertising 1.5 A or 3 A. R74 enables automatic power-up. Leave J69 vacant unless replacing R74 with a switch. J71 serves the low-power indicator. No battery. See [port pins](../sidecar/ports.tsv) and [protection checks](../rear/qualification.md).

- The [optional fan circuit](../controller/fan.md) uses nine normally vacant sites on the deck. Fit the speaker by default. Only the alternate assembly uses J90. Removing the VIN stub also removed one 3.748 mm parallel run beside ground. The board outlines remain unchanged.

## Service access

A1 is rotated 90° at (27.88, 87.90) mm on the carrier. The Rev 5 Seed model's mating lip is at local X 25.17125 mm. The left edge is at 26.17000 mm. That gives **0.999 mm overhang** versus 37.72 mm inset previously. The connector faces left inside the case. Rear USB-C and both audio jacks remain flush. See [installed coordinates](../case/recess/depth.tsv).

Moving straight to the edge hit a shell rib. Shifting 7.5 mm toward the keys cleared it. The [mesh test](../case/programmer.rs) uses the supplied shell, Seed and deck exports. Its 22 × 12 × 7 mm plug envelope with 0.5 mm padding clears installation and 10 mm withdrawal. Verify the actual overmold, cable bend, headers and tolerances. For isolated Seed bench work disconnect external USB, J31, J32 and J33 before connecting service USB. Do not feed both ports.

**[ST-Link access passes the revised gauges](../case/recess/README.md).** Use a 3.10 mm board gap and the specified low-profile header. Open the lower shell with power off, lift the socket 3.50 mm and slide 24 mm left with the deck still installed. The [motion report](../case/recess/programmer.tsv) shows 1.261 mm deck clearance and 0.450 mm post clearance. Check actual pin fit, cable orientation and gripping room. Earlier SolidCraft scenes predate this change.

![Seed service sequence](../case/recess/service.svg)

## Electrical checks

| Check | Result and boundary |
|---|---|
| [KiCad 9.0.8](../case/recess/kicad.tsv) | Zero ERC and DRC errors, opens or schematic mismatches. Review 151 footprint differences and one symbol warning. [Library geometry](../pads.tsv) covers 2,228 pad and hole entries on 712 footprints. |
| [Hot row paths](../row-power.tsv) | Lowest 3.1604 V and largest ground lift 13.86 mV against 3.10 V and 16 mV limits. [Shared deck and row traces](../distribution.tsv) include row currents, omit parallel pour assistance and exclude other loads on the return. |
| [Carrier paths](../case/recess/routes.tsv) | Longer J60–F60–U60–J62 positive path drops 70.19 mV at 1.60 A using the finished copper floor, down from 74.37 mV before widening. Excludes devices, return and cables. Scope the complete loop at startup and at peak load. |
| [USB data](usb-return.tsv) | D− and D+ total 30.252 and 30.275 mm including fanout. No vias. All 1,174 interior samples over back ground, excluding 1.2 mm endpoint regions. Confirm stackup impedance, return continuity and eye on a coupon or board. |
| [Parallel tracks](parallel.tsv) | No remaining same-layer runs ≥3 mm with edge gap ≤1 mm for the previous SEL1/ADC2 on row 1, ROW2/R1_2 or POT_ADC0/H5R_SD on deck. AUDIO_OUT_1 still parallels haptic trigger and SDA for about 21 mm, down from about 31 mm. Measure audio noise with haptics and bus active. [1.8 kΩ bus estimate](../controller/i2c.tsv) reaches 275 ns. |
| [Stray field](../case/recess/stray.tsv) | Worst combined estimate 8.05 counts at HE81. [Eddy sensitivity](../rear/eddy.tsv) gives 0.02627 mW and 2.623 µT at nominal 70 µm copper versus 0.04492 mW and 2.425 µT at 35 µm for a hypothetical 10 mm radius loop at 2 MHz and 10 µT. These are screening models. Measure pickup on the printed support with actual leads, speaker and shields. |

## Heat spreading

The [two-layer carrier comparison](thermal.md) measures local spreading separately from [closed-case performance at 45 °C](../controller/fan.md#45-c-ambient). The USB protection circuit has eight additional power vias. Four additional ground vias flank U32. The rest of the keyboard keeps the previous stack and layout.

![Local temperature rise per watt in the old and new carrier](views/spreading.png)

## Instrument replay

[Seven netlists](../virtual.txt) covered 117 port/power pins, five ribbons, 100 Hall inputs, 12 pots, encoder, audio and fault injection. All 100 transitions paired in individual, chord and pickup trials with zero stray or stuck events. Deliberately crossed leads and weak strikes were rejected.

The [normal](../arm.txt), [moving startup](../moving.txt), [bare](../controller/magnetic-arm.txt), [half field](../controller/half-field-arm.txt) and [shielded](../controller/shield-arm.txt) ARM runs used the haptic firmware on the Rev 4 proxy with the current seven netlists. All paired 90 musical notes. The modeled shield cut peak pickup from 3.762 to 1.621 mV. [Travel sensitivity](../shield/playing.tsv) still warrants per-key calibration. The USB+haptic firmware built separately. The proxy lacks the USB peripheral, so [12 USB host tests and 23 power/heat tests](usb.txt) supplement the ARM runs. Concurrent USB, DIN, AUX, 90 panel notes, ten haptic zones and accessory drew a modeled peak of 1.1002 A.

[Closed-case stress](../rear/play.tsv) keeps the 100 mW speaker, 50 mA accessory and ten zones pulsed together for 15 ms every 24 ms. With the floor blocked, 25% poorer top cooling, degraded strip contact and 83% S13 efficiency at 40 °C, air falls from **50.39 to 49.56 °C**. The hottest component estimate reaches 75.34 °C and the motor estimate 57.42 °C. The new [display and control specification](../rear/qualification.md#display-and-control-current) is essential. Copper alone still gives 50.27 °C. Physical checks of current, pulse length and both insulating strips remain open.

Use the [carrier gauge](../case/recess/contact.svg) before cutting a pad. Scope the [input transients](../rear/clicks.tsv) before release. Keep the haptic converter pair ≤300 nH and prefer a ≤100 mΩ USB cable. All nine [quiet starts](../ramp.tsv) passed. Eight of nine deliberately premature ten-zone starts exceeded the modeled current limit. Keep drivers quiet through startup and check cold inrush on the bench. Both [USB-C ratings and orientations](../rear/sources.tsv) passed the 486-point sweep with 56.4 mA to the low modeled trip point. The [indicator traces](../rear/indicator.tsv) show amber on default current and uninterrupted RUN through a 3 A to 1.5 A downgrade.

## Repeat before ordering

Run the [instrument checks](../verify.md) and [thermal replay](../rear/qualification.md#reproduce). The saved GND fills came from the KiCad 9 PCB Editor. After changes, refill with B in KiCad, inspect isolated copper and stitching, then repeat DRC and these checks from V2/segmented with T set to a temporary directory.

```sh
rustc --edition 2024 -O review/planes.rs -o "$T/planes-audit"
"$T/planes-audit"
rustc --edition 2024 -O review/layout.rs -o "$T/layout"
"$T/layout"
rustc --edition 2024 -O sidecar/return.rs -o "$T/return"
"$T/return" > review/usb-return.tsv
```

Run the [service sweep](../case/recess/README.md#reproduce-the-gauges) after any mechanical change. Check real connector fit, ground drop and Hall/noise margins using the [bench plan](../bench.md).
