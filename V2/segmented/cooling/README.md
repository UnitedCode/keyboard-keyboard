# Closed Model M cooling

[Carrier PCB](../seed/seed.kicad_pcb) · [3D fit fixture](kit.obj) with [materials](kit.mtl) · [DXF profiles](sections.dxf) · [Bench checks](../bench.md#closed-case-qualification) · [Reproduce](../verify.md#closed-case-model)

**Engineering prototype.** The 40 °C design keeps the lid shut and uses passive cooling. Two internal aluminum spreaders carry heat into separate regions of the lower shell. Two low-profile fin blocks on the outside sit between raised supports. No fan, vent cutouts, steel switch plate, clock reduction, lower audio setting or reduced scan rate is required in the model.

![Steady temperatures and six-hour battery temperature predictions at 40 degrees Celsius](results.svg)

## What passed

The [thermal network](../closed.rs) applies the same 4.75 V source, cable resistance and stress efficiencies as the [electrical analysis](../power.md). It counts every watt from the pack as heat, including speaker output and pack conversion losses. At 6.681 W the 100 sensors, all muxes and controls, 400 mA equivalent Seed load, display, auxiliary electronics, 100 mW rear speaker, continuous 150 mA haptic reserve and 50 mA accessory reserve run together. Charging, a 2 W speaker load and extra heat from a USB host are excluded. Use a dummy load to reproduce the continuous haptic draw on the bench.

| Full load, 40 °C ambient | Case air | Pack core | U31 | U32 | Seed hot spot | U4 |
|---|---:|---:|---:|---:|---:|---:|
| Original carrier, no cooling kit | 50.3 | 58.8 | 84.8 | 85.2 | 80.8 | 80.3 |
| Complete kit | 47.0 | 51.0 | 66.5 | 70.8 | 66.9 | 67.3 |
| Weaker cooling and poorer contacts | 48.6 | 53.1 | 71.5 | 77.3 | 71.2 | 75.2 |
| Same weaker conditions without fins | 49.7 | **55.4** | 74.1 | 79.9 | 73.3 | 75.9 |
| Underside obstructed | **53.9** | **62.4** | 81.5 | **85.9** | 79.4 | 72.2 |

Values are °C. The [476 steady cases](sweep.tsv) use 17 configurations, four electrical conditions and seven room temperatures. The original row uses the same geometry and heat inputs as the redesign. The previous single-resistance model assumed 3, 5 or 10 K/W for the whole box and omitted the direct conduction paths. Its results remain in [power.tsv](../power.tsv) as a separate reference.

The complete kit passed the normal and weaker cooling tests from 4.75 to 5.25 V in 10 mV increments at both regulator setpoint extremes at 40 °C. For the [six-hour soak](soak.tsv), full load stays on from cold start, with no timeout, protection trip or depletion credited. At 25 °C ambient the complete kit settles at 32.0 °C air, 36.0 °C pack and 55.8 °C U32. The lightweight version without external fins passes the weaker case at 35 °C. Use the complete kit for the 40 °C pilot.

[Instrument replay](replay.tsv) holds each trial's highest 48-frame speaker window continuously with all other loads at maximum. These are conservative predictions from recorded audio, separate from the six hours of simulated heating. The ARM and USB tests do not run for six real hours. Both ARM trials used the Virtual Daisy Rev4 proxy with Seed3 harness loading. The USB test used a software bus. There is no temperature feedback into the CPU or analog model.

| Recorded workload | Speaker peak | Predicted hottest IC at 40 °C |
|---|---:|---:|
| Standalone, nine chords | 75.30 mW | 70.6 °C |
| Moving keys, DIN, AUX and reference fault | 91.55 mW | 70.7 °C |
| USB, DIN, AUX and 90 panel notes | 87.59 mW | 70.7 °C |

## Mechanical design

![Exploded assembly through the lower case](assembly.svg)

![Carrier underside, with the small power interface at left and the longer Seed contact between the headers](carrier.png)

All dimensions below are mm. The layout is an editable [Rust fixture](layout.rs). The fixture checks its own rectangular bodies for overlaps. Import the OBJ and MTL together using mm. Positive Y runs toward the player. The two bay samples float independently within the shell. The solid PCB blocks and pack are clearance references. The DXF includes closed outlines for the spreaders, the extrusion cross sections, the two bosses, five dielectric pads, the lid strip and the formed saddle cross section. It omits tooling and bend allowances. Check the 190 mm span before use.

1. **Carrier.** Keep the 150 × 50 Mod Mmm body, tab and holes. The new 18 × 16 masked ground area uses seven additional 0.30 mm drilled vias on the common return trace. It picks up four existing ground vias. Center a 16 × 14 insulating pad at (123.23, 9.01) measured from the carrier rear-left in component view. Center an 8 × 30 pad at (24, 25) between the Seed header rows. The rear silk markers include 0.5 mm allowance per edge. The power pad crosses a VIN via. Solder mask alone cannot insulate the metal.
2. **Power-side spreader.** Bond a 190 × 95 × 1 aluminum blank to a flat internal floor area. Support the board independently 3 mm above it. Use 2.2 mm bosses matching the pads with 0.8 mm working interface thickness. Limit exposed solder tails to 2 mm below the board in this fixture. Insulate the whole header region and check lateral slip, relief for posts and every solder joint. Use mechanical stops. Never load the board by tightening against an unsupported pad.
3. **Seed3.** The 8 mm wide, 1.5 mm thick formed aluminum saddle reaches over the header from the spreader to an 8 × 8 dielectric on the MCU. Its nominal underside is 18.1 mm above the spreader surface. Center the pad on the actual package, nominally (24, 22.4) in the carrier frame. Confirm module height, package identity, header clearance, reset and boot access on the actual [Seed3 revision](https://docs.daisy.audio/hardware/Seed3/). Fit an insulating sleeve clear of the contact face. Set hard stops before installing the module. No fastening force through the chip or header pins.
4. **Deck.** Heat from the TSR 1-2433 at U4 goes through a 10 × 6 dielectric pad to a 60 × 14 × 0.5 isolated aluminum strip bonded inside the rear bezel. Center the contact over U4, nominal deck coordinate (285.27, 5.54) from the left and rear. The strip runs along the width. The deck sits at 11.85°. Fit the strip to that angle, retaining a serviceable lid without load on the SIP leads. This separate bezel part appears in the DXF. It is outside the lower-bay OBJ.
5. **Battery side.** Use a second independent 190 × 95 × 1 spreader with a removable insulated cradle, open sides and 110 × 75 soft liner under the [118 × 82 × 24 V50](https://voltaicsystems.com/V50/). Reserve at least 25.8 mm from the inside floor before straps, clearance and plugs. Retain only the enclosure. Do not open, clamp, drill, glue to or modify the pack. Keep clear of wiring, switch magnets and fastener tips. Obtain vendor acceptance for the intended enclosed use.
6. **Exterior.** Couple one 190 × 95 black anodized aluminum fin block to each floor region across the intact plastic. Require 12,000 mm² effective bonded area per region, void-free interface film, secondary retention and electrical isolation. Each has a 2 mm base and nineteen 1 × 12 fins on 10 mm centers running front to rear. Radius all edges, guard the fins and carry weight on separate nonslip supports. Leave both ends open and at least 10 mm below the fins. This requires roughly 24 mm under the rear before tolerance and film. Raise the front as needed to retain the playing angle. Four main aluminum pieces total about 410 g before smaller hardware.

A candidate interface is [Bergquist GAP PAD TGP 3000](https://next.henkel-adhesives.com/us/en/products/thermal-management-materials/central-pdp.html/bergquist-gap-pad-tgp-3000/112647IB.html). Select stock thickness from measured gaps, force and compression data. Use low-force insulating material and rigid stops. Use the assumed conductivity only after validating the stack, including all bond lines.

**Fit is open.** A [full-size Model M reference](https://www.clickykeyboards.com/frequently-asked-questions/) gives 492 × 210 × 44 external dimensions. The two samples span 400 × 95 in plan. There is no measured interior scan. A 24 mm pack under a curved switch assembly is a particular risk. Dry-fit blanks against ribs, all 62 frame seats, feet, the actual module pocket, speaker, cables, and USB and IDC plugs. The supports must bridge each bay. No posts or cable runs may go through the pack. Preserve all switch datums. If the clearances or contact areas cannot be met, stop and revise the lower housing before ordering. Do not force the case closed.

## What the model assumes

- A 447 × 170 projected floor, 26 mm effective sides and 2.5 mm plastic at 0.18 W/m·K. Separate loss paths for exposed base, upper surfaces and both cooling regions. Still-air coefficients in W/m²·K are 9 upper and 7 underside including radiation. Only added fin area gets 2.5 convection with a 0.85 effectiveness factor. Interior wall convection is 2.5–3. PCB exchange uses 5 for both faces combined and 4 radiative per exposed face. These are engineering assumptions. The model has no vent flow, solar load or measured desk temperature.
- The [LM66100](https://www.ti.com/lit/ds/symlink/lm66100.pdf#page=4) and [TPSM83101](https://www.ti.com/lit/ds/symlink/tpsm83100.pdf#page=4) comparisons use 192 and 100 K/W to air for the original carrier. The new paths use 52 and 33.2 K/W junction-to-board proxies plus a 1.2 mm board thickness with three and eight copper barrels in parallel with half the dielectric area each. Copper and laminate are 360 and 0.3 W/m·K, plating 20 µm, lateral spreading 8 K/W. These vendor metrics are fixture dependent. The Bare control removes the cooler and added vias using the board model.
- 70% of the 1.65 W Seed budget is assigned to the processor hot spot. The saddle and U4 paths are assumed at 75 and 100 K/W end-to-end. U4 also has a 40 K/W path to the deck. The alternate Weak case raises these to 140, 140 and 55, reduces external cooling by 25%, doubles the pad/contact resistances, and uses 15 µm plating and 14 K/W lateral spreading. NoLid and NoSaddle tests intentionally show failures with weak package paths. Uneven places 90% of Seed heat at the processor and doubles its board resistance. The saddle brings that peak from 87.8 to 81.5 °C.
- Power balance is checked against the pack model. A backward Euler solve every six seconds includes assumed heat capacities in J/K, listed in MASS. Tests check steady energy conservation, symmetry, cooling after switch-off, agreement with one-second steps and the original electrical budget. The thermal time constants, local gradients and resistance values need calibration. The node assigned to the pack core uses 3 K/W to its enclosure. Doubling that reaches 54.6 °C. The core cannot be inferred reliably from an uncalibrated shell probe.

## Stop conditions

Require case air below 50 °C, modeled pack core below 55 °C, hottest IC below 85 °C, and the haptic location below 70 °C or any lower part-specific limit. These are design screens. Check [actuator limits](https://www.vybronics.com/wp-content/uploads/datasheet-files/Vybronics-VG1036001D-datasheet.pdf#page=3) and actual materials. Measure accessible surfaces separately. The [V50 protection](https://voltaicsystems.com/V50/) specifies 60 °C output cutoff and automatic recovery in always-on mode. Do not depend on that cutoff for normal operation. The instrument has no independent thermal disconnect.

Blocked cooling first misses the air target at simulated minute 83. At 85% U32 efficiency combined with the Weak case, U32 reaches 91.8 °C. Keep the 90% efficiency requirement. Reject a bag, fabric, direct sun, obstructed fins or simultaneous charging. No 45 °C ambient rating is proposed. Complete [the physical tests](../bench.md#closed-case-qualification) before approving any build.
