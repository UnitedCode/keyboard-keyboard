# Model M · 143 mm carrier · switch-side row screws

**Fit prototype.** Open Model-M-Brass.step for the full keyboard or M1.6-Switch-side.step for just the tray, five boards, 45 screws and 45 captive sleeves. Installed.png shows the access path between switches. The amber heads identify the new fasteners. Use the matching tray and Row-PCBs together. The shell, carrier and its mounts are unchanged.

[Section drawing](Switch-side.svg)

## Hardware and service

- 45 × [Aspen ME134-016035X8](https://www.aspenfasteners.com/m1-6-0-35-x-8mm-din-84-iso-1207-metric-machine-screws-cheese-head-slot-drive-full-thread-brass/), solid brass M1.6 × 0.35, 8 mm under the head. The slotted head envelope is Ø3 × 1 mm. A Ø4 wafer head caught switch flanges on extraction. Avoid iron, steel cores and brass-plated steel near the Hall sensors.
- 45 × custom insulating polymer sleeves, Ø4 × 4 mm, through tapped M1.6 × 0.35. Bond to the underside of the respective row board in an alignment jig. Center the sleeve thread on its unplated hole. Keep adhesive out of the bore and off components. Check that the bond resists unscrewing before installing the board. The model assumes a flush bond, 3.655 mm nominal engagement and 0.345 mm tip setback. Allow for the bond line, actual screw length, lead threads and laminate thickness on a sample. Thread surfaces show major diameters only. **Use pre-threaded sleeves or size the pilot for tapping.** The CAD bore is a fit envelope.
- Fit the PCB against the tray bosses. Start all nine screws per row loosely before tightening. Support the board when removing the last screws. The service check assumes the upper frame and keycaps are off, switches installed. Use a narrow slotted driver along the local row normal. Try a 0.4 × 2.5 mm blade with a shaft no wider than 2.5 mm. Lift the screw straight out without tipping it.

## Clearance and limits

- The Ø2.0 mm through holes in the tray and PCB and Ø3.4 mm head pockets give 0.20 mm nominal radial clearance. With 0.05 mm diametral undersize and **0.15 mm total** relative axis error, only 0.025 mm remains. Measure the printed pockets and through holes. Independent 0.15 mm errors on each part could bind.
- Heads are at least 0.235 mm below the modeled tray face. The installed mesh check expands the head, sleeve and boss radii by 0.20 mm with 0.10 mm extra projection. The access check sweeps a Ø3 mm head from the seat to 32 mm in row coordinates, with a second check at Ø3.4 mm. Gaps to neighboring parts exclude the mating tray and board. The pocket clearance is separate. Mesh chord setting is 0.025 mm.
- Test the tightest location on a printed strip before committing to all five boards. Check driver access, sleeve adhesion, torque, repeated removal and whether the actual keycap skirts clear at full travel. Compare raw Hall readings at rest, through travel and at bottom-out with hardware absent and installed, using a nonmagnetic fixture to maintain the same PCB spacing. Repeat with adjacent keys depressed. Check return, monotonicity, triggering and release before calibration. Neither physical retention nor magnetic response nor full keycap travel was verified in CAD.
- Check the saved copper pours again after refilling in KiCad. The existing FH12 and SOT-23-3 footprint library differences still produce warnings. STEP reimport reports tolerance warnings on the base and USB component.

## How to read the fit checks

- **36 of 45 locations changed** from the original row-board layout. Nine screws per board, 27.445–67.415 mm center spacing along X. Each PCB and its tray bosses use the same coordinates. Use the new pattern for these five boards. The separate base project's seats.tsv still describes the original hole locations.
- **Removal** uses the switch envelopes in the supplied model. The limiting position is R2 H2. The Ø2.5 driver clears by 0.512 mm, the Ø3 head by 0.262 mm, leaving 0.062 mm to the nearest switch after the 0.20 mm radial allowance. The holes are close to the PCB edges to increase sensor spacing. The long flat flange edges still limit the head width. Keep the driver straight. Check this spot in plastic before committing to a full run.
- **Hall spacing** is measured perpendicular to the screw axis at each sensor footprint center. The minimum is 11.979 mm at R5 H8 near key 99. This ranks physical test locations. It gives no limit for field error. If using iron hardware, check the dimensions against the head and shank envelopes above and test those exact screws. Start with key 99 at the same board spacing with and without the fastener. Compare against solid brass.
- **Keycaps** are omitted. With 0.10 mm added head height, the head stays at least 0.135 mm below the nominal local tray skin. A skirt staying at or above that surface throughout travel clears the head. This condition needs verification with the actual cap, switch and seating depth.

## Cost for one prototype

US listings checked for this revision, before tax, shipping and minimum cart charges. The comparison covers 45 row screws only. The original purchase price is unknown.

| Screw | Order | Cost of 45 at pack rate |
|---|---:|---:|
| [M2 × 8 wafer reference](https://techsparewarehouse.com/pages/screw-sizes/m2x8mm) | $7.99 / 100 | $3.60 |
| [M1.6 × 8 brass, DIN 84A, SBK551-580](https://www.fastenermart.com/din-84a-slotted-cheese-head-machine-screws.html?CatListingOffset=50&Offset=50&Per_Page=25&Sort_By=disp_order) | $76.44 / 70 | $49.14 |
| [M1.6 × 8 stainless, G9980196](https://www.zoro.com/zoro-select-m16-035-x-8-mm-slotted-cheese-machine-screw-plain-18-8-stainless-steel-25-pk-m511200160008/i/G9980196/) | $4.78 / 50 (2 packs) | $4.30 |

**Budget trial** — test the stainless part first. Its Ø3 × 1.1 mm maximum head fits the expanded check, leaving at least 0.135 mm recess at nominal seat depth. CAD shows the brass 1.0 mm head. Verify the slot and driver on a sample. [Cold working can make stainless fasteners magnetic](https://www.portlandbolt.com/technical/faqs/are-stainless-steel-fasteners-magnetic/). Test the actual lot before buying in bulk. Retain solid brass as the control. The M2 wafer price is for comparison only. It needs different holes and the tested Ø4 head would catch during removal.

The 45 custom captive sleeves, adhesive and installation labor are unpriced. Prototype one row using the intended polymer, test repeated screw removal and compare the loaded board spacing before paying for a batch. The brass part used to size the CAD is a dimensional reference. Confirm the actual supplier's maximum dimensions before substitution.

## Earlier underside comparisons

Open the **Underside** model to see all 45 amber screws. It isolates the five PCBs, insulating rings and tray. Orient the STEP viewer to Bottom. Open **Assembly** to check the housing, carrier, switches and ribbons with the same mounts installed. The amber finish is a visual aid. Keep each variant's boards, hardware and tray together.

**Underside only — M2 × 5.** Both variants use the same centers, including a 0.042 mm shift at R2 H4 to clear a ground trace. The M2 version leaves more material around the threads of a printed 4.2 mm boss. The original 2.2 mm row boards use a different pattern. Controller and carrier mounts are unchanged.

| Feature in mm | M2 | M3 |
|---|---:|---:|
| Screw | [BN 610, 1420569](https://www.tme.com/Document/c36f63ccac08ce4f4c52e7f668e93d09/BN_610.pdf#page=1) | [NBK SNS-M3-5-SD](https://www.nbk1560.com/en/products/specialscrew/nedzicom/lowsmallheadscrew/SNS-SD/SNS-M3-SD/?SelectedLanguage=en) |
| Thread, length under head | M2 × 0.4, 5 | M3 × 0.5, 5 |
| Head diameter × height | 3.8 × 2 | 4.5 × 3 |
| Hex drive | 1.5 | 2.5 |
| Proposed insulating ring, OD × ID × thickness | 4 × 2.2 × 0.2 | 4.5 × 3.2 × 0.2 |
| PCB unplated drill | 2.4 | 3.4 |
| Radial wall at thread major diameter | 1.10 | 0.60 |
| Pilot before cutting threads | [1.6](https://guhring.com/ProductsServices/SizeDetails?EDP=9039210020000) | [2.5](https://guhring.com/media/support/Decimal-Equivalents-drill-sizes-and-popular-tap-drill-sizes.pdf#page=1) |

[Mod MMM](https://github.com/dcpedit/mod-mmm#parts-list) uses M2.5 × 3 wafer screws with 4 mm hex standoffs between the steel backplate and PCB. Here the row boards attach to integral tray bosses. With the 1 mm PCB and 0.2 mm insulating ring, the 5 mm screws engage 3.8 mm and end at least 0.78 mm below the top of the tray. The 3 mm reference screw would engage 1.8 mm.

### Assembly and tolerances

- Use the **Tap-Pilot** tray for a material trial. Size the pilot for the printing process, drill as needed and cut the threads. The assembly shows the thread major diameter and simplified hex recesses. It omits the helix, point and fillets.
- Center the insulating rings on the screws. Install from underneath along the row normals before fitting the lower case. Start all nine screws loosely, align the board and tighten gradually. Do not countersink the laminate.
- The PCB holes leave **0.20 mm per side** at nominal dimensions. A 0.05 mm undersize drill and 0.15 mm total axis mismatch leave **0.025 mm** on the tight side with a nominal shank. This is a design allowance. It does not cover an additional 0.15 mm shift independently on both parts.
- The expanded mesh check adds 0.20 mm radially to the combined head and ring envelope and to the boss. It allows 0.15 mm lateral shift for the shaft and an additional 0.10 mm axial projection. See clearances.csv for each location. The worst residual boss clearance is about 0.14 mm at R2 H4. Gaps are lateral within the indicated axial region, capped at 10 mm, excluding the mating board and tray. The faceted PCB radius is a mesh check only.
- KiCad checks cover the saved filled copper. Remaining warnings concern SOT-23-3 and FH12 library differences. Refill zones, rerun DRC and review ground returns before ordering boards. STEP reimport reported tolerance warnings on the lower case, oscillator and USB part.
- **Fit prototype only.** Test a complete printed strip for material shrinkage, tapping, pullout, driver access, insulation and Hall sensor response. No physical hardware test or full-stroke keycap sweep has been done. The current assembly uses static switch geometry.

[M2 section](Row-mount-M2.svg) · [M3 section](Row-mount.svg)

## Reproduce the row mounts

The baseline PCB files stay untouched. [top-seats.txt](top-seats.txt) stores the switch-side pattern and [seats.txt](seats.txt) the underside pattern. Each file records row, reference, old X/Y and new X/Y in KiCad mm. The STEP adapter targets SolidCraft single-line entities, the private Lip-143mm assembly and its recorded board transforms. Keep private source models and derived exports outside Git.

Run in V2/segmented with absolute paths in K (KiCad 9 CLI), C (SolidCraft CLI), TRAY (original Speaker/Parts/Tray.step) and ORIGINAL (Lip-143mm.step). Select switch-side for brass or m2 for the earlier underside M2 model. For M3 use the default build with an empty feature list. Use a fresh directory for each output.

```sh
set -eu
SIZE=M1.6
VIEW=Underside
TRAYNAME=Tray-$SIZE
ASM=$SIZE-Assembly
case "$SIZE" in
  M1.6) FEATURE=switch-side; TRAYNAME=Tray-Top; VIEW=Switch-side; ASM=Model-M-Brass ;;
  M2) FEATURE=m2; PILOT=1.6 ;;
  M3) FEATURE=""; PILOT=2.5 ;;
  *) exit 1 ;;
esac
SRC="$PWD/case/m3"
D=$(mktemp -d)
BIN="${CARGO_TARGET_DIR:-$SRC/target}/release"
cargo test --locked --features "$FEATURE" --manifest-path "$SRC/Cargo.toml"
cargo build --release --locked --features "$FEATURE" --manifest-path "$SRC/Cargo.toml"
"$BIN/boards" "$D/PCB"
cd "$D"
"$BIN/cad"
for i in 1 2 3 4 5
do
  board="PCB/row-$i/row-$i.kicad_pcb"
  "$K" pcb drc --schematic-parity --all-track-errors --severity-error --exit-code-violations -o "row-$i.rpt" "$board"
  "$K" pcb export step --board-only -o "raw$i.step" "$board"
  "$C" run "raw$i.step" --out "pcb$i.step" --quiet
done
"$C" run heal.json --in "$TRAY" --out plain.step --quiet
"$C" run op.json --in plain.step --out "$TRAYNAME.step" --quiet
if [ "$SIZE" != M1.6 ]; then
"$C" run pilot.json --in plain.step --out "Tray-Tap-Pilot-${PILOT}mm.step" --quiet
fi
"$C" run bolt.json --out bolts.step --quiet
"$C" run washer.json --out washers.step --quiet
"$BIN/assemble" "$ORIGINAL"
"$C" run colors.json --in merged.step --out "$ASM.step" --save "$ASM.sc" --quiet
"$C" run inspect.json --in "$ASM.sc" --save "$SIZE-$VIEW.sc" --quiet
"$C" run hardware-check.json --in "$ASM.sc" --results --json-out Hardware.json --quiet
"$C" run "$SRC/traycheck.json" --in "$ASM.sc" --results --json-out Tray.json --quiet
"$C" run "$ASM.step" --out final.obj --chord 0.025 --flat-faces compact --curved-faces chord --json-out report.json --quiet
"$BIN/verify" "$ASM.step"
"$BIN/measure" final.obj > clearances.csv
```

Inspect Hardware.json and Tray.json for zero collisions, unchecked and skipped pairs. Check import warnings and closed bodies in the reimport report.
