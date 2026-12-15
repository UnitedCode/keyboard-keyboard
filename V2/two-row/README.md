# Keyboard Keyboard V2 · two-row prototype

**Historical two-row fixture.** The [segmented V2 instrument](../segmented/README.md) has its own row 2 and 3 boards with revised M2 mounts and matching cable labels. Use the projects, wiring, power and firmware in that directory for the complete build.

[Physical build and bench plan](bench/README.md) · [1:1 fit sheet](bench/fit.svg) · [MIDI exercise](bench/exercise.mid)

**Bench design for 40 keys. Hold fabrication until fit and part review.** These two independent, fully routed strips test a curved playing surface with flat PCBs. They occupy the same region as rows 2 and 3 of the [one-piece V2 study](../README.md). They require a separate controller, two flex cables and a rigid switch support. The [Switch-style haptic trial](haptics.md) is optional and external.

![Two full-width strips with switch proxies, shown flat](top.png)

| KiCad 9 project | Keys | Mounts | Tilt at row center | Channels |
|---|---:|---|---:|---|
| [Row 2](row-2/row-2.kicad_pro) | 22 | H19–20 | −0.0904° | [8 + 7 + 7](row-2/channels.tsv) |
| [Row 3](row-3/row-3.kicad_pro) | 18 | H21–28 | −4.4172° | [7 + 7 + 4](row-3/channels.tsv) |

![Underside with sensors, multiplexers and two flex sockets](bottom.png)

The KiCad renders show the two boards laid flat. Each white connector is on the underside and faces the rear. The switch bodies are simplified proxies. The open space near the arrow cluster is intentional. All 40 switch origins, 40 sensor origins and 10 existing mounting locations match the original V2 coordinates. Each board is 447.04 × 19.20 × 1 mm. Keep the project tree together for the shared libraries and switch models.

## Mechanical fit

![Angled boards and insulating support rails](support.svg)

Import [pair-fit.stl](pair-fit.stl) and [support-fit.stl](support-fit.stl) **together at their shared origin in millimetres**. Disable automatic centering. The first model has both bare, drilled boards. The second models separate insulating lands, with clearance for screws and both cable paths. The upper and lower orange edges in plan are rails under each board. The side section shows a typical supported section. Sensor and magnet symbols are schematic.

- [Mod Mmm geometry](https://github.com/dcpedit/mod-mmm#the-build-stack) supplies a provisional 276.635 mm steel inner radius and 4 mm standoff. Each strip is tangent at the mean switch coordinate. The relative rotation is 4.3267° over 20.550535 mm of arc. The nominal closest bare-edge gap is 1.322 mm after accounting for thickness. This excludes tolerances and case movement.
- The rails are 2 mm wide with flat tops. Their undersides approximate the steel surface across that width. Rear rails break around mounts and connectors. The front row's cable passes below row 2 at X = 284 mm. Provide dielectric insulation, cable retention and access to the latches before closing the assembly. Verify real cable thickness, flex radius, socket latch travel, screw heads and mechanical datums. No actual plate has been measured.
- **Do not support row 2 on its two screws alone.** Both are right of center. The left span needs continuous support and retention by the switch plate or a captive frame. The rails are fit volumes for an insulating carrier. They do not define its fastening method. Account for adhesive or pad thickness when setting rail height. Do not bend the strips to compensate for a poor fit.
- Dry-fit bare templates, check the keycap clearances and loading at the center and both ends, then measure the working magnet gap and die alignment. Check key travel with and without the next row installed. Verify that the steel stays insulated and that hard playing does not move the baselines.

## Controller interface

Each strip has one [Hirose FH12-12S-0.5SH](https://www.hirose.com/product/p/CL0586-0704-0-55) 12-position, 0.5 mm pitch flex socket. Use a mating breakout per strip and check end-to-end pin numbering before applying power. The cables terminate separately at the test controller. **Never connect the two J1 sockets directly to each other.** Their analog outputs are actively selected at the same time.

| J1 contact | Signal | Proposed bench wiring to a separate Daisy Seed |
|---|---|---|
| 1, 4, 8, 12 | Ground | Common signal return, connect all four |
| 2, 3 | +3.3 V | Tie both to one qualified 3.3 V supply shared with the controller. No 5 V. |
| 5, 6, 7 | SEL0, SEL1, SEL2 | Shared across both strips, D7–D9 respectively, low bit first |
| 9, 10, 11 | ADC0, ADC1, ADC2 | Row 2 to A0–A2, row 3 to A3–A5 |

The mux outputs on each strip are independent. For each address 0–7, set the three select bits, wait for measured settling, and sample all six ADC inputs. Ignore empty channels, which are grounded. Use the channel TSVs for the actual key numbers. The existing 100-key firmware assumes a different scan map. No firmware or power routing on the parent board has been changed. This is a sensor fixture, with no audio, speaker, motor or controller carried on its PCBs.

Each key has a [DRV5053RAQDBZR](https://www.ti.com/lit/ds/symlink/drv5053.pdf), 100 nF bypass and 4.7 nF output capacitor. Each strip adds three SN74LV4051APWR muxes with local 100 nF bypass. Four copper layers retain the V2 stack. Ground and 3.3 V occupy In1 and In2. At 3.3 V the 40 sensors alone budget 108 mA / 356 mW typical, 144 mA / 475 mW at the datasheet hot maximum. Include the muxes and actual controller load when qualifying the supply. Verify far-end voltage, ground noise and settling during simultaneous address changes on the long runs and actual cables. Check thresholds and false notes under chords, thermal drift and vibration before scaling up.

## Verification record

KiCad 9.0.8 found zero ERC violations, zero DRC errors, zero opens and zero schematic parity issues on each board after refilling both inner planes. Row 2 has 25 footprint-library warnings and row 3 has 27. They concern the SOT-23-3 sensors, mounting holes and flex connector. A separate comparison against installed and project footprints matched pad identifiers, local centers, sizes, drills, layer sets and rotation modulo 180° on all 184 footprints. Review remaining geometry, BOM, orientation and mechanical tolerances with actual parts before ordering.

From this directory, using KiCad 9 CLI and recent stable Rust, regenerate the checks and mechanical files with the following commands.

```sh
T=$(mktemp -d)
for i in 2 3; do
  P=row-$i/row-$i
  kicad-cli sch erc --format json -o "$T/erc$i.json" "$P.kicad_sch"
  kicad-cli pcb drc --schematic-parity --format json -o "$T/drc$i.json" "$P.kicad_pcb"
  kicad-cli sch export netlist -o "$T/net$i.net" "$P.kicad_sch"
  kicad-cli pcb export stl --board-only -o "$T/flat$i.stl" "$P.kicad_pcb"
done
rustc --edition 2024 check.rs -o "$T/check" && "$T/check" "$T"
```

Review the KiCad reports separately. The Rust check compares all 414 netlist pin assignments and channel maps, verifies the parent coordinates, and transforms the two 0.91 mm KiCad core meshes to the nominal 1 mm finished stack. It checks triangle edge pairing and the bare-board gap. It does not simulate fatigue, sensor noise, dynamic clearance or force transmission.
