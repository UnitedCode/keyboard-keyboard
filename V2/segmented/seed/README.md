# Seed3 instrument daughterboard

**[Current side-access build](../case/recess/README.md)** uses [sidecar](../sidecar/sidecar.kicad_pro). Use its placement and H3 coordinates. The rear-facing board and fit print below are the earlier revision.

[KiCad project](seed.kicad_pro) · [PCB](seed.kicad_pcb) · [Schematic](seed.kicad_sch) · [1:1 fit print](fit.svg) · [Harness](harness.tsv) · [Full instrument](../README.md)

![Seed3 with USB-C toward the rear, J31 and U31 with J32 and J33 pads](seed.png)

Fit one [Daisy Seed3 65 MB](https://docs.daisy.audio/hardware/Seed3/) on this carrier. The [deck A1 holes](../controller/controller.kicad_pcb) terminate the harness. Leave that module unpopulated. This version regulates the deck separately with U32. Read the [power analysis](../power.md) and [system wiring](../standalone.md) before connecting any supply.

The KiCad model variable SEED3_MODELS points at the folder containing ES_Daisy_Seed3_Rev5.step from the [official archive](https://daisy.nyc3.cdn.digitaloceanspaces.com/products/seed3/Seed3-models.zip). The trial STEP Z offset is 3.5 mm. Use the [pin trim and mounting instructions](../case/README.md). The [JST PH](https://www.jst.com/wp-content/uploads/2025/06/ePH.pdf#page=4) and [SIU](https://www.ti.com/lit/ds/symlink/tpsm83100.pdf#page=21) local models are simplified envelopes. Verify vertical clearance with real hardware. Reserve room for both mated vertical plugs. The board and symbol use the original 40-pin pattern. The 40 drill locations, diameters and pad sizes were compared with DAISY_SEED in the [vendor library](https://daisy.nyc3.cdn.digitaloceanspaces.com/libraries/DaisyKiCad-main.zip).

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
| J31 pin 1 | (55.23, 26.27), front, 2×20 wired lands, pitch 2.54 mm |
| J32 and J33 pin 1 | (106.23, 11.01) and (139.23, 11.01). Both positive. J33 moved 10 mm right from the direct feed. |

The [scale print](fit.svg) uses all 16 perimeter elements and 86 holes. Check the 100 mm scale first. The reference uses a different microcontroller. Dry-fit the actual Seed, USB-C plug, reset access, solder tails and loom with strain relief. The H1/H2 footprint assumes narrow insulating guides up to 4.5 mm OD. The USB silk outline was trimmed where it crossed the board edge. The lower-case service gauge cleared before the inlet was installed in simulation. The [plug-in inlet](../inlet/README.md) now occupies the recess. Wire J70 directly to J34, 1 D+, 2 D−, 3 GND. No raw VBUS. Keep the Seed socket empty.

## Harness and test

Leave the tall IDC header out. Direct-solder **25 wires** to the same numbered deck holes. Use 2–20, 22–26 and 40. The deck pattern cannot accept an IDC plug. Insulate all other ends separately, including 38 (module 3.3 V) and 39 (protected VIN). Keep both ground returns. Check pin numbers with a fixture and clamp the harness. This differs from the original Mod Mmm FFC and the earlier 26-wire V2 cable.

**J32 is the only carrier power input.** Its switched, fused 5 V goes through U31 to the Seed3 and U32. U32 supplies J33 at 5.155 V nominal. Connect J33 only to the deck J8. Use pad 1 positive and pad 2 ground at both ends. J32 and J33 have identical housings. Label and restrain the harnesses before installation. Feeding J33 would bypass U31. Make no connection to raw cells.

The [network runner](../instrument.rs) verifies the five flex pin maps, J31 wiring, J32, U31, U32, C31–37, R31–32, J33 and the deck supply landing against KiCad exports. The remote model adds 60 pF to each analog return. Measure signal settling, common impedance, I²C rise time, audio noise and the separate J8 voltage drop on the assembled harness.

## Copper verification

Eleven ground vias couple the power area to a masked 18 × 16 mm ground zone. The VIN via inside this area has separate clearance. Leave the underside insulated and clear. No external heatsinks or clamping hardware are used.

The saved planes include manually generated clearances around the new power vias. KiCad 9 CLI checked the saved fills. Before plotting, refill all zones in the PCB editor, save, inspect the return paths and thermal connections at U31 and U32, and repeat [DRC and the other board checks](../verify.md#board-and-fit-checks).
