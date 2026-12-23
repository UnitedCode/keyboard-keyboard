# Keyboard Keyboard V2

**Current design · [five rigid rows, a control deck, a lowered Seed3 carrier and a detachable USB-C and audio board](segmented/README.md)**

[Controller PCB](segmented/controller/controller.kicad_pcb) · [Daisy carrier](segmented/sidecar/sidecar.kicad_pro) · [USB and audio](segmented/io/io.kicad_pro) · [Release checks](segmented/release/README.md) · [Top-left encoder](segmented/README.md#top-left-control) · [Power and heat](segmented/README.md#power-heat-sound-and-feedback) · [Virtual tests](segmented/verify.md)

[Earlier layout reference](segmented/six.png)

## Historical one-piece design study

The rest of this page records the previous iteration, including its original V1 issue review. Use the segmented design above for current wiring, firmware and testing. Keep the earlier study for dimensional regression checks. Do not fabricate it or apply its pin 38 wiring to the segmented controller.

**Full 100-key virtual prototype** · [KiCad PCB](keyboard-v2.kicad_pcb) · [Schematic](keyboard-v2.kicad_sch) · [Electrical simulation](analysis/virtual.md) · [Curved mesh](mechanical/curved-fit.stl)

**Engineering prototype · fabrication on hold.** Start with the [Model M curvature decision](mechanical/README.md) and [power, heat and Hall results](analysis/README.md). Open [keyboard-v2.kicad_pro](keyboard-v2.kicad_pro) in KiCad 9 with the repository intact. The original project stays at its existing path, including its shared HE60 library and historical production files.

![V2 with the original outline and a wired speaker connection](board.png)

The routed version preserves all 36 edge primitives, 54 mounting holes and the positions and orientations of the 100 switches, 100 sensors, 12 pots, J1–J5 and A1. The flat bounding box is 447.040 × 162.814 mm. **No speaker tab, driver body or speaker mounting holes.** The image is a placement preview with approximate switch, jack and pot models. It omits the case, display assembly, wiring, Seed and some connectors. Use actual mating parts to check clearance.

![V2 underside showing the Hall sensors, filters and muxes](underside.png)

The center strips from the [two-row experiment](two-row/README.md) have been adapted for the [new frame and ribbon paths](segmented/mounts.svg). Use the versions in the segmented folder.

## Revision review

| Finding | V2 action | Still to prove |
|---|---|---|
| [Original U1 short, missing enable and stale ground fill](../V1/keyboard_keyboard/kicad/validation/README.md) | Carry forward the repaired design. U1 pads 4/5/8 are grounded, 6 high, 7 and 9 independently NC. Pot ADC remains A1.35, A1.33 NC. | The pin regression includes an intentionally shorted negative control. Existing hardware remains unchanged. |
| Schematic and PCB checks | Correct power flags, unused pins, duplicate mux labels and jack pad definitions. Remove orphan copper, correct silk conflicts, strengthen narrow Hall grounds and refill zones. Specify 10 kΩ linear pots and 1 kΩ LED resistors. | Resolve remaining library differences against ordered parts. |
| [Hot-room report and sensor load](../V1/circuits/issue-triage.md) | Specify 100 DRV5053RAQDBZR, with [DBZ pinout](https://www.ti.com/lit/ds/symlink/drv5053.pdf) 1 supply, 2 output, 3 ground. Retain 100 nF bypass, 4.7 nF filters and the shared A1.38 supply. | Measure current, thermal headroom, magnetic stroke, drift, ADC settling and velocity. The lower-power candidate changes the transfer function. |
| External power and USB | Replace the two unpopulated J6/J7 headers with keyed J8. Leave carrier USB pads A1.36/37 NC. Seed onboard USB remains physically on the module. | The old carrier USB header option is lost. Confirm access, supply isolation and cable support. |
| MIDI input | Power U2 6N138 from VIN, pull its output up to 3.3 V through 2.2 kΩ, isolate input shield J4.3, add U1/U2 bypass. | Check JST-to-DIN wiring, polarity, optocoupler delay and logic levels at 31,250 baud. JST positions are not DIN numbering. |
| Wired speaker | Add U3 mono amplifier, J9 cable socket and J10 enable. Preserve stereo line out. | Check cable exit, actual speaker, interference, clipping and temperature. The MIDI firmware does not generate local synth audio. |
| [Keyboard flex](https://github.com/UnitedCode/keyboard-keyboard/issues/12) and [insulation](https://github.com/UnitedCode/keyboard-keyboard/issues/13) | Preserve the envelope and map mounting points for an insulating support. | Fit the display, controls, connector latches and underside components to the actual shell and steel. The [screen holder](https://github.com/UnitedCode/keyboard-keyboard/issues/5) and [power holder](https://github.com/UnitedCode/keyboard-keyboard/issues/8) remain mechanical work. |

## Prototype connections

| Interface | Assignment |
|---|---|
| J8, Micro-Fit 3.0 43650-0215 | Pin 1 regulated +5 V to VIN, pin 2 ground. Design assumption is a switched, fused 2 A external harness. No onboard fuse, polarity protection or source selection. Do not apply higher Seed VIN voltages or power through USB simultaneously. |
| A1.38 | Seed digital 3.3 V feeds the inherited net named +3.3VA. A1.21 remains unused. |
| J9, JST PH B2B-PH-K, 2 mm | Pin 1 U3.8 OUT−, pin 2 U3.5 OUT+. Use a passive wired 4 Ω speaker, e.g. [3 W enclosed PH example](https://www.adafruit.com/product/3351). Both outputs are driven. Keep both isolated from ground. |
| J10 | Leave open for shutdown via R11. Fit the shunt to enable. R9 and R10 sum the Seed outputs via 270 kΩ each. C304 and C305 couple the inputs. |
| J11 | Optional wire pads on the front. Pad 1 is a logic trigger from A1.11 through R12 (1 kΩ), held low by R13 (100 kΩ). Pad 2 is ground. Use a high impedance 3.3 V compatible external driver with separate actuator power. Strain-relieve to the case. Existing firmware leaves this inactive. |
| J4 / J5 | Five-position PH input / output harnesses. Positions 2 and 4 carry the loop. Position 3 is open on input and grounded on output. Positions 1 and 5 unused. |

The monolithic study uses a symmetric 0.50 mm four-layer trial stack with 35 µm copper, 0.08 mm prepregs, 0.18 mm core and 0.01 mm mask per face. In1 is ground, In2 carries 3.3 V with local routing. The [curved fit file](mechanical/curved-fit.stl) models bare board geometry only. The [original flat-row concept](mechanical/section.svg) has since been routed as six separate boards. Neither is released for production. Do not order from V1 manufacturing exports.

## Verification

KiCad 9.0.8 reported zero ERC and DRC errors, zero unconnected items and zero schematic parity issues. Remaining warnings were **199 footprint-library differences** and **two symbol-library differences** (U1/U2). A separate local comparison found matching pad numbers, local centers, sizes and drill definitions against the installed footprints. That check did not verify pad rotation, mask, part orientation or package fit. The project retains the existing rule settings.

Run from V2 with KiCad CLI and a recent stable Rust toolchain. Use a fresh scratch directory. The Rust tools regenerate the checked-in analysis and mechanical outputs.

```sh
T=$(mktemp -d)
kicad-cli sch erc --format json -o "$T/erc.json" keyboard-v2.kicad_sch
kicad-cli sch export netlist -o "$T/v2.net" keyboard-v2.kicad_sch
kicad-cli pcb drc --schematic-parity --format json -o "$T/drc.json" keyboard-v2.kicad_pcb
rustc --edition 2024 --test analysis/check.rs -o "$T/tests" && "$T/tests"
rustc --edition 2024 analysis/check.rs -o "$T/check" && "$T/check" "$T/v2.net"
kicad-cli pcb export stl --board-only -o "$T/flat.stl" keyboard-v2.kicad_pcb
rustc --edition 2024 -O analysis/curve.rs -o "$T/curve" && "$T/curve" "$T/flat.stl"
```

The checks compare 1,156 pin assignments against the frozen repaired baseline plus explicit V2 changes, compare 272 mechanical anchors and the exact edge records, and validate the curved mesh for paired edges. The file readers target KiCad 9 formatting. Review any changes in exports before updating expectations.
