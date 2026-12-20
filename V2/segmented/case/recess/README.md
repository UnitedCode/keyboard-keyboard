# V2 · flush rear ports

Open **Keyboard-Keyboard-V2-Flush.sc**. Facing the back, the recess carries **LINE IN · USB-C power + MIDI · LINE OUT**. The Seed stays inside, offset from the opening. The DIN sockets remain above the seam at the donor positions.

The original recessed wall is the mating surface. The earlier faceplate, tray and sidewalls are gone. A separate 0.4 mm liner fits entirely within the original USB opening to conceal the board. The liner can be omitted without moving the connectors. Its exposed face and the three connector mouths all sit at Y 89.7918 mm in the shell coordinate system.

## Mounting

| Rear view | X mm | Center Z mm | Shell opening | Trial straight plug |
|---|---:|---:|---|---|
| LINE IN | −98.65 | 9.85 | Ø6.6 mm | Ø8.5 × 32 mm |
| USB-C | −117 | 9.85 | Existing slot | 12 × 7 × 28 mm |
| LINE OUT | −135.35 | 9.85 | Ø6.6 mm | Ø8.5 × 32 mm |

- Verify the donor and actual parts before drilling. The only proposed new openings are two round holes in the 2.29 mm recessed wall, 18.35 mm either side of USB-C. Skip the Rev C drilling template. Dimensions are nominal CAD coordinates.
- The [depth check](depth.tsv) compares the frontmost exported connector points with the uncut case. It samples both bore perimeters and a 1 mm surrounding band at one-degree intervals. All 1,440 rays intersected the original wall. The predicted protrusion is zero at each port. This does not include hardware or case manufacturing tolerances.
- The modeled straight plugs have 8.1 mm between adjacent overmolds. Check shoulder reach, boot clearance, extraction forces and right-angle plugs on hardware. The recess is about 49.2 mm wide at its narrow end and 19.9 mm deep.
- The USB board sits at (−126.6, 89.2168, 7.05) mm. H70/H71 sit at Y 86.7168. All support hardware stays inside. The liner is cosmetic. Transfer plug loads through the internal shelf and posts. Confirm the retention method and strain relief on a mock-up.
- Each approximate PJ320E model has a 7.3 × 11.4 × 5.8 mm body and a 2.8 mm nose with Ø5.8 outer and Ø3.5 inner opening. Rotate the jacks so the solder tabs point up. The internal brackets show the mounting volume with a 0.15 mm wall bond allowance. Verify lug relief, insulating clearance over the carrier and physical retention.
- The Seed3 carrier and J31–J33 envelopes keep the prior offset from Rev C of (+38.5, +0.8, +2.55) mm. The bounding corner is (−102.5, 86.23, 4.05) mm. The empty service socket faces solid plastic. The locator has 1 mm nominal lateral clearance. The H1–H4 supports allow 0.2 mm underneath for bonding. Check actual hardware and pin trim.

## Wiring

Keep the nine routed boards and [protected inlet wiring](../../inlet/README.md). The KiCad projects retain their original population. Omit J64/J65 on the rear board and leave J66/J67 unwired. Use screened stereo leads directly to the vacant controller jack pads. Connect IN to J1 and OUT to J2, T to left, R1 to right, R2 and sleeve to ground. Confirm contact identities with a TRS plug.

| Path | Jacket length | Assumed OD | Centerline bend |
|---|---:|---:|---:|
| IN to J1 breakout | 322.4 mm | 2.4 mm | 7 mm |
| OUT to J2 breakout | 364.0 mm | 2.4 mm | 7 mm |
| J70 to J34 data breakout | 55.6 mm | 2 mm | 4.6 mm minimum sampled |

These are modeled centerlines excluding tails and service slack. The two audio leads exit above the jacks and pass forward of the rib at X 76.5. Support the run above the speaker and away from class-D leads. Check crosstalk with the speaker, display and haptics active. Verify the chosen cables can meet the assumed diameters and static bends.

The data pair arches over the Seed to J34. Route D+, D− and ground only. The jacket leaves 4.4 mm of the original 60 mm target for both ends. Measure the terminated length. Verify the 90 Ω harness with an eye test and host enumeration in both orientations. The check reserves local exit spaces for power and CC. Full power and CC runs, solder joints, retention clips and the actual upper shell remain outside this test.

## Virtual checks

- SolidCraft checked 1,792 bodies with five external plug gauges and both wire spaces. No skipped pairs, budget cutoff or truncation. The 52 overlaps match the earlier categories. J32/J33 plug envelopes intersect their own carrier models 28 times. The remaining 24 are within the Seed (3), deck (11) and row assemblies (2 each). No new overlap involved the case, supports, liner, plugs, jacks or cables. The inspection skips pairs inside a single occurrence.
- [Movement replay](move.json) moved 50 occurrences by +12 mm and back individually. All 799 transforms returned within 0.001 mm. When repositioning, select related supports and harnesses together and regenerate cable paths.
- The [100-sensor power field estimate](stray.tsv) peaked at 8.0498 combined ADC counts at HE81, versus 8.0497 in the previous insert. This model uses approximate power paths and the previous haptic assumptions. It excludes signal-wire pickup and actual speaker leakage. It cannot certify false-trigger immunity.
- Six geometry tests and the current cancellation test passed. This is a mechanical trial. Recheck case closure, heat paths, analog noise, USB signal integrity and full-load temperatures on hardware before fabrication approval.

## Rebuild

From V2/segmented follow the [original prerequisites](../solidcraft.md#rebuild-locally) with a separate absolute OUT directory and SolidCraft CLI executable C. Use the fitted native file for inspection. The raw STEP precedes the bore, liner and support operations. View and motion scripts depend on the KiCad and SolidCraft import order.

```sh
set -eu
rustc --edition 2021 --test case/solidcraft.rs -o "$T/tests"
"$T/tests"
rustc --edition 2021 -O case/solidcraft.rs -o "$T/export"
"$T/export" "$SHELL_STEP" "$T" "$OUT" --recess
rustc --edition 2021 case/import.rs -o "$T/import"
for part in Shell inlet Line-jack
do
    "$T/import" "$OUT/Parts/$part.step" "$T"
    "$KICAD_CLI" pcb export stl --force -o "$T/$part.stl" "$T/reference.kicad_pcb"
done
rustc --edition 2021 -O rear/wall.rs -o "$T/wall"
"$T/wall" "$T/Shell.stl" --flush "$T" "$OUT/Placement.tsv"
P="$OUT/Keyboard-Keyboard-V2"
"$C" run case/recess/fit.json --in "$P.step" --save "$P-Flush.sc" --results --json-out "$T/built.out"
"$C" run case/recess/check-fit.json --in "$P-Flush.sc" --results --json-out "$T/fit.out"
"$C" run case/recess/move.json --in "$P-Flush.sc" --results --json-out "$T/move.out"
"$C" run case/recess/interior.json --in "$P-Flush.sc" --save "$P-Interior.sc"
rustc --edition 2021 --test rear/screen.rs -o "$T/field-test"
"$T/field-test"
rustc --edition 2021 -O rear/screen.rs -o "$T/screen"
"$T/screen" --recess
```
