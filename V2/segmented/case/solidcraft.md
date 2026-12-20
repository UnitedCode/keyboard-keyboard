# Keyboard Keyboard V2 in SolidCraft

Use **Keyboard-Keyboard-V2-Fitted.sc** for the eight-board revision. **Keyboard-Keyboard-V2-Interior.sc** hides the key rows, deck and flex cables to expose the power components. The STEP below is the starting geometry before the two panels, five rear supports and cuts. The user's original shell export remains intact.

Open **Keyboard-Keyboard-V2.step** as one assembly. The STEP file embeds all its components. Save a working copy as a SolidCraft design. Select an occurrence in the browser, use **Move**, then **Capture Position** to keep the change. Use **Revert** to undo a trial placement. Keep the base fixed. If a part is grounded, use **Placement → Unground** on that occurrence first.

[SolidCraft assembly controls](https://github.com/tangency-labs/solidcraft/blob/main/docs/book/src/guide/assemblies.md) · [STEP import](https://github.com/tangency-labs/solidcraft/blob/main/docs/book/src/guide/files.md)

## Placement

The 33 top-level STEP occurrences comprise the base and two legs, eight board assemblies, two DIN sockets, five ribbons, ten haptic envelopes, the speaker and four power, connector or harness volumes. Switches and sensors are children of their respective boards. The three shell solids share one source file. The ten actuator occurrences share a part definition.

- **Parts/** contains individual STEP files for imports and replacements. The main assembly already contains these parts. The six standalone control, switch and package models are also embedded within the boards.
- **Placement.tsv** lists case coordinates in mm. For an independent import, rotate about the source X axis through the file origin, then translate in world coordinates. PCB files retain their KiCad origins. Positive Y points to the rear. Import Shell.step once for all three shell parts.
- **Seat-reference.step** is an optional overlay for designing the printed support. Insert at the assembly origin. It contains 62 cylindrical clearance envelopes, each 4 mm deep. Seat-centers.tsv gives the centers of their upper faces and the board angles. A finished printable backplate still needs to be designed.
- **KiCad** views show the STEP reimport (Import), the upper stack lifted 180 mm relative to the lower shell (Separated), the lower housing (Lower), and the underside with all five cables (Deck). The original board views show the KiCad projects individually. The cable volumes are rigid. Moving a board will require updating the route.

## What the geometry establishes

The lower housing and legs come from the supplied Part Studio 1 export. KiCad exports all eight PCB assemblies, including the vendor Rev5 Seed3 with original pin tails. The controller A1 position is empty for the harness. The installed KiCad 9 library lacks the VSSOP-10 model, so the assembly uses a 3 × 3 mm, 0.5 mm pitch MSOP-10 as a placement proxy for U40–U49. U60 uses the RUN body as a volume proxy for RPW. Those ten packages can be absent in the original board renders.

The switch, pot, encoder, jack, PH2 and SIU bodies are converted from project clearance models. The S13V20F5 buck-boost and harness volumes, COM-09151 basket, haptics and 0.30 mm ribbon paths are fit envelopes. The assembly omits the lid, keycaps, display, finished support, fasteners and individual harness wires. Check Seed3 tail trimming and clearances against the physical case before fabrication. A successful geometry transfer does not verify fit or thermal performance.

## Rebuild locally

Run from V2/segmented using KiCad 9.0.8 with its 3D libraries, Rust, the exact shell export identified in case/README.md and the Seed3 STEP described in seed/README.md. Set KICAD_CLI to the executable, SEED3_MODELS to the directory containing ES_Daisy_Seed3_Rev5.step and SHELL_STEP to the Onshape file. Use a fresh absolute OUT directory outside the repository. Keep the private CAD and derived exports local.

```sh
set -eu
export KICAD_CLI SEED3_MODELS
T=$(mktemp -d)
rustc --edition 2021 --test case/solidcraft.rs -o "$T/tests"
"$T/tests"
rustc --edition 2021 -O case/solidcraft.rs -o "$T/export"
"$T/export" "$SHELL_STEP" "$T" "$OUT"
for view in Import Assembled
do
  "$KICAD_CLI" pcb export stl -f -o "$T/$view.stl" "$T/$view.kicad_pcb"
done
rustc --edition 2021 -O case/step_check.rs -o "$T/replay"
"$T/replay" "$T"
"$KICAD_CLI" pcb render -w 3200 -h 2030 --zoom 1.34 --rotate '-54,0,6' --quality high --background opaque -o "$OUT/Separated.png" "$T/Separated.kicad_pcb"
```

The scripts use the product identifiers of these exact exports. The temporary render fixtures contain two small registration squares for camera framing. Neither is in the STEP assembly. The replay compares vertices of two separate OpenCascade tessellations in both directions, with a 1 µm grid. It requires over 99.9% of vertices to have a counterpart within 5 µm and the worst nearest sample to be within 0.2 mm. These are transfer checks, not manufacturing tolerances. Delete the temporary build directory after inspecting the results.

## Add the rear panel and test the assembly

Use the SolidCraft CLI with this export in a scratch directory. Component IDs and paths depend on the import order. Recheck those IDs after any geometry change. The optional `--reuse-seed` export argument reuses an existing identical Parts/seed.step when the vendor module is already installed in that export.

```sh
C=/Applications/SolidCraft.app/Contents/MacOS/solidcraft-cli
P="$OUT/Keyboard-Keyboard-V2"
"$C" run rear/panels.json --in "$P.step" --save "$P-Rear.sc"
"$C" run rear/donor.json --in "$P-Rear.sc" --save "$T/donor.sc"
"$C" run rear/openings.json --in "$T/donor.sc" --save "$P-Fitted.sc"
"$C" run rear/interior.json --in "$P-Fitted.sc" --save "$P-Interior.sc"
"$C" run rear/check-fit.json --in "$P-Fitted.sc" --results --json-out "$T/fit.json"
"$C" run rear/check-move.json --in "$P-Fitted.sc" --results --json-out "$T/move.json"
```

The [brackets, posts and rear thermal link](../rear/panels.json) mount inside the case. The [donor approximation](../rear/donor.json) represents the installed DIN holes and a local internal lip relief at the carrier. Check clip retention. The [three new holes](../rear/openings.json) are round. The Seed USB uses the existing recess. DIN envelopes assume Ø18 × 22 mm barrels, 32 × 20 mm flanges and 25 mm screw pitch. Use the actual sockets to locate the bracket. [Plug limits and rear coordinates](../rear/README.md).

A reopened fitted copy accepted 31 individual 12 mm moves and returns. The 783 occurrence transforms compared equal to 1 µm after reversal. The interference scan with six temporary access gauges checked 1,755 bodies with no time limit hit or unchecked candidates. There were 52 reported intersections. The J32/J33 plug reservation volumes accounted for 28, board models accounted for 21 and internal Seed models for three. None involved the base, rear PCB, panel hardware or gauges. This is a static interference check with proxy bodies and same-occurrence pairs excluded. Verify real connector insertion depth, retention, wires, lid and supports on a physical mock-up.
