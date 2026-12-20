# V2 · combined I/O and side-access Seed3

Open **Keyboard-Keyboard-V2-Service.sc** for the fitted assembly. **Keyboard-Keyboard-V2-Interior.sc** hides the deck, key rows, haptics and ribbons for service inspection. **Keyboard-Keyboard-V2-Test-fit.sc** adds a movable plug and wire gauge at the Seed socket. The rectangular gauge represents the space a plug needs. Facing the back, the factory recess carries **LINE IN · USB-C power + MIDI · LINE OUT**. Both DIN sockets stay above the seam at the donor positions. Plugging in powers the instrument. Preserve the [3 A source check, warning light and optional switch](../../inlet/README.md).

## Which boards to build

Use five flat rows, one controller, the [side-facing Seed3 carrier](../../sidecar/sidecar.kicad_pro), the [protected power board](../../rear/rear.kicad_pro) and **one [I/O daughterboard](../../ports/ports.kicad_pro)**. Use sidecar in place of seed and ports in place of inlet. Omit J64/J65 on the power board and leave J66/J67 unwired. Keep the controller's A1, J1 and J2 positions free of their original modules and jacks.

- [I/O PCB](../../ports/ports.kicad_pcb) · [Schematic](../../ports/ports.kicad_sch) · [Pin list](../../ports/parts.tsv). The four-layer 48.2 × 19.2 × 1.2 mm board has two stepped shoulders. Rotate 180° about Y before translating to (−107.4, 89.2168, 13.945) mm. Components face down. H70/H71 and H80/H81 use Ø2.2 mm holes. The two lower post feet have reliefs for the shell rib. Check screw heads, pin trim, strain relief and support retention on hardware.
- [Carrier PCB](../../sidecar/sidecar.kicad_pcb) · [Schematic](../../sidecar/sidecar.kicad_sch) · [Harness](../../seed/harness.tsv). Same [Mod Mmm outline](../../seed/README.md#mechanical-reference) and 1.2 mm six-layer stack. A1 pin 1 is now at (66.60, 92.40) mm, rotated 90°. J31 pin 1 moves to (79.30, 61.00) and J34 to (74.22, 72.05). Use the same pin mapping including the two omitted power pins. Remeasure the loom. H3 moves from (69.77, 71.99) to (69.10, 64.50) for routing. Its Ø4 mm hole center in shell coordinates is X −98.17, Y 68.72. H1, H2 and H4 stay in place. Discard the old carrier drilling print for this variant.

## Direct USB testing

The Seed3 socket points toward the left edge of the carrier when viewed from above with the keys towards you. Its front is 0.879 mm past the carrier edge, centered at Y 48.489, Z 12.026. Use it with the case open. There is no new service hole. Leave it empty during normal use.

For an isolated Seed test remove the rear USB cable, disconnect the J32 supply, J33, J31 and the J34 data harness before plugging into the module. Use an unconnected carrier on the bench if the wires are soldered. Never use the module jack as a second supply or to run the assembled instrument. Verify isolation and current limits on the bench. The fit simulation models a straight 32 × 12 × 7 mm overmold, 10 mm extraction travel and another 32 mm of Ø4 mm cable. Actual finger access and bend relief need checking.

## Rear wall

| Rear view | X mm | Center Z mm | Shell opening | Trial straight plug |
|---|---:|---:|---|---|
| LINE IN | −98.65 | 9.85 | Ø6.6 mm | Ø8.5 × 32 mm |
| USB-C | −117 | 11.02 | Existing slot | 12 × 7 × 28 mm |
| LINE OUT | −135.35 | 9.85 | Ø6.6 mm | Ø8.5 × 32 mm |

The optional 0.4 mm liner stays inside the existing slot. The three mouths share the original wall at Y 89.7918. [Depth check](depth.tsv) samples 1,440 points around both bores and the surrounding 1 mm lands. All intersect the unmodified shell. Adjacent plug bodies have 8.1 mm lateral clearance. Only the two round bores are new. Verify the physical donor, actual plug shoulders, roof clearance and panel tolerances before drilling. The PJ320E STEP is a body envelope with a Ø5.8 mm nose. Validate against purchased jacks.

## Harness

| Jack or pads | Destination | Jacket length | Assumed OD | Centerline bend |
|---|---|---:|---:|---:|
| J80 via J82 | Controller J1 breakout | 314.5 mm | 2.4 mm | 7 mm |
| J81 via J83 | Controller J2 breakout | 356.1 mm | 2.4 mm | 7 mm |
| J70 | Carrier J34 | 30.5 mm | 2 mm | 10.4 mm minimum sampled |

Lengths exclude solder tails and service slack. Use screened stereo leads. Pads 1, 2 and 3 connect to T, R1 and sleeve respectively. Each jack joins R2 and sleeve. IN_RET and OUT_RET stay separate from one another and USB ground on this board and return at the deck. Verify contacts with a TRS plug. The leads pass forward of the X 76.5 rib and above the speaker. Check coupling with the class-D leads, display and haptics active.

J70 to J34 carries 1 D+, 2 D− and 3 GND only. Both 0.2 mm carrier escapes are 5.11 mm long. Keep the terminated differential link within 60 mm and check the impedance, eye and enumeration with both plug orientations. Follow the [original protected power and CC wiring](../../inlet/README.md) for J72 and J74. Only their local wire exit space is modeled.

## Virtual checks

- [KiCad results](kicad.tsv) for nine projects show zero ERC or DRC errors, open connections or schematic differences on saved fills. Library differences include seven footprint warnings on ports and one on sidecar. Review overrides and refill all copper zones in KiCad before a manufacturing check.
- [Network replay](virtual.txt) verifies the exported harness, including 146 rear and inlet pins, swapped leads, individual and chord scans, pickup and control inputs. [Trace sums](traces.tsv) treat branches as series bounds. [Selected paths](routes.tsv) exclude connectors, return planes and cables. The [field screen](stray.tsv) peaks at 8.0499 combined modeled counts at HE81. It reuses the prior haptic assumptions and approximate power corridors. It excludes actual speaker leakage and signal-wire pickup.
- SolidCraft checked 1,795 bodies with five exterior plug gauges, two local wire spaces and the service sweep. No skipped pairs, budget cutoff or truncation. All 52 reported overlaps are in pre-existing categories, 28 from J32/J33 plug spaces intersecting their own models and 24 within the Seed (3), deck (11) and rows (2 each). No reported interference involves the added ports, shell, liner, supports, service plug or cables. The check excludes pairs within a single occurrence.
- [Movement replay](move.json) moved 47 occurrences by +12 mm and back individually. All 798 transforms returned within 0.001 mm. Regenerate cable paths if moving assemblies.
- The haptic-only ARM replay on the Rev4 proxy produced 613 scans, 83,271 ADC reads, 34,018 audio frames and 100 driver writes across all ten zones. Its [reference trace](../../arm.txt) matched apart from the rebuilt ELF hash. The USB-enabled firmware compiled, but its peripheral is unmapped on the proxy. All 11 separate host tests passed, including simulated enumeration and concurrent DIN, USB, AUX and 90 panel notes. The source model peaked at 1.3933 A for that workload.
- Seven geometry tests and the magnetic cancellation test passed. Upper-shell closure, solder tails, USB signal integrity, audio noise, physical access and closed-case temperatures still require validation.

## Rebuild

From V2/segmented follow the [original prerequisites](../solidcraft.md#rebuild-locally) with a separate absolute OUT directory and SolidCraft CLI executable C. Use the fitted native file for inspection. The raw STEP precedes the bore, liner and support operations. View and motion scripts depend on the KiCad and SolidCraft import order.

```sh
set -eu
rustc --edition 2021 --test case/solidcraft.rs -o "$T/tests"
"$T/tests"
rustc --edition 2021 -O case/solidcraft.rs -o "$T/export"
"$T/export" "$SHELL_STEP" "$T" "$OUT" --recess
rustc --edition 2021 case/import.rs -o "$T/import"
for part in Shell ports sidecar
do
    "$T/import" "$OUT/Parts/$part.step" "$T"
    "$KICAD_CLI" pcb export stl --force -o "$T/$part.stl" "$T/reference.kicad_pcb"
done
rustc --edition 2021 -O rear/wall.rs -o "$T/wall"
"$T/wall" "$T/Shell.stl" --flush "$T" "$OUT/Placement.tsv"
P="$OUT/Keyboard-Keyboard-V2"
"$C" run case/recess/fit.json --in "$P.step" --save "$P-Service.sc" --results --json-out "$T/built.out"
"$C" run case/recess/check-fit.json --in "$P-Service.sc" --results --json-out "$T/fit.out"
"$C" run case/recess/move.json --in "$P-Service.sc" --results --json-out "$T/move.out"
"$C" run case/recess/interior.json --in "$P-Service.sc" --save "$P-Interior.sc"
"$C" run case/recess/service.json --in "$P-Interior.sc" --save "$P-Test-fit.sc"
rustc --edition 2021 --test rear/screen.rs -o "$T/field-test"
"$T/field-test"
rustc --edition 2021 -O rear/screen.rs -o "$T/screen"
"$T/screen" --recess
```

From V2, use the [verification procedure](../../verify.md) with `"$T/export" "$T" --recess` for the combined variant. Export slots 7 and 9 now select sidecar and ports. Use a scratch working directory for replay outputs or preserve the original tables first. The network runner automatically selects J80–J83 when present. Use the haptic-only ELF for the ARM proxy and the host USB tests for USB behavior. The proxy lacks the USB peripheral.
