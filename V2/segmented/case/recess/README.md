# V2 · one covered rear insert

Open **Keyboard-Keyboard-V2-Pocket.sc**. The two DIN sockets retain the donor registration above the seam. Facing the back, the insert reads **LINE IN · USB-C power + MIDI · LINE OUT**. It covers the PCB from below. All three openings are in a new removable part. Keep the donor cable recess intact. Skip the Rev C audio drilling template.

## Placement

The routed Seed3 carrier moves as a unit, including its J31 harness and J32/J33 plug envelopes. The offset is +38.5 mm in X toward the center, +0.8 mm toward the rear and +2.55 mm up. The carrier bounding corner is now (−102.5, 86.23, 4.05) mm. The module's service socket faces solid plastic. Leave it empty. The carrier at +36 mm intersected the shell locator. This version has 1 mm of nominal lateral gap at that locator.

- The four supports follow H1–H4. The model allows 0.2 mm underneath for bonding. Validate seating, actual post heights, guide hardware and pin trim before building.
- The inlet moves 1.8 mm toward the back. H70/H71 now sit at Y 105.5. The snap-in or bonded retention method and strain relief still need detailing. The tray and ledges show the required volumes.
- The recess is about 49.2 mm wide at the narrow end and 19.9 mm deep. The jack model uses a 7.3 × 11.4 × 5.8 mm body and a 2.8 mm nose with a nominal Ø5.8 outer and Ø3.5 inner opening. Check the actual PJ320E variant and lugs against the tray. The body comes from the project's approximate envelope.

| Rear view | X mm | Center Z mm | Trial straight plug |
|---|---:|---:|---|
| LINE IN | −100.5 | 9.85 | Ø8.5 × 32 mm |
| USB-C | −117 | 9.85 | 12 × 7 × 28 mm |
| LINE OUT | −133.5 | 9.85 | Ø8.5 × 32 mm |

The edge gap between adjacent overmolds is 16.5 − 6 − 4.25 = **6.25 mm**. The gauges check simultaneous external bodies. Test plug shoulder reach through the faceplate, cable boots, right-angle plugs and extraction loads with physical samples.

## Assembly differences from Rev C

Keep the original nine PCBs and [protected inlet wiring](../../inlet/README.md). The KiCad projects retain their original population. For this trial omit J64/J65 on the rear board and leave J66/J67 unwired. Mount one jack on each insert ledge. Use screened stereo leads directly to the vacant controller jack pads. Connect IN to J1 and OUT to J2, T to left, R1 to right, R2 and sleeve to ground. Confirm contact identities by continuity with a TRS plug.

| Path | Jacket length | Assumed OD | Centerline bend |
|---|---:|---:|---:|
| IN to J1 breakout | 371.5 mm | 2.4 mm | 7 mm |
| OUT to J2 breakout | 390.5 mm | 2.4 mm | 7 mm |
| J70 to J34 data breakout | 57.8 mm | 2 mm | 4.2 mm minimum sampled |

These are modeled centerlines, excluding exposed tails and service slack. The two audio leads exit sideways under the jacks through the 21 mm factory throat, then pass forward of the rib at X 76.5. Support the run above the speaker and away from class-D leads. Verify noise and crosstalk with the speaker, display and haptics active. The cable OD and minimum static bends are design assumptions. Verify the chosen cables can meet them.

The data pair arches over the Seed and ends over J34. Route D+, D− and ground only. The jacket alone leaves 2.2 mm of the original 60 mm target. Expect the terminated link to exceed that target. Verify the completed 90 Ω harness with an eye test and host enumeration in both orientations. Keep the power and CC exits distinct. The clearance check reserves local channels through the throat for these wires. Their full runs, individual solder joints, retention clips and the actual upper shell are outside this test.

## Virtual checks

- SolidCraft checked 1,797 bodies with the five external plug gauges and two power/CC wire spaces in place. No skipped pairs, budget cutoff or truncation. The 52 overlaps match the earlier categories. J32/J33 plug envelopes intersect their own carrier models 28 times. The other 24 are within the Seed (3), deck (11) and row assemblies (2 each). No new overlap involved the shell, insert, posts, plugs, jacks or cable jackets. The inspection skips pairs inside a single occurrence.
- [Movement replay](move.json) moved 49 occurrences individually by +12 mm and back. All 798 transforms returned within 0.001 mm. These are independent components. When repositioning, select the related supports and harness volumes together and regenerate wire paths.
- The [100-sensor field estimate](stray.tsv) includes the relocated inlet, carrier copper, converter and power harness endpoints. The highest combined estimate changed from 8.0487 to 8.0497 ADC counts at HE81. The model uses approximate power paths and the previous haptic assumptions. It excludes signal-wire pickup and actual speaker leakage. It cannot certify false-trigger immunity.
- Six geometry tests and the current cancellation test passed. This is a mechanical trial. Recheck the Seed and regulator heat paths, case closure, analog noise, USB signal integrity and full-load temperatures on hardware before fabrication approval. The earlier thermal model assumed specific paths to the case.

## Rebuild

From V2/segmented, follow the [original prerequisites](../solidcraft.md#rebuild-locally) with a separate absolute OUT directory and SolidCraft CLI executable C. Preserve the original export. The raw STEP precedes the insert and support operations. Use the fitted native file for inspection. The occurrence IDs in the view and motion scripts depend on the KiCad and SolidCraft import order.

```sh
set -eu
rustc --edition 2021 --test case/solidcraft.rs -o "$T/tests"
"$T/tests"
rustc --edition 2021 -O case/solidcraft.rs -o "$T/export"
"$T/export" "$SHELL_STEP" "$T" "$OUT" --recess
P="$OUT/Keyboard-Keyboard-V2"
"$C" run case/recess/fit.json --in "$P.step" --save "$P-Pocket.sc" --results --json-out "$T/built.out"
"$C" run case/recess/check-fit.json --in "$P-Pocket.sc" --results --json-out "$T/fit.out"
"$C" run case/recess/move.json --in "$P-Pocket.sc" --results --json-out "$T/move.out"
"$C" run case/recess/interior.json --in "$P-Pocket.sc" --save "$P-Interior.sc"
rustc --edition 2021 --test rear/screen.rs -o "$T/field-test"
"$T/field-test"
rustc --edition 2021 -O rear/screen.rs -o "$T/screen"
"$T/screen" --recess
```
