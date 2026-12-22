# V2 · SolidCraft assembly

[Switch-side brass row screws and underside M2 and M3 comparisons for the 143 mm carrier assembly](m3/README.md) include matched KiCad and tray generators and hardware checks.

Open **Speaker/Keyboard-Keyboard-V2.sc** or **Fan/Keyboard-Keyboard-V2.sc**. Use **Deck.sc** to see the boards beneath the two upper parts or **Interior.sc** to reach the carrier and grille. Each variant includes the same frame and tray in all three views. Toggle them independently in the assembly browser. The seven custom PCBs are five row boards, one control deck and one rear carrier. The purchased Seed3 and Pololu module are additional parts. Both builds use the same two-layer boards from [the thermal pass](../review/thermal.md).

Expand the imported assembly in SolidCraft and select an occurrence. Use Move and then Revert for trial placements. Moving a board carries its mounted parts. The flex cables, grille devices, DIN sockets, thermal pad and haptic envelopes are independent. They will not automatically follow the boards. The native files include the rear fit features. The portable STEP tree and Parts directory contain the input geometry before the native panel cuts and supports.

## Fitted cover

Use the two final solids in **K2-V2-Keyboard-Assembly.sc**. The earlier standalone exports predate the switch flange adjustment and regulator and header clearances. [Export just those two bodies](cover-export.json) at the assembly origin. The original frame has the two DIN openings. The rear reference wall was removed. All seven boards, the 143 mm carrier supports and the USB recess keep their placements.

The revised case uses two independent occurrences, **Upper frame** and **Curved tray**. Their fitted STEP files are in Parts. Keep the original feature-based source for changing cutout dimensions. The new assembly carries the finished solids. No part of the older 176 mm carrier is used.

The fitted tray intersected D1–D3 by about 2.51 mm³ per LED. The V2 copy has [three 3.8 mm through openings](tray-leds.json) normal to the control PCB. Each is centered 1.27 mm along local X from the first pad of its 3 mm LED. The nominal radial allowance is 0.4 mm. **Cover/Upper-frame.sc** holds the fitted frame. **Cover/Tray.sc** retains the three cuts for adjustment. The cover project source stays unchanged.

The [opening check](tray-fit.rs) projects the actual STEP corners and bore axes into the six PCB planes. It compares 100 switch centers to channels.tsv, 62 mounting holes to seats.tsv and 13 shafts and three LED windows to the controller footprints. The worst offsets are 0.0173 mm for keys and 0.0261 mm for mounts and controls, rounded up. **Tray-fit.tsv** lists every position. The 0.05 mm regression limit checks registration in CAD. It does not account for drill tolerance, printed shrinkage or key travel.

## Model sources

Keep the shell and downloaded CAD outside Git. Place the following six files together in SEED3_MODELS. Verify the [hashes](models.sha256) before using this exporter's transforms.

