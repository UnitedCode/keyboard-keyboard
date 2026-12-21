# USB-C carrier qualification

**Prototype only.** [Wiring and rear openings](../case/recess/README.md) · [KiCad results](../case/recess/kicad.tsv) · [Pin map](../sidecar/ports.tsv) · [Source model](input.rs) · [Combined trials](play.tsv)

## Power protection

J60 is a 5 V sink. Supply a C-to-C adapter advertising 3 A with a cable loop at or below 150 mΩ. No PD negotiation. F60 is a 3 A fast fuse ahead of D60. D60 is a transient suppressor. D61 and D63 protect the CC pins. Component selection still requires fuse clearing, TVS energy and source current-limit coordination. A sustained wrong supply can damage the front end. This design has no claim of PD, surge or USB compliance.

- R68 and R69 each terminate one CC pin with 5.1 kΩ. [U61](https://www.ti.com/lit/ds/symlink/tlv1702.pdf) compares them against the [D62 reference](https://www.ti.com/lit/ds/symlink/lm4040.pdf) divided to 1.196 V. Either open-collector output can sink INHIBIT and release Q60. The ±25 mV error allocation fits inside the [1.16–1.31 V detection window](https://www.st.com/resource/en/datasheet/stusb4500l.pdf#page=19). Test noise, attach timing, CC changes, invalid cable states and comparator startup. The simple threshold detector does not implement a USB-C state machine.
- [TPS259470L U60](https://www.ti.com/lit/ds/symlink/tps25947.pdf) provides true reverse blocking, slew control, active current limiting, fast trip and thermal latch-off. ITIMER floats for minimum blanking. R60 sets 2.028 A typical. The modeled tolerance range is 1.798–2.202 A. Verify current limiting, thermal shutdown and reset on the bench. A short need not latch off immediately.
- R63/R64 request 4.56 V turn-on, 4.14 V falling. R61/R62 request 5.69 V overvoltage lockout with about 5.17 V reset. C64 slows enable. [13 supply cases × four switch configurations](guards.tsv) include loss of source, 1.5 A advertisement, both orientations, 9/12 V faults and open interlock. The last column estimates amber current at 2 V forward voltage with the selected R74 and J69 states and an ideal RUN shunt. Verify the actual LED, startup flash, Q61 shunting and CC noise in hardware. Scope recovery after overvoltage and brownout cycling.
- C61 4.7 nF gives about 0.426 V/ms typical by TI equation 4. [Cold start](inrush.tsv) adds 30% slew uncertainty, −10% C and 0.8 A assumed startup load. 1,000 µF passes, 2,200 µF exceeds the current budget. Measure effective capacitance, boot current, cable ringing and a hot reconnect. No transient eFuse silicon model is included.
- The board uses the TI RPW0010A land drawing and split stencil apertures. Verify the local footprint, pin 1 and stencil with the assembler. The STEP uses a RUN 2 × 2 mm proxy for package volume only. The carrier now uses functional pins for the [TPS25947](https://www.ti.com/lit/ds/symlink/tps25947.pdf) and [TLV1702](https://www.ti.com/lit/ds/symlink/tlv1702.pdf). Confirm the ordered variants and pin 1 independently.

## Simultaneous playback and heat

Use the [matched baseline](play-original.tsv) and [revised sweep](play.tsv). Both use identical loads, cable resistance, supply limits, heat generation and external surface coefficients. [The solver](usb_power.rs) distributes converter heat and coupling between air, floor and upper shell by eliminating the converter node. It checks conservation of electrical and thermal power. The steady-state estimate uses average dissipation and a full peak-current eFuse bound. It does not resolve hot spots on the plastic.

| 40 °C ambient, ten simultaneous zones | Original air °C | Revised air °C | Hottest part °C |
|---|---:|---:|---:|
| Weak cooling | 48.38 | 48.08 | 65.82 |
| Blocked floor | 49.95 | 48.77 | 66.45 |
| Blocked and 10% higher link resistance | 50.11 | 48.91 | 66.93 |
| Blocked and 83% converter efficiency | 50.24 | 48.98 | 67.27 |
| Blocked with both penalties | 50.41 | 49.12 | 67.89 |

The maximum-rate profile keeps all ten haptic zones active together for 15 ms every 24 ms, plus a 100 mW speaker, 50 mA accessory, Seed3, Hall bank, display and control electronics. With both penalties, predicted source peak is 1.509 A and total heat is 6.026 W. The smallest air margin among those five cases is 0.88 °C. Removing just the new converter top path gives 49.37 °C and removing the perimeter set gives 49.62 °C with both penalties. A separate 50% link-resistance penalty with 83% efficiency gives 49.60 °C. The same simultaneous penalties at 18 ms give 49.52 °C at 110% link resistance and 50.02 °C at 150%. Check actual duration and energy including braking. Continuous drive, no thermal kit and 45 °C ambient remain failure controls. These cases do not authorize physical overload testing.

## Internal heat paths

Keep the two-layer boards and the printed backplate. Use the [link cut list](bridges.tsv) and [updated quantities](../sourcing/quantities.tsv). The electrical input and external case remain unchanged. This design redistributes heat. It depends on effective coupling to both halves of the housing.

- Use unmetalized [aluminum nitride](https://www.ceramtec-industrial.com/en/products-applications/substrates/aln-substrates) bars, modeled at 150 W/m·K. Specify cut-to-size, edge-finished insulating pieces. Use compliant [TGP 5000](https://next.henkel-adhesives.com/us/en/products/thermal-management-materials/central-pdp.html/bergquist-gap-pad-tgp-5000/112226IB.html) at 5 W/m·K. Pad thicknesses are total installed thickness along a path. Set stops for compression and isolate all leads. Confirm available thickness, tolerances, price and pad compression curves with the suppliers.
- Increase the 1 mm sections to 2 mm. Couple the Seed hot area, five deck regions and two points per row to the upper shell. Split the carrier path into two parallel bars. Retain the 2 mm insulated floor pad under the S13 converter and add a separate 22 × 16 × 2 mm upper path. Use independent compliant retention, without loading the solder joints. Do not bridge across the service lane, pin tips, actuator tabs, key travel or ribbon lanes.
- Add eight 30 × 20 × 2 mm bridges between shell halves, distributed along the internal perimeter in removable clips. Provide at least 120 mm² contact per end on side faces. Leave the rear openings, hinges, feet, fasteners and speaker grille clear. The assumed aggregate path including spreading is 1.99 K/W. Prove that resistance with the actual shell. Four 28 mm wide bridges gave 49.24 °C at the combined corner in a sizing trial. The eight-piece option retains more margin and distributes the contacts.
- **Assembly hold.** The 27 ceramic pieces are a dimensioned thermal specification. The supplied lower-case reference cannot confirm upper shell contact locations, spreading resistance or clamping. Fit-check with nonconductive mockups before ordering ceramic. Do not force the case closed. Verify pad impressions, isolation, shell temperatures and the J68 cutoff. Instrument the [closed case](../bench.md#closed-case-qualification) through equilibrium. An air-model margin below 1 °C can disappear with assembly or measurement error.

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
