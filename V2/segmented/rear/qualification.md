# USB-C carrier qualification

**Prototype only.** [Wiring and rear openings](../case/recess/README.md) · [KiCad results](../case/recess/kicad.tsv) · [Pin map](../sidecar/ports.tsv) · [Source model](input.rs) · [Combined trials](play.tsv)

The figures below describe the default speaker build. See the [alternate fan population](../controller/fan.md) and [matched cases](fan-heat.tsv) before substituting the fan. Its 90 mA start envelope consumes the accessory budget. The 240 mA branch limit corner can exceed the input protection margin on either source.

## Power protection

J60 accepts 5 V USB-C sources advertising **1.5 A or 3 A** on either CC pin. Use a C-to-C cable with ≤150 mΩ loop resistance. Both offers run the same complete instrument. Default current leaves RUN off and J71 amber with VBUS present and the switch closed. For insufficient computer power use a suitable charger plus DIN, or a powered data hub advertising ≥1.5 A on its downstream port. No battery or PD request. The USB descriptor remains at 500 mA for USB 2.0. The independent [Type-C current advertisement](https://www.usb.org/sites/default/files/D1T1-2%20-%20USB%20Type-C%20System%20Overview.pdf#page=17) is required before the processor can boot.

### Carrier changes from 59d27e2

| Part | Fitted value | Purpose |
|---|---|---|
| D62 | [LM4041A12IDBZR](https://www.ti.com/lit/ds/symlink/lm4041a12.pdf) | Fixed 1.225 V reference replaces the unverified LM4040A12DBZ designation. DBZ pins 1 cathode, 2 anode and 3 floating. |
| R70 | 86.6 kΩ, 0.1% | With 100 kΩ R71 gives 656.5 mV at both comparator inputs. |
| R60 | 2.49 kΩ, 0.1% | Gives 1.339 A nominal on both source classes. |
| C61 | 15 nF, 50 V | Slows the nominal RUN rise to 0.133 V/ms. |

These are component substitutions on existing lands. Same 1.2 mm two-layer carrier, rear opening, J71 warning lamp, optional switch and thermal cutout. Use only the [current pin table](../sidecar/ports.tsv). F60 remains a 3 A backup fuse. D60 suppresses transients and D61/D63 protect CC. Verify fault clearing, transient energy and supply coordination on a protected fixture. A sustained wrong supply can damage the input. No USB, PD or surge certification is implied.

### Detection and protection

- R68/R69 provide 5.1 kΩ Rd. Either [TLV1702](https://www.ti.com/lit/ds/symlink/tlv1702.pdf) open collector can pull INHIBIT down and release Q60. The 631–681 mV modeled threshold interval stays inside the [610–710 mV detection window](https://www.st.com/resource/en/datasheet/stusb4500l.pdf#page=19). The 25 mV budget covers reference and resistor error, comparator offset, bias and 5 mV noise. Validate CC voltage at the connector with cable ground offset. This detector does not implement a full Type-C state machine or recognize a noncompliant supply.
- [76 switch and source checks](guards.tsv) include both orientations, interlock and R74/J69 states, brownout, overvoltage and downgrade. [Six ngspice sequences](indicator.tsv) exercise the two collectors, C64, enable hysteresis and J71 with ±25 mV and nominal trip error. The idealized switches hold RUN across 3 A → 1.5 A. Default restores amber. The lamp can flash on startup. These traces model logic, not the power stage or optical brightness.
- [TPS259470L](https://www.ti.com/lit/ds/symlink/tps25947.pdf#page=32) equation 7 with ±10% above 1 A and ±0.3% total resistor error predicts **1.201–1.477 A**. With 8 mA upstream the high estimate is 1.485 A, only 15 mA below the smaller offer. TI does not tabulate 2.49 kΩ directly. Confirm limits across lots and temperature at 5 V. ITIMER floats for minimum blanking. Fast faults can exceed the threshold before limiting. The part provides reverse blocking, active limiting and thermal latch-off. Check short behavior and recovery. R63/R64 set nominal turn-on at 4.56 V and release at 4.14 V. R61/R62 request 5.69 V overvoltage lockout.
- [Cold start](inrush.tsv) combines 30% faster slew and −10% capacitance on C61 with 965 mA from the worst quiet [deck startup](../ramp.tsv), rounded up. At 1,000 µF effective RUN capacitance the estimate is 1.158 A. At 2,200 µF it fails the low current limit. Confirm RUN capacitance, early foldback below about 1.9 V, ringing, hot reconnect and slow-ramp brownouts. This envelope does not simulate silicon foldback or converter startup.
- The [source sweep](sources.tsv) screens 486 loaded operating points for each advertisement and orientation. The 1.1451 A peak leaves 354.9 mA at the 1.5 A source and **56.4 mA** to the low modeled trip point using total inlet current conservatively. The 1.1456 A [click edge](clicks.tsv) leaves about 56 mA. A 3 A source does not raise this onboard threshold.
- The board uses the TI RPW0010A land drawing and split stencil apertures. Verify the local footprint, pin 1 and stencil with the assembler. The STEP uses a RUN 2 × 2 mm proxy for package volume only. The carrier now uses functional pins for the [TPS25947](https://www.ti.com/lit/ds/symlink/tps25947.pdf) and [TLV1702](https://www.ti.com/lit/ds/symlink/tlv1702.pdf). Confirm the ordered variants and pin 1 independently.

## Protected supply branches

[J60 → F60 → U60](../review/carrier.svg) remains the only instrument power inlet. The split is made in copper at the J62 pad. Put the J32 shunt in with power disconnected.

| Path | Connection | Reason |
|---|---|---|
| Seed | RUN → J32.1 → removable 2.54 mm shunt → J32.2 → A1.39 | The [Seed3 VIN range](https://daisy.nyc3.cdn.digitaloceanspaces.com/products/seed3/Daisy_Seed3_datasheet.pdf#page=7) accommodates the protected bus. Keep 4.25 V as the project minimum. |
| Deck | RUN → [U32](https://www.ti.com/product/TPSM83101) → J33 → J8 | Retain 5.155 V regulation for the deck and U4. Check 5.5 V input limit including plug transients. |
| Haptic drivers | J62 → [S13V20F5](https://www.pololu.com/product/4085) → J40 | Only these loads use S13. The [DRV2605L](https://www.ti.com/lit/ds/symlink/drv2605l.pdf#page=6) has a 5.2 V operating ceiling. Verify overshoot on release. |

**J32 has no ground pin.** The prior cable would short RUN to the return. Remove it from the build together with U31 and C31. J31 has no pads 38 or 39. For local service USB, remove the rear cable, shunt and deck connections first. Check for data-line backfeed. For [ST-Link](../case/recess/README.md), leave the shunt fitted and power from J60.

The [solver](input.rs) iterates the shared source with three independent constant-power branches. Compare [routed paths](../case/recess/routes.tsv) at the 60 µm finished copper floor with the test limits. The Seed budget includes 28 mΩ for traces, 20 mΩ for jumper contacts and 20 mΩ for return. U32 has 28 mΩ forward and 20 mΩ return. Use ≤40 mΩ round trip to S13. U32 efficiency stays at 90% and U4 at 80%. The converter loss floor uses the upper end of Pololu’s **typical** 10–20 mA idle draw times source voltage. Verify light-load and burst efficiency. External cable loss is excluded from internal heat.

## Two-layer build

Only the 143 × 52.3 mm carrier changes copper weight. Use nominal 70 µm on each face, ≥60 µm finished, ≥20 µm hole plating and 1.04 mm FR4 core for the same 1.2 mm total thickness including mask. Five rows and control deck remain at 35 µm. A ground via beside U32 moved 0.10 mm to meet 0.16 mm clearance. The minimum track rule remains 0.18 mm. Compare [published double-sided 2 oz capabilities](https://jlcpcb.com/blog/how-to-avoid-pitfalls-in-pcb-design). Get fab confirmation of the stack, etched width, plating, connector pads and USB impedance before ordering. The solver uses the same cooling and via resistance as before. No extra heat path is credited.

## Display and control current

Qualify the [ShillehTek white 0.96 inch SSD1306](https://shillehtek.com/blogs/shillehtek-product-manuals/0-96-i2c-white-oled-display-module-4-pin-ssd1306-manual) or screened equivalent at 3.3 V. Keep 128 × 64, address 0x3C, the full UI and normal contrast. Match J3 pins 1–4 to VCC, ground, SDA, SCL **by signal**. The vendor lists a different clock/data order and possible 0x3D variants. Check pull-ups, rise time and bezel fit on samples.

- The vendor quotes about 20 mA with all pixels lit. **40 mA maximum is an incoming test requirement**. Check all-white, splash, menu, refresh and hot operation at the board connector. Reject modules that exceed it.
- Reserve another 25 mA for panel and MIDI. Twelve pots at 8 kΩ minimum draw 4.95 mA. Allow 6 mA for three indicators, 2 mA for R5, 8 mA for a standard loaded MIDI output and 4.05 mA spare. Verify loaded currents. U2 supply is on the 5 V branch.
- The 65 mA combined limit replaces the former unallocated 135 mA assumption. The model retains 120 mA for 100 sensors, 5 mA for multiplexers, 2.11 mA for pull-ups, 20 mA selector allowance and the 50 mA accessory. Check total U4 output under load against 262.1 mA. Keep the same 1.65 W Seed budget and 100 mW speaker stress.

## Simultaneous playback and heat

[Original ceramic trial](play-27.tsv) · [35 µm reference at cfe4bf7](play-35.tsv) · [Current sweep](play.tsv) · [Thermal solver](usb_power.rs)

The covered case combines a blocked floor, 25% poorer upper heat transfer, 10% higher resistance through both interface strips, 83% S13 efficiency, 4.75 V source and 150 mΩ cable at 40 °C ambient. This case must pass for playback. Air, electronics and actuator limits remain 50, 85 and 70 °C. All internal input counts as heat. Power balance is checked at the source and the outer surfaces.

| Covered case | Peak A | Seed min V | Heat W | Air °C | Hottest °C | Motor °C |
|---|---:|---:|---:|---:|---:|---:|
| Previous carrier and 135 mA allowance | 1.2433 | 4.2787 | 4.949 | 50.39 | 76.43 | 58.14 |
| Copper change only, 135 mA | 1.2263 | 4.3410 | 4.890 | 50.27 | 76.11 | 58.03 |
| Qualified panel, ten zones at maximum rate | 1.1451 | 4.3666 | 4.538 | 49.56 | 75.34 | 57.42 |
| Recorded chord triggers, 100 mW speaker | 1.1451 | 4.3666 | 3.668 | 47.80 | 73.44 | 50.49 |
| Drivers idle, 100 mW speaker | 0.7248 | 4.4989 | 3.364 | 47.18 | 72.80 | 46.80 |
| USB + DIN + AUX host peak and ARM trigger schedule | 1.1148 | 4.3761 | 3.538 | 47.54 | 73.17 | 50.27 |

The old panel also exceeds the revised low eFuse estimate. Its temperatures describe the hypothetical unrestricted load. The first three rows fire ten 150 mW loads together for 15 ms every 24 ms. Copper accounts for 59 mW of improvement. The rest depends on meeting the new measured-current requirement. No claim of savings on an existing physical display. J8 stays at or above 5.045 V and the last haptic feed at 4.690 V. The Seed project minimum is 4.25 V with an added 100 mV playback reserve. A 100 mΩ cable brings the predicted Seed minimum to 4.428 V.

**Only 0.44 °C air margin remains.** The [161-point sensitivity sweep](sensitivity.tsv) finds 105 mA combined UI still passes at 15 ms and 110 mA fails. At 65 mA, 17 ms passes and 18 ms fails. Continuous excitation and unconditional operation at 45 °C ambient remain outside qualification. See the [45 °C airflow sweep](../controller/fan.md#45-c-ambient). The [driver profile](../firmware/src/clunk.rs) selects an effect. Its duration, braking and energy require measurement. The retrigger interval alone cannot guarantee pulse width. Keep haptics off on units that fail these gates.

## Thermal vias and the 45 °C screen

The [local conduction study](../review/thermal.md) uses the actual saved KiCad pours. It finds a weaker U32 path than the original 30 K/W target below. Retain that figure as a design goal and as a control for the 40 °C tests. Use the [updated 45 °C model](hot-45.tsv) for the higher ambient screen. The peak land calculation includes neither package internals nor a measured shell contact.

## Internal heat paths

**No ceramic heat spreaders.** Two compliant electrically insulating strips are provisional. The following are effective resistance requirements including contacts and spreading, not verified material or housing properties.

- One patterned carrier-to-floor strip. Target ≤9 K/W from carrier and ≤30 K/W from U32 through the PCB to the same strip. The [printable gauge](../case/recess/contact.svg) places one shaped 1,675 mm² pad under the carrier with a notch around J71. The [lower-shell mesh](../case/recess/contact.tsv) predicts a minimum 5.666 mm gap in each region. [Henkel TGP 1300](https://datasheets.tdx.henkel.com/BERGQUIST-GAP-PAD-TGP-1300-en_GL.pdf) at 6.35 mm would compress 10.77% there. At 1.3 W/m·K and 85% contact, the 1,050 mm² carrier area and 625 mm² U32 area give about 4.88 and 8.20 K/W in the pad alone. Verify at least 85% contact, local pressure, relief around all solder tails, board bow and service clearance. The mesh check bounds maximum compression, not complete contact.
- One continuous strip of [TGP 5000](https://next.henkel-adhesives.com/us/en/products/thermal-management-materials/central-pdp.html/bergquist-gap-pad-tgp-5000/112226IB.html) or equivalent on an **inside** overlapping shell lip. Target ≤1.5 K/W between shell halves. For example, 300 × 4 mm at 1 mm installed thickness gives 0.17 K/W in the bulk. The remaining 1.33 K/W includes both contacts and plastic spreading, which may dominate. Keep the mating datum clear. Do not shim the seam open.

With only the floor blocked and both electrical and contact penalties, the full-rate case reaches 48.35 °C. Omitting the seam strip raises it to 50.12 °C. Omitting the carrier strip gives 49.21 °C with electronics at 81.39 °C. Omitting both gives 50.62 °C. Retain both strips. No converter pad or extra external cooling is assumed.

**Hold fabrication and volume purchasing.** The lower shell reference cannot verify lid contact, pressure or manufacturing tolerances. Check the real seating area, isolation, pressure, worst-case local hot spots, J68 cutoff location and response on the [closed-case fixture](../bench.md#closed-case-qualification). Test the assembled black printed support, speaker and production harness. These steady-state nodes cannot predict local shell gradients, touch safety or airflow in a particular case.

## Reproduce

Run [the netlist, ARM and USB tests](../verify.md) first. Save the single-threaded USB test output including stdout in $T/usb.log. From V2/segmented use a fresh scratch directory for the shell import.

```sh
rustc --edition 2024 -O rear/screen.rs -o "$T/screen"
"$T/screen" --recess
git show 3311271:V2/segmented/sidecar/sidecar.kicad_pcb > "$T/before.pcb"
rustc --edition 2024 -O review/spreading.rs -o "$T/spread"
"$T/spread" "$T/before.pcb" "$T/spreading.svg"
rustc --edition 2024 -O --test closed.rs -o "$T/thermal-tests"
"$T/thermal-tests"
rustc --edition 2024 -O closed.rs -o "$T/thermal"
"$T/thermal" --rear "$T/usb.log"
```