| Reference | File and source | Treatment |
|---|---|---|
| Carrier A1 | [Daisy Seed3 Rev 5](https://daisy.nyc3.cdn.digitaloceanspaces.com/products/seed3/Seed3-models.zip) · ES_Daisy_Seed3_Rev5.step | Original module and two stock headers. The ten SWD posts and insulator come from [the service dimensions](recess/README.md). |
| Haptic rail | [Pololu #4085](https://www.pololu.com/product/4085/resources) · [S13V20F5 STEP in the S13VxF5 archive](https://www.pololu.com/file/0J1857/5v-step-up-step-down-regulator-s13vxf5.zip) | Supplier B-rep rotated 90° about Z. The body name in the file is reg26c. |
| Deck SW1 | [Alps Alpine EC11E18244AU](https://tech.alpsalpine.com/e/products/detail/EC11E18244AU/) · [EC11E-05SW.STEP](https://tech.alpsalpine.com/cms.media/product_3dcad_ec11e18244au_en_70ec8df306.zip) | Supplier part, oriented for the KiCad 9 STEP importer. Check shaft center at (−20.738, 182.481) mm before deck tilt. |
| Deck U40–49 | [EasyEDA C527464](https://modules.easyeda.com/qAxj6KHrDKw4blvCG8QJPs7Y/854098f5cce54b6caab82164a7d3deef) · C527464.stp | DRV2605LDGSR. Part library model replaces a generic MSOP. |
| Carrier U60 | [EasyEDA C3662793](https://modules.easyeda.com/qAxj6KHrDKw4blvCG8QJPs7Y/262834a5342148ebb2da8f3848ec58ce) · C3662793.stp | TPS259470LRPWR. Part library model replaces the generic RUN body. |
| Carrier J33 | [EasyEDA C160352](https://modules.easyeda.com/qAxj6KHrDKw4blvCG8QJPs7Y/da579f7d56c247789310da6faac6a909) · C160352.stp | B2B-PH-SM4-TB body. Simplified terminals. No mating plug or wires. |

The installed KiCad library supplies package models including Hall sensors, ribbon connectors, passives and the rear USB-C. The audio jacks use the existing PJ320E STEP. **Components.tsv** records each reference, population and model class. A1 has two model records including the SWD header. No model is counted for bare terminations or holes. J8 is populated as a wire connection. J9 and J90 are mutually exclusive. The fan option populates all nine fan circuit parts and includes the [printed ring](fan-ring.rs).

## Scope of the fit check

- The 100 magnetic switch assemblies and 12 controls still need final switch and shaft selections. Their fit envelopes and the U32 package outline are provisional. The [shield dimensions](../shield/README.md) set the ten round haptic volumes. The COM-09151 basket, 25 mm fan, DIN bodies, thermal pad and cable paths are mechanical approximations.
- The model uses stock Seed header lengths. See [tail trimming and cable service](recess/README.md) before assembly. Carrier Z is registered to the Seed seating plane. The mechanical KiCad export cuts through vias but omits the thin copper, mask, paste and solder layers. Inspect the [PCB gallery](../review/views/index.html) for artwork.
- The upper frame and curved tray are the reconstructed V2 parts. The display cutout still needs its final position. Keycaps, a separate black backplate, seam strip, fasteners, display, shunts, remote lamp, thermal switch, harnesses, solder fillets and mating plugs are outside this model. The carrier pad is the nominal compressed footprint. Its contact pressure and the fastener stack require physical verification.
- CAD checks alone do not validate airflow, magnetic performance or temperature. Keep the [45 °C qualification limits](../review/thermal.md) in force.

## Verification · PCB revision 6f5ed0b

| SolidCraft 0.68.0 and KiCad 9.0.8 | Speaker | Fan |
|---|---:|---:|
| Board references with a model | 609 | 617 |
| KiCad library placements | 480 | 488 |
| Bodies including frame and tray | 1,996 | 2,005 |
| Occurrences checked after move and return | 781 | 790 |
| Independent 12 mm drag trials | 31 | 32 |
| Frame and tray pairs screened on meshes | 3,989 | 4,007 |
| Cover pairs selected for SolidCraft | 212 | 212 |
| Unfinished in that selection | 191 | 191 |
| Still unresolved in native CAD after separate LED checks | 188 | 188 |
| Overlaps within non-cover assemblies | 426 | 425 |
| Overlaps crossing top-level assembly boundaries | 0 | 0 |
| Unresolved pairs inside Seed Y2 | 4 | 4 |

All seven custom PCBs moved individually. Reversing each move restored every transform to within 0.001 mm with no pending move. These were free drag tests, so they do not demonstrate physical withdrawal. The twelve new 0.30 mm thermal drill cylinders match the KiCad coordinates in both carrier STEP files. The service USB projects 0.999 mm past the PCB. H4 and its support share X −1.30 and Y 52.63 mm.

The original all-pairs scan timed out before it reached the LEDs. The mesh screen and focused CAD check caught those intersections. The final checks split the assembly into the non-cover bodies and the two new parts. [The mesh check](cover-mesh.rs) reads the full SolidCraft OBJ at a requested chord error of 0.015 mm. It tests triangle separation and samples containment for every pair involving the frame or tray. **Cover-mesh.tsv** gives lower bounds for the triangulated surfaces capped at 0.2 mm. Some shared edges reached 0.01784 mm deviation. Mesh bounds are approximate for curved CAD surfaces. The selection for native checks includes all pairs below that cap, containment flags and the base and LEDs against the upper parts. All seven frame checks finished. The tray scan timed out after 14 of 205 pairs in each build. Separate native checks cleared D1–D3, leaving 186 switch solids, the base and one controller solid with mesh evidence only. The smallest tray mesh bound was 0.08278 mm at a switch. Check switch fit before printing the whole tray. The two DIN flanges touch the frame in the mesh. SolidCraft reported no overlap volume at those interfaces. Verify flange seating on the actual housing.

**Checks.txt** summarizes the movement trials and the split checks. **internal-results-contacts.tsv** includes the four unresolved Seed3 Y2 pairs. **close-results-contacts.tsv** lists all 191 timeouts in the tray scan, including the three LEDs subsequently checked separately. The original internal contact pairs are unchanged. Do not interpret a clean cover check as production clearance.

Most overlaps are inside library models, including switch envelopes, FFC locks and pins, and the Seed headers. Inspect the small intersections between SW1 and the deck (0.000081 mm³) and between J9 and the speaker deck (0.000009 mm³) on a sample before releasing the footprints. STEP import also reports surface tolerances and seam repairs. SolidCraft flags five imported solids for direct-edit repair in each version, four Y2 details and the USB4110 body on the module. A 0.005 mm sewing trial on a copy of the USB body failed kernel validation. These solids are retained as supplied for placement. Manufacturing clearance remains open.

## Rebuild

Use KiCad 9 with its STEP libraries, SolidCraft CLI 0.68, jq, Rust and the original Part Studio 1.step. From V2/segmented set KICAD_CLI, SC, SHELL_STEP, SEED3_MODELS, T (empty absolute scratch directory) and D (new absolute local delivery directory). Export KICAD_CLI and SEED3_MODELS. Set COVER_SOURCE to the absolute path of the fitted assembly saved in the cover project. Alternatively point COVER_MODELS directly to a previous delivery's Parts folder containing the two exported solids and skip the export below.

```sh
hashes="$PWD/case/models.sha256"
(cd "$SEED3_MODELS" && shasum -a 256 -c "$hashes") || exit 1
mkdir -p "$T/source"
(cd "$T" && "$SC" run - --in "$COVER_SOURCE") < case/cover-export.json || exit 1
mv "$T/Tray.step" "$T/source/Tray.step"
"$SC" run case/tray-leds.json --in "$T/source/Tray.step" --save "$T/Tray.sc" || exit 1
jq '{commands:[.commands[1]]}' case/cover-export.json > "$T/tray-only.json"
(cd "$T" && "$SC" run tray-only.json --in Tray.sc) || exit 1
export COVER_MODELS="$T"
mkdir -p "$D/Cover"
cp "$T/Tray.sc" "$D/Cover/"
"$SC" run --in "$T/Cover.step" --save "$D/Cover/Upper-frame.sc" || exit 1

for src in solidcraft inventory scene check-scene tray-fit cover-mesh; do
  rustc --edition 2024 -O "case/$src.rs" -o "$T/$src" || exit 1
done
incomplete=0
for f in Speaker Fan; do
  set --
  if [ "$f" = Fan ]; then set -- --fan; fi
  tmp="$T/$f"
  dest="$D/$f"
  sc="$dest/Keyboard-Keyboard-V2.sc"
  mkdir -p "$tmp" "$dest"
  "$T/solidcraft" "$SHELL_STEP" "$tmp" "$dest" "$@" || exit 1
  "$T/inventory" "$tmp" "$dest" || exit 1
  "$SC" run case/recess/fit.json --in "$dest/Keyboard-Keyboard-V2.step" --save "$sc" --results --json-out "$tmp/index.json" || exit 1
  "$T/scene" "$tmp" "$dest" || exit 1
  "$T/tray-fit" "$dest" || exit 1
  "$SC" run --in "$sc" --out "$tmp/covered.obj" --chord 0.015 --flat-faces compact --curved-faces chord || exit 1
  "$T/cover-mesh" "$tmp" "$dest" || exit 1
  "$SC" run "$tmp/internals.json" --in "$sc" --results --json-out "$tmp/internal-results.json" || exit 1
  "$SC" run "$tmp/close.json" --in "$sc" --results --json-out "$tmp/close-results.json" || exit 1
  "$SC" run case/cover-near.json --in "$sc" --results --json-out "$tmp/near.json" || exit 1
  "$SC" run "$tmp/motion.json" --in "$sc" --results --json-out "$tmp/motion-results.json" || exit 1
  "$SC" run "$tmp/deck.json" --in "$sc" --save "$dest/Deck.sc" --results --json-out "$tmp/Deck-results.json" || exit 1
  "$SC" run "$tmp/interior.json" --in "$sc" --save "$dest/Interior.sc" --results --json-out "$tmp/Interior-results.json" || exit 1
  "$T/check-scene" "$tmp" "$dest" || {
    [ "$?" -eq 2 ] || exit 1
    incomplete=2
  }
done
exit "$incomplete"
```

Exit 2 means the native cover checks are incomplete. Both variants still get reports. Review all intersections and motion results before using the files. The historic motion and visibility files in recess use different occurrence numbers. Regenerate them in scratch for every import. [The focused LED and DIN check](cover-near.json) reproduces the original failure on the unmodified tray. [The exhaustive cover scan](cover-check.json) can be run separately with a longer time budget. Treat any unchecked pair as unresolved.
