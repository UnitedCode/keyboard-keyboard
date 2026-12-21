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

The [two-layer review](../review/README.md) covers the [concurrent test](../review/usb.txt), [heat sweep](play.tsv), [trace losses](../case/recess/routes.tsv), [Hall pickup](../case/recess/stray.tsv) and [eddy sensitivity](eddy.tsv). The [thermal model](usb_power.rs) uses the ARM timing and USB test output. Ten simultaneous 15 ms pulses every 24 ms with 100 mW speaker output and 50 mA accessory load leave just 0.05 °C air margin with blocked cooling at 40 °C. Poorer thermal links or converter efficiency exceed the limit. Qualify the revised support and thermal links before ordering.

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
