# Thermal layout review · Keyboard Keyboard V2

**Both builds need measured ventilation at 45 °C.** The carrier conducts heat away from the two packages more effectively. The keyboard still produces nearly the same total heat. Keep the existing enclosure and keep fabrication on hold until closed-shell tests verify airflow and temperatures.

[KiCad carrier](../sidecar/sidecar.kicad_pcb) · [Gallery](views/index.html#thermal) · [Local comparison](spreading.tsv) · [45 °C sweep](../rear/hot-45.tsv)

## What changed

Only the two-layer 143 × 52.3 mm carrier changed. The five rows and control deck keep their copper, stack and mounting. The Seed3, its side USB overhang and the ST-Link service space are unchanged. No change to power limits, fan parts, workloads or pad geometry.

- **U60** has three new BUS vias and five RUN vias. Separate top and bottom copper spreads heat away from each side of the eFuse. Never bridge the two nets. The protected supply trunk widens to 1.95 mm where clearance allows. See the [TI eFuse layout guidance](https://www.ti.com/lit/ds/symlink/tps25947.pdf#page=63).
- **U32** has four new GND vias. The input and output each get a local front pour and 1.30 mm capacitor approaches. The ground fill continues under the module. See the [TI module layout guidance](https://www.ti.com/lit/ds/symlink/tpsm83100.pdf#page=17).
- The twelve vias use 0.60 mm pads and 0.30 mm drills. Each new drill clears the nominal exposed land rectangles by at least 0.24 mm, even on the same net. Confirm mask expansion, registration and hole plating with the fabricator. No filled or capped via-in-pad process is assumed.

At the 60 µm finished copper floor, the [routed positive path](../case/recess/routes.tsv) from the longer J60 leg through F60 and U60 to J62 drops from 46.484 to 43.870 mΩ, excluding parts. The separate J62 to U32 path goes from 26.701 to 21.450 mΩ. The all-series trace inventory charges every branch and every via in series, even parallel heat vias. Use the routed path table for comparison. Both estimates omit parallel pours. At 1.15 A the common path saves about 3.46 mW, much less than the instrument load. Keep the existing higher electrical resistance allowances in qualification.

## What the local model measures

![Temperature rise per watt](views/spreading.png)

The [Rust solver](spreading.rs) compares revision `3311271` with the new KiCad fill. Each 24 × 20 mm window receives 1 W, split equally across U60 lands 5 and 6 or U32 ground lands 2, 3, 6 and 7. It samples saved polygons, tracks, rotated pads, holes and plated barrels on both faces. The result is a comparative thermal resistance. The plot shows an 18 × 11 mm crop at 0.10 mm spacing.

| Heat source | Mean land rise at 0.05 mm before | Revised | Reduction across three grids |
|---|---:|---:|---:|
| USB eFuse | 116.64 K/W | 86.85 K/W | 25.5–25.9% |
| Deck regulator | 52.47 K/W | 49.96 K/W | 4.4–4.8% |

The two sheets use 385 W/(m·K) copper at 60 µm per face, 20 µm via plating and a 1.04 mm FR4 core at 0.30 W/(m·K). Heat crosses the dielectric and barrels. The fixed shell receives heat through the [existing contact regions](../case/recess/contact.tsv), assuming 1.3 W/(m·K), 85% coverage and 5.666 mm thickness. Top and cut faces are insulated. Each solution must reject 1 W within 10 µW. Repeat at 0.10, 0.08 and 0.05 mm to check sensitivity to raster placement.

Small windows restrict lateral spreading. The uniform minimum gap can overstate contact. The split injection, core approximation, pad coverage, material properties and package-to-land heat split need bench correlation. The model excludes package internals and cannot predict junction temperature by itself.

## Closed Model M shell at 45 °C

[Revised sweep](../rear/hot-45.tsv) · [Previous geometry](../rear/hot-before-45.tsv) · [Original thermal budget](../rear/hot-budget-45.tsv) · [Airflow and fan assumptions](../controller/fan.md#45-c-ambient)

The original budget control reproduces the previous 168 rows at their reported precision. The two geometry runs apply the largest peak across all three meshes, plus the existing 10% contact penalty. U32 replaces the original 33 K/W strip branch with 60.61 K/W before and 58.25 K/W after. The separate path to air remains. U60 uses the larger of the 85 K/W provisional allowance and the local peak with penalty, applied to peak inlet current squared times 60 mΩ. Adding this to the shared board temperature deliberately overlaps some spreading. This conservative screen does not inject the heat twice into the energy balance. The controller model, protection and power budgets remain identical across runs.

Each geometry uses a two-hour transient and steady solution for both the ten-zone pulse train and a USB, DIN and AUX performance. Each has three surface conditions and seven exchange rates. The fan also has three thermostat thresholds. Speaker uses 100 mW audio and a 50 mA accessory in the stress run. The alternative fits the 40 mA fan in place of the speaker and leaves J10 open. [Fan spin-up](../rear/fan-dc.tsv) is a separate electrical corner. The full ten-zone stress drives 15 ms on and 9 ms off. These are model scenarios with unequal numbers per build, so the pass count does not estimate reliability.

| Desk, ten zones, zero exchange | Speaker | Fan |
|---|---:|---:|
| U60 screen before → after | 70.64 → 66.23 °C | 69.78 → 65.61 °C |
| U32 model node before → after | 55.54 → 55.39 °C | 54.96 → 54.82 °C |
| Internal air before → after | 51.305 → 51.303 °C | 51.292 → 51.290 °C |
| Revised air with 0.40 CFM exchange | 49.364 °C | 49.355 °C |

Speaker passed 27 of 42 cases and fan passed 78 of 126. The 63 holds are all over the 50 °C air limit. Worst electronics reached 80.35 °C against 85 °C, and the hottest actuator reached 62.43 °C against 70 °C. With the base covered and weak exterior cooling, 0.40 CFM fails and 0.75 CFM passes both. No measured installed airflow is available. Free-air fan specifications and recirculation cannot establish a pass. The speaker has no active air mover.

The less intense USB, DIN and AUX replay on a desk at zero exchange reaches 49.983 °C with the speaker and 50.144 °C with the fan. This difference is small relative to modeling uncertainty. A fan that consumes power while exchanging no air receives no cooling credit. Measure the installed flow, cavity temperature and package temperatures before relying on either result.

## How to reproduce

From `V2/segmented`, follow [the replay commands](../rear/qualification.md#reproduce). Rerun the local solver before compiling the enclosure model whenever copper or contact geometry changes. The optional second output path writes an SVG comparison. Check [power and cooling on the bench](../bench.md) before changing the build rating.
