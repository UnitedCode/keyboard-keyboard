# USB-C revision C qualification

**Prototype only.** [Wiring and rear openings](README.md) · [KiCad results](../kicad.tsv) · [Pin map](parts.tsv) · [Source model](input.rs) · [Combined trials](play.tsv)

## Power protection

J60 is a 5 V sink. Supply a C-to-C adapter advertising 3 A with a cable loop at or below 150 mΩ. No PD negotiation. F60 is a 3 A fast fuse ahead of D60. D60 is a transient suppressor. D61 and D63 protect the CC pins. Component selection still requires fuse clearing, TVS energy and source current-limit coordination. A sustained wrong supply can damage the front end. This design has no claim of PD, surge or USB compliance.

- R68 and R69 each terminate one CC pin with 5.1 kΩ. [U61](https://www.ti.com/lit/ds/symlink/tlv1702.pdf) compares them against the [D62 reference](https://www.ti.com/lit/ds/symlink/lm4040.pdf) divided to 1.196 V. Either open-collector output can sink INHIBIT and release Q60. The ±25 mV error allocation fits inside the [1.16–1.31 V detection window](https://www.st.com/resource/en/datasheet/stusb4500l.pdf#page=19). Test noise, attach timing, CC changes, invalid cable states and comparator startup. The simple threshold detector does not implement a USB-C state machine.
- [TPS259470L U60](https://www.ti.com/lit/ds/symlink/tps25947.pdf) provides true reverse blocking, slew control, active current limiting, fast trip and thermal latch-off. ITIMER floats for minimum blanking. R60 sets 2.028 A typical. The modeled tolerance range is 1.798–2.202 A. Verify current limiting, thermal shutdown and reset on the bench. A short need not latch off immediately.
- R63/R64 request 4.56 V turn-on, 4.14 V falling. R61/R62 request 5.69 V overvoltage lockout with about 5.17 V reset. C64 slows enable. [13 supply cases × four switch configurations](guards.tsv) include loss of source, 1.5 A advertisement, both orientations, 9/12 V faults and open interlock. The last column estimates amber current at 2 V forward voltage with the selected R74 and J69 states and an ideal RUN shunt. Verify the actual LED, startup flash, Q61 shunting and CC noise in hardware. Scope recovery after overvoltage and brownout cycling.
- C61 4.7 nF gives about 0.426 V/ms typical by TI equation 4. [Cold start](inrush.tsv) adds 30% slew uncertainty, −10% C and 0.8 A assumed startup load. 1,000 µF passes, 2,200 µF exceeds the current budget. Measure effective capacitance, boot current, cable ringing and a hot reconnect. No transient eFuse silicon model is included.
- The board uses the TI RPW0010A land drawing and split stencil apertures. Verify the local footprint, pin 1 and stencil with the assembler. The STEP uses a RUN 2 × 2 mm proxy for package volume only. Check the pinout independently of the KiCad passive-pin symbols.

## Simultaneous playback and heat

[The sweep](usb_power.rs) uses ARM trigger timestamps, all ten driver positions, 100 Hall sensors, the Seed workload, display, other logic, 50 mA accessory, line and speaker budget. [USB host replay](../usb-test/enumerate.rs) drives DIN and USB with all 90 musical inputs and AUX. The 1 ms windows measured a simulated 12.90 mW speaker peak and predicted 1.393 A peak at the source. The thermal replay holds that speaker peak and cycles the actual chord timing. Separate 100 mW trials stress all ten zones simultaneously, 15 ms on per 24 ms. A 100% duty control is outside the intended haptic schedule.

| 40 °C ambient, 4.75 V supply, 85% conversion | USB peak | Internal heat | Air | Hottest model node |
|---|---:|---:|---:|---:|
| USB + DIN + AUX, weak cooling | 1.398 A | 4.66 W | 46.83 °C | 63.29 °C |
| All ten at max rate, weak cooling | 1.441 A | 5.76 W | 48.42 °C | 70.49 °C |
| Same, blocked base, no rear link | 1.441 A | 5.76 W | 50.24 °C | 86.35 °C |
| Same, blocked base with link | 1.441 A | 5.76 W | 49.98 °C | 71.52 °C |
| Continuous ten, blocked base with link | 1.441 A | 6.53 W | 51.30 °C | 77.92 °C |

The air, electronics and actuator gates are 50, 85 and 70 °C. **0.02 °C air headroom is too small to qualify obstructed use.** Keep the bottom clear. The missing-link control, continuous blocked control and 45 °C cases expose thermal limits. Characterize actual current and heat at maximum volume, repeated chords and full display with lid installed. Stop at the first gate, temperature runaway or component-specific limit. Require soak measurements and a tested independent thermal cutoff before release.

The empty bay removes cell, skin and pad heat exchange. The [insulating links](bridges.tsv) to the upper perimeter remain requirements. Use a profiled 2 mm insulating converter pad with at least 60 mm² contact and 40 K/W installed resistance in parallel with the assumed 65 K/W floor path. The added SolidCraft rear link uses a 12 × 28 × 1 mm AlN strip, 0.4 mm insulating interface and 0.2 mm end bond. Require at most 150 K/W from rear source to the upper shell, including board and panel spreading. The assumed 85 K/W path to air remains. The model conservatively groups input and lead loss together. Check bond area, electrical isolation, flex, standoff tolerances and thermal spreading. Do not credit an unmeasured interface in production.

## Trace and field checks

[Connectivity-based route estimates](routes.tsv) at 35 µm copper, 20 µm via plating and elevated resistivity give 36.90 + 2.88 + 20.17 + 17.04 = 76.99 mV positive copper drop at 1.6 A using the longer inlet leg. [Whole-net totals](traces.tsv) include branches and overstate series drop. Main sections are 1 mm wide with short 0.18 mm escapes. Measure those necks and vias thermally. The input model allows 98 mΩ before U60 including the fuse and 28 mΩ inlet pair, 134 mΩ downstream including U60, return and leads. Verify by four-wire measurement. At the full-load low corner the converter sees 4.201 V, the star delivers 1.053 A, Seed sees 4.659 V, J8 sees 5.042 V and the far haptic estimate is 4.690 V. Verify transient overshoot against the [5.2 V driver ceiling](https://www.ti.com/lit/ds/symlink/drv2605l.pdf). A [5 V ±3% regulator](https://www.pololu.com/product/4085) leaves 50 mV on the upper side before overshoot.

[100 Hall sites](stray.tsv) include synthetic paired plane returns, 1.5 and 10 mm lead separation, converter leakage assumed 200 µT at 10 mm and the earlier speaker and shield estimates. The maximum increment is 0.312 counts and combined estimate is 8.049 counts. [Eddy estimates](eddy.tsv) cover ideal isolated copper rings. Twist pairs individually and keep the black printed support. Measure the switching spectra, aliasing, actuator response and [near-threshold false notes](../shield/README.md). This is a sensitivity study, with no measured EMI or immunity certification.

## Reproduce

Run [the netlist, ARM and USB tests](../verify.md) first. Save the single-threaded USB test output including stdout in $T/usb.log. From V2/segmented use a fresh scratch directory for the shell import.

```sh
rustc --edition 2021 -O rear/screen.rs -o "$T/screen"
"$T/screen"
rustc --edition 2021 -O --test closed.rs -o "$T/thermal-tests"
"$T/thermal-tests"
rustc --edition 2021 -O closed.rs -o "$T/thermal"
"$T/thermal" --rear "$T/usb.log"
rustc --edition 2021 case/import.rs -o "$T/import"
"$T/import" "$SHELL_STEP" "$T"
"$KICAD_CLI" pcb export stl -f -o "$T/shell.stl" "$T/reference.kicad_pcb"
rustc --edition 2021 -O rear/wall.rs -o "$T/wall"
"$T/wall" "$T/shell.stl"
```
