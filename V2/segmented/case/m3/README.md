# Model M • 143 mm carrier • M3 row mounts

![Assembly section](Row-mount.svg)

**Prototype for fit review. Hold fabrication.** Use the five M3 row boards and curved tray together. The old M2 boards and tray have a different pattern. The controller, carrier mounts, wraparound shell and front lip stay as supplied. The row boards retain their switch and ribbon connector positions. Nine mounts per strip, with 23 of 45 centers moved.

## Hardware and assembly

- 45 × [NBK SNS-M3-5-SD](https://www.nbk1560.com/en/products/specialscrew/nedzicom/lowsmallheadscrew/SNS-SD/SNS-M3-SD/?SelectedLanguage=en), M3 × 0.5, 5 mm under head, 4.5 mm head diameter, 3 mm head height, 2.5 mm hex drive. CAD uses the solid outside envelopes. A wider head or longer screw needs a new check.
- 45 × insulating rings, proposed 4.5 mm OD, 3.2 mm ID, 0.20 mm thick. Insulate the underside tracks. No countersink. The 1.00 mm board includes the 0.91 mm dielectric and both outer stacks.
- Seat each PCB on the integral 4.2 mm tray bosses. Install the screws from the PCB underside along the row normal before seating the tray in the bottom case. The heads stay away from the switch flanges. Keep ribbons clear while tightening. Nominal thread engagement is 3.8 mm.
- The assembly represents the tapped bore at its 3 mm major diameter. **Use Tray-Tap-Pilot-2.5mm.step for a tapping trial.** The [cutting tap reference](https://guhring.com/media/support/Decimal-Equivalents-drill-sizes-and-popular-tap-drill-sizes.pdf#page=1) gives a 2.5 mm pilot for M3 × 0.5. Size the pilot for the chosen material and process. The pilot must be threaded before assembly. No helical threads are modeled.

## What was checked

The STEP reopened with 1,865 closed bodies. SolidCraft screened all 45 screw envelopes and 45 insulating rings against the assembly, with 421 candidate pairs, zero skipped and zero interferences. A separate complete tray check found zero interferences across 1,574 candidate pairs with none skipped. The moved bosses were screened against the neighboring parts on the reimported mesh. The base, oscillator and USB part carried STEP tolerance warnings.

| Nominal check | Smallest result |
|---|---:|
| 3.0 mm shank in 3.2 mm nonplated hole | 0.10 mm per side |
| Head to adjacent geometry at head height | 0.90 mm at R1 H7 near FFC-2 |
| Boss to adjacent geometry | 0.35 mm at R2 H7 |
| Tip below outer tray face | 0.78 mm |

The 315 cylindrical surface checks matched within 0.001 mm. In clearances.csv, X and Y are KiCad coordinates in mm. Gaps are lateral distances within each axial slab on a 0.025 mm chord mesh, excluding the mating tray and own PCB. Values of 10 are capped search results. The faceted PCB radius column is a cross-check only. Use the nominal 3.20 mm drill.

KiCad 9 checked all five boards with saved ground fills. Zero errors, opens, copper sliver warnings or schematic mismatches. Footprint library differences remain on the SOT-23-3 and FH12 parts. Refill zones, rerun DRC and inspect the ground returns before ordering.

No hardware was physically trial-fitted. Verify screw length, driver access, washer insulation, thread strength in the 0.60 mm radial boss wall, PCB tolerances and Hall sensor response with the selected metal. Test a full row before making a set. A 0.10 mm radial allowance is tight across the long strips.

## Rebuild the variant

The main segmented sources retain the M2 baseline. The Rust tool generates separate M3 KiCad projects. Each line of [seats.txt](seats.txt) gives row, reference, old X/Y and new X/Y in KiCad mm. Placement uses the private speaker assembly with the 143 mm carrier. Keep those CAD files outside Git.

From V2/segmented, set K to KiCad 9 kicad-cli, C to solidcraft-cli, TRAY to the original Speaker/Parts/Tray.step and ORIGINAL to the wraparound Lip-143mm.step. Use absolute paths. The STEP adapter expects SolidCraft single-line entities, the original instance names and those exact transforms.

```sh
set -eu
SRC="$PWD/case/m3"
D=$(mktemp -d)
BIN="$SRC/target/release"
cargo test --locked --manifest-path "$SRC/Cargo.toml"
cargo build --release --locked --manifest-path "$SRC/Cargo.toml"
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
"$C" run op.json --in plain.step --out Tray-M3.step --quiet
"$C" run pilot.json --in plain.step --out Tray-Tap-Pilot-2.5mm.step --quiet
"$C" run bolt.json --out bolts.step --quiet
"$C" run washer.json --out washers.step --quiet
"$BIN/assemble" "$ORIGINAL"
"$C" run merged.step --out Model-M-143-M3.step --save Model-M-143-M3.sc --quiet
"$C" run "$SRC/fit.json" --in Model-M-143-M3.sc --results --json-out hardware.json --quiet
"$C" run "$SRC/traycheck.json" --in Model-M-143-M3.sc --results --json-out tray.json --quiet
"$C" run Model-M-143-M3.step --out final.obj --chord 0.025 --json-out report.json --quiet
"$BIN/verify" Model-M-143-M3.step
"$BIN/measure" final.obj > clearances.csv
```

Inspect hardware.json and tray.json for zero collisions, unchecked and skipped pairs. Check import warnings and closed bodies in the reimport report. Use a fresh output directory for each revision.
