# Remote Seed daughterboard

[KiCad project](seed.kicad_pro) · [PCB](seed.kicad_pcb) · [Schematic](seed.kicad_sch) · [1:1 fit print](fit.svg) · [Harness](harness.tsv) · [Full instrument](../README.md)

![Unpopulated Seed position and J31 on the separate daughterboard](seed.png)

The carrier moves the Daisy Seed to the Model M daughterboard pocket. Populate **one Seed**. On the [full-width control deck](../controller/controller.kicad_pcb), leave the A1 module off and use its empty holes as cable terminations. The five row boards and the control deck are unchanged. This option adds one custom PCB. It frees the Seed footprint under the deck. Confirm clearance for the harness itself.

## Mechanical reference

Measured from the [Mod Mmm KiCad board](https://github.com/dcpedit/mod-mmm/blob/228b78df25835c51398d56bd28dee304df039c78/daughterboard/daughterboard.kicad_pcb), cross-checked with the [profile Gerber](https://github.com/dcpedit/mod-mmm/blob/228b78df25835c51398d56bd28dee304df039c78/daughterboard/gerber/daughterboard-Edge_Cuts.gm1) and [NPTH file](https://github.com/dcpedit/mod-mmm/blob/228b78df25835c51398d56bd28dee304df039c78/daughterboard/gerber/daughterboard-NPTH.drl). Millimetres from the upper left bounding corner (64.77, 46.99) in KiCad, positive Y down. Use the [build guide's 1.2 mm FR-4](https://github.com/dcpedit/mod-mmm#pcb-build-guild) for the case fit. The source PCB metadata says 1.6 mm. V2 uses a proposed symmetric six-layer 1.2 mm stack.

| Feature | Dimensions or centers in mm |
|---|---|
| Body | 150 × 50, R3 corners |
| Lower locating tab | Projects 1.816, overall depth 51.816. Flat tip X 13.208–34.798. R0.762 transitions. |
| H1, H2 | Ø3.5 at (12, 5) and (36, 5) |
| H3, H4 | Ø4 at (5, 25) and (145, 33) |
| Two circular profile cuts retained from the solenoid footprint | Ø2.2 at (133.43, 25.479) and (143.43, 19.479). No solenoid populated. |
| A1 pin 1 | (16.38, 1.778), front, USB toward the rear edge. Module centerline X 24. |
| J31 pin 1 | (55.23, 26.27), front, keyed 2×20 vertical IDC, pitch 2.54 mm |

The [scale print](fit.svg) uses all 16 perimeter elements and 86 holes. Check the 100 mm scale first. The reference uses a different microcontroller. Dry-fit the actual Seed, Micro USB plug, reset access, solder tails and IDC plug with strain relief. The H1/H2 footprint assumes narrow insulating guides up to 4.5 mm OD. The USB silk outline was trimmed where it crossed the board edge. Neither USB alignment nor lid clearance is proven.

## Harness and test

Use a short, keyed 40-position IDC socket breakout at J31, with 26 active conductors to the same numbered pads on the deck. The deck pattern has two separate 20-pin rows. **Map by pad number**. An IDC plug cannot directly mate with this pattern. Break out and individually solder the deck ends, insulate unused ends, and clamp the cable to the case. Check continuity before fitting the module. No connection on 1, 21 or 27–37. Use both returns 20 and 40. The control deck feeds 5 V on 39. **Insulate J31 pin 38.** It exposes the module’s own 3.3 V on the carrier. Leave that conductor out of the breakout. A1.38 on the controller is isolated. U4 powers the deck and rows independently. Disconnect the carrier from the deck before servicing the Seed via USB. J31 is specific to V2 and incompatible with the original Mod Mmm FFC.

The [Rust check](../instrument.rs) verifies each contact across both schematic exports, rejects reversed wiring, and repeats the all-key tests with an additional assumed 60 pF per analog return. The ARM runs use the direct Seed connection. There is no additional processor on the remote path. Measure loaded 5 V and 3.3 V drops, shared return noise, sensor settling, I²C rise time, audio pickup and current capacity over the final harness. An assumed 0.10 Ω round-trip VIN path at about 327 mA drops 33 mV in the stress case. Use the shortest feasible breakout. Do not release this variant on digital continuity alone.
