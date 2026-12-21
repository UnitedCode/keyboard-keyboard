# USB-C carrier qualification

**Prototype only.** [Wiring and rear openings](../case/recess/README.md) · [KiCad results](../case/recess/kicad.tsv) · [Pin map](../sidecar/ports.tsv) · [Source model](input.rs) · [Combined trials](play.tsv)

## Power protection

J60 is a 5 V sink. Supply a C-to-C adapter advertising 3 A with a cable loop at or below 150 mΩ. No PD negotiation. F60 is a 3 A fast fuse ahead of D60. D60 is a transient suppressor. D61 and D63 protect the CC pins. Component selection still requires fuse clearing, TVS energy and source current-limit coordination. A sustained wrong supply can damage the front end. This design has no claim of PD, surge or USB compliance.

- R68 and R69 each terminate one CC pin with 5.1 kΩ. [U61](https://www.ti.com/lit/ds/symlink/tlv1702.pdf) compares them against the [D62 reference](https://www.ti.com/lit/ds/symlink/lm4040.pdf) divided to 1.196 V. Either open-collector output can sink INHIBIT and release Q60. The ±25 mV error allocation fits inside the [1.16–1.31 V detection window](https://www.st.com/resource/en/datasheet/stusb4500l.pdf#page=19). Test noise, attach timing, CC changes, invalid cable states and comparator startup. The simple threshold detector does not implement a USB-C state machine.
- [TPS259470L U60](https://www.ti.com/lit/ds/symlink/tps25947.pdf) provides true reverse blocking, slew control, active current limiting, fast trip and thermal latch-off. ITIMER floats for minimum blanking. R60 sets 2.028 A typical. The modeled tolerance range is 1.798–2.202 A. Verify current limiting, thermal shutdown and reset on the bench. A short need not latch off immediately.
- R63/R64 request 4.56 V turn-on, 4.14 V falling. R61/R62 request 5.69 V overvoltage lockout with about 5.17 V reset. C64 slows enable. [13 supply cases × four switch configurations](guards.tsv) include loss of source, 1.5 A advertisement, both orientations, 9/12 V faults and open interlock. The last column estimates amber current at 2 V forward voltage with the selected R74 and J69 states and an ideal RUN shunt. Verify the actual LED, startup flash, Q61 shunting and CC noise in hardware. Scope recovery after overvoltage and brownout cycling.
- C61 4.7 nF gives about 0.426 V/ms typical by TI equation 4. [Cold start](inrush.tsv) adds 30% slew uncertainty, −10% C and 0.8 A assumed startup load. 1,000 µF passes, 2,200 µF exceeds the current budget. Measure effective capacitance, boot current, cable ringing and a hot reconnect. No transient eFuse silicon model is included.
- The board uses the TI RPW0010A land drawing and split stencil apertures. Verify the local footprint, pin 1 and stencil with the assembler. The STEP uses a RUN 2 × 2 mm proxy for package volume only. The carrier now uses functional pins for the [TPS25947](https://www.ti.com/lit/ds/symlink/tps25947.pdf) and [TLV1702](https://www.ti.com/lit/ds/symlink/tlv1702.pdf). Confirm the ordered variants and pin 1 independently.

## Protected supply branches

[J60 → F60 → U60](../review/carrier.svg) remains the only instrument power inlet. The split is made in copper at the J62 pad. Put the J32 shunt in with power disconnected.

| Path | Connection | Reason |
|---|---|---|
| Seed | RUN → J32.1 → removable 2.54 mm shunt → J32.2 → A1.39 | The [Seed3 VIN range](https://daisy.nyc3.cdn.digitaloceanspaces.com/products/seed3/Daisy_Seed3_datasheet.pdf#page=7) accommodates the protected bus. Keep 4.25 V as the project minimum. |
| Deck | RUN → [U32](https://www.ti.com/product/TPSM83101) → J33 → J8 | Retain 5.155 V regulation for the deck and U4. Check 5.5 V input limit including plug transients. |
| Haptic drivers | J62 → [S13V20F5](https://www.pololu.com/product/4085) → J40 | Only these loads use S13. The [DRV2605L](https://www.ti.com/lit/ds/symlink/drv2605l.pdf#page=6) has a 5.2 V operating ceiling. Verify overshoot on release. |

**J32 has no ground pin.** The prior cable would short RUN to the return. Remove it from the build together with U31 and C31. Keep J31.38 and J31.39 unwired. For local service USB, remove the rear cable, shunt and deck connections first. Check for data-line backfeed. For [ST-Link](../case/recess/README.md), leave the shunt fitted and power from J60.

The [solver](input.rs) iterates the shared source with three independent constant-power branches. Compare [routed 35 µm paths](../case/recess/routes.tsv) with resistor ceilings in the tests. The Seed budget includes 46 mΩ for traces, 20 mΩ for jumper contacts and 20 mΩ for return. U32 has 45 mΩ forward and 20 mΩ return. Use ≤40 mΩ round trip to S13. U32 efficiency stays at 90% and U4 at 80%. The converter loss floor uses the upper end of Pololu’s **typical** 10–20 mA idle draw times source voltage. Verify light-load and burst efficiency. External cable loss is excluded from internal heat.

## Simultaneous playback and heat

[Previous 27-piece build at d5c7526](play-27.tsv) · [Current sweep](play.tsv) · [Thermal solver](usb_power.rs)

Ten zones fire together for 15 ms every 24 ms. The 100 mW speaker load, 50 mA accessory, 1.65 W Seed allowance, 100 sensors, display and control loads are unchanged. Maximum-rate playback is a synthetic stress pattern. The separate USB/DIN/AUX row uses the concurrent host audio peak and ARM trigger timing. All internal electrical input counts as heat. The solver checks power balance against the source and the outer surfaces.

| 40 °C ambient, maximum playing rate | Old W | New W | Old air °C | New air °C | New hottest °C |
|---|---:|---:|---:|---:|---:|
| Weak cooling | 5.872 | 4.918 | 48.08 | 47.81 | 73.24 |
| Blocked floor | 5.872 | 4.918 | 48.77 | 48.92 | 74.67 |
| Blocked, 10% poorer contact | 5.872 | 4.918 | 48.91 | 49.01 | 75.07 |
| Blocked, S13 at 83% | 6.026 | 4.949 | 48.98 | 48.97 | 74.74 |
| Blocked with both penalties | 6.026 | 4.949 | 49.12 | 49.07 | 75.14 |

At the combined corner, generation drops by 1.077 W (17.9%). Less spreading raises the peak component estimate from 67.89 to 75.14 °C. The actuator estimate is 56.82 °C. Peak source current falls from 1.509 to 1.243 A. Seed minimum is 4.279 V, J8 5.042 V and the haptic rail 4.690 V. Verify the small Seed reserve against the 4.25 V design floor. Prefer a ≤100 mΩ USB cable loop, which gives 4.347 V in the same test. The primary sweep retains 150 mΩ. The air margin is only 0.93 °C. At 50% higher interface resistance air reaches 49.39 °C. Continuous drive reaches 50.34 °C at the combined corner and 45 °C ambient also fails at maximum playing rate. Measure real click duration, retrigger behavior and current. The model does not enforce pulse length in the driver.

## Internal heat paths

**No ceramic heat spreaders.** Two compliant electrically insulating strips are provisional. The following are effective resistance requirements including contacts and spreading, not verified material or housing properties.

- One patterned carrier-to-floor strip. Target ≤9 K/W from carrier and ≤30 K/W from U32 through the PCB to the same strip. The [printable gauge](../case/recess/contact.svg) places one shaped 1,675 mm² pad under the carrier with a notch around J71. The [lower-shell mesh](../case/recess/contact.tsv) predicts a minimum 5.666 mm gap in each region. [Henkel TGP 1300](https://datasheets.tdx.henkel.com/BERGQUIST-GAP-PAD-TGP-1300-en_GL.pdf) at 6.35 mm would compress 10.77% there. At 1.3 W/m·K and 85% contact, the 1,050 mm² carrier area and 625 mm² U32 area give about 4.88 and 8.20 K/W in the pad alone. Verify at least 85% contact, local pressure, relief around all solder tails, board bow and service clearance. The mesh check bounds maximum compression, not complete contact.
- One continuous strip of [TGP 5000](https://next.henkel-adhesives.com/us/en/products/thermal-management-materials/central-pdp.html/bergquist-gap-pad-tgp-5000/112226IB.html) or equivalent on an **inside** overlapping shell lip. Target ≤1.5 K/W between shell halves. For example, 300 × 4 mm at 1 mm installed thickness gives 0.17 K/W in the bulk. The remaining 1.33 K/W includes both contacts and plastic spreading, which may dominate. Keep the mating datum clear. Do not shim the seam open.

With the floor blocked and both penalties, omitting the seam strip gives 50.99 °C air, omitting the carrier strip gives about 50.00 °C (fails before rounding) and omitting both gives 51.53 °C. At 40 °C with weak cooling and an unobstructed floor the bare model gives 49.06 °C. A separate covered-case control combines blocked floor with 25% lower top heat transfer. It reaches 50.39 °C and fails. Keep the shell exposed and use a hard surface. No converter pad is credited. No four-layer benefit is assumed.

**Hold fabrication and volume purchasing.** The lower shell reference cannot verify lid contact, pressure or manufacturing tolerances. Check the real seating area, isolation, pressure, worst-case local hot spots, J68 cutoff location and response on the [closed-case fixture](../bench.md#closed-case-qualification). Test the assembled black printed support, speaker and production harness. These steady-state nodes cannot predict local shell gradients, touch safety or airflow in a particular case.

## Reproduce

Run [the netlist, ARM and USB tests](../verify.md) first. Save the single-threaded USB test output including stdout in $T/usb.log. From V2/segmented use a fresh scratch directory for the shell import.

```sh
rustc --edition 2024 -O rear/screen.rs -o "$T/screen"
"$T/screen" --recess
rustc --edition 2024 -O --test closed.rs -o "$T/thermal-tests"
"$T/thermal-tests"
rustc --edition 2024 -O closed.rs -o "$T/thermal"
"$T/thermal" --rear "$T/usb.log"
```
