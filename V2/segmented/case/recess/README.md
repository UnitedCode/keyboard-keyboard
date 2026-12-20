# V2 · Seed3 with integrated rear audio and USB-C

Use **Keyboard-Keyboard-V2-Service.sc** for the assembled model, **Program.sc** for the same model with service gauges, or **Test-fit.sc** for their exposed view. The file prefix is Keyboard-Keyboard-V2. The gray blocks are clearance gauges. This is a prototype. Confirm the donor, real plug sizes and assembly tolerances before drilling.

## Eight boards

Five rigid key rows, a controller, a [six-layer Seed3 carrier](../../sidecar/sidecar.kicad_pro) and the [protected power board](../../rear/rear.kicad_pro). The carrier takes the place of the separate ports, inlet and seed projects. Their library files remain dependencies. Use the [current parts list](../../parts.tsv), [carrier schematic](../../sidecar/sidecar.kicad_sch), [PCB](../../sidecar/sidecar.kicad_pcb), [port pin map](../../sidecar/ports.tsv) and [scale check](../../sidecar/fit.svg).

- Install the Seed3 only on carrier A1, pin 1 at (66.60, 80.40) mm, 90°. The 188.60 × 54.803 × 1.2 mm board includes the stepped port area. Keep H1, H2 and H4. H70/H71 and H80/H81 support the connectors. Two Ø4.1 mm holes clear the molded guides. Check torque transfer, support retention and underside lead trim.
- J80 line in and J81 line out go directly to A1 pins 16/17 and 18/19 respectively. Tip is left, R1 right, R2 and sleeve ground. Check contacts on purchased PJ320E jacks. J60 D+ and D− go to A1 pins 37 and 36. J1/J2 on the controller, J64–67 on the rear board, J82/J83 and the J70–J34 cable are gone.
- Use [23 wires](../../sidecar/harness.tsv) from the split J31 solder pads to the empty controller A1 position. Numbering follows the Seed, with pins 1–20 left to right and 40–21 left to right below. Skip 16/17, insulate 38/39 and omit every dash in the schedule. The output pair also feeds the speaker summer at deck R9/R10. Keep the amp on the speaker end and the floating J9 pair at the factory grille. The jacks work independently of those two speaker feeds.
- Retain [power and CC wiring](../../inlet/README.md) J72 to J73 and J74 to J75. Feed the deck via J33 to J8. Keep the [3 A source check, amber warning and switch bypass](../../rear/README.md). The CAD checks landing space, not the complete hand-formed loom.

## Programmer clearance

The [Seed3 team](https://community.daisy.audio/t/seed3-is-here/9440?page=2) describes the unpopulated 2 × 7, 1.27 mm footprint. Fit a matching through-hole header, check pin 1, verify [STDC14 wiring](https://www.st.com/resource/en/user_manual/dm00813040-.pdf#page=11) and use a low-profile cable. The check uses all 14 bore centers on both faces of the vendor model. The header center is (−93.099, 60.489) mm at Z 10.346. The first layout had 9.324 mm above the module and blocked extraction by 3.69 mm. Moving A1 12 mm toward the rear gives [14.136 mm](programmer.tsv) to the sloping controller.

| Trial envelope | Seated clearance | Clearance raised 5 mm |
|---|---:|---:|
| 5 × 11 mm housing, 8 mm total mated stack above Seed | 6.122 mm | 1.122 mm |
| First 32 mm of ribbon, 8.89 × 1 mm toward +X | 7.105 mm | 2.105 mm |

With the shell open, approach from the module USB side above the header and seat vertically. The [swept gauges](check-fit.json) check an additional 49.831 mm of side access for the raised housing. Clearance assumes the header pins disengage within 5 mm. Keep the lead flat. Check finger or tool access, pin engagement, solder tails, the rest of the ribbon route and the actual connector on a dry assembly. Allow at least 1 mm above the raised plug after tolerances. Taller shrouds, adapters and top-exit cables need a new check. Preconnect before fitting the deck if needed.

## Side USB service

The module USB faces −X and projects 0.879 mm past the carrier. A straight Ø4 mm lead collided with the rib at X −147 to −149. Use a compact overmold up to 22 × 12 × 7 mm, with 10 mm of extraction travel. Guide the cable toward the keys around the rib. The [seated trial](service.json) allows 10 mm of straight cable then two opposite 35° arcs of 20 mm centerline radius. The check reserves the plug sweep and a stepped corridor for 42 mm beyond it. Confirm the actual cable can flex this way.

Both USB sockets share one data pair. **Use one host only.** For direct module tests disconnect the rear cable, isolate J32, J33 and J31 and use a bench carrier if soldered. Check for backfeed first. The fit gauges can be displayed together without implying simultaneous electrical use. No extra external port.

## Rear openings

| Facing rear | X mm | Z mm | Shell opening | Trial plug body |
|---|---:|---:|---|---|
| LINE IN | −98.65 | 8.145 | Ø6.6 mm | Ø8.5 × 32 mm |
| USB-C power and MIDI | −117 | 6.975 | Existing slot | 12 × 7 × 28 mm |
| LINE OUT | −135.35 | 8.145 | Ø6.6 mm | Ø8.5 × 32 mm |

[All three mouths](depth.tsv) are flush at Y 89.7918. Keep the DIN openings above the seam. The two round audio bores are the only new openings. Adjacent plug bodies have 8.1 mm lateral space. Discard previous jack height templates. Verify actual plug shoulders, shell wall, panel and hole fits on the donor.

## Virtual checks

- [KiCad](kicad.tsv) found no ERC/DRC errors, open connections or parity differences across eight projects on saved fills. Review the library differences, refill planes and recheck before fabrication. [Pad audit](../../pads.tsv) compared 2,262 entries across 711 footprints.
- [Network replay](virtual.txt) checked 123 power and port pins, swapped wiring, 100 Hall channels, chords, pickup and speaker behavior. The 11 USB host tests and 15 power/thermal tests passed. The [load sweep](../../rear/play.tsv) reused existing ARM timing and thermal estimates. Hot 40 °C concurrent USB/DIN/AUX passed. The 45 °C cases and selected obstructed cooling controls still fail. Validate the changed board area, thermal links and closed lid physically.
- [Trace estimates](traces.tsv) include series bounds on branches. [Selected routes](routes.tsv) exclude connectors, returns and cables. The [field screen](stray.tsv) peaks at 8.0499 combined modeled counts at HE81. It uses assumed haptic leakage and approximate power corridors. Check actual speaker pickup, USB signal integrity, channel isolation, transient noise and Hall response on hardware.
- SolidCraft checked 1,832 bodies with no skipped pairs or truncation. None of the 52 reported overlaps involves the service gauges or external test plugs. There are 28 J32/J33 plug-space overlaps with their own connectors, three internal to the carrier models, eleven within the controller and two per row. Review before manufacturing. [Movement replay](move.json) moved 41 occurrences individually 12 mm and back. All 791 transforms returned within 0.001 mm.

## Rebuild

From V2/segmented follow the [original prerequisites](../solidcraft.md#rebuild-locally) with a separate absolute OUT directory and SolidCraft CLI executable C. Use the fitted native file for inspection. The raw STEP precedes the bore, liner and support operations. View and motion scripts depend on the KiCad and SolidCraft import order.

```sh
set -eu
rustc --edition 2021 --test case/solidcraft.rs -o "$T/tests"
"$T/tests"
rustc --edition 2021 -O case/solidcraft.rs -o "$T/export"
"$T/export" "$SHELL_STEP" "$T" "$OUT" --recess
rustc --edition 2021 case/import.rs -o "$T/import"
for part in Shell controller sidecar
do
    "$T/import" "$OUT/Parts/$part.step" "$T"
    "$KICAD_CLI" pcb export stl --force -o "$T/$part.stl" "$T/reference.kicad_pcb"
done
rustc --edition 2021 -O case/programmer.rs -o "$T/programmer"
"$T/programmer" "$T"
rustc --edition 2021 -O rear/wall.rs -o "$T/wall"
"$T/wall" "$T/Shell.stl" --flush "$T" "$OUT/Placement.tsv"
P="$OUT/Keyboard-Keyboard-V2"
"$C" run case/recess/fit.json --in "$P.step" --save "$P-Service.sc" --results --json-out "$T/built.out"
"$C" run case/recess/check-fit.json --in "$P-Service.sc" --results --json-out "$T/fit.out"
"$C" run case/recess/move.json --in "$P-Service.sc" --results --json-out "$T/move.out"
"$C" run case/recess/interior.json --in "$P-Service.sc" --save "$P-Interior.sc"
"$C" run case/recess/service.json --in "$P-Interior.sc" --save "$P-Test-fit.sc"
"$C" run case/recess/service.json --in "$P-Service.sc" --save "$P-Program.sc"
rustc --edition 2021 --test rear/screen.rs -o "$T/field-test"
"$T/field-test"
rustc --edition 2021 -O rear/screen.rs -o "$T/screen"
"$T/screen" --recess
```

Run the [electrical verification](../../verify.md) from V2. Slots 7 and 8 select sidecar and rear. The ARM proxy uses the haptic-only ELF. Use the host tests for USB behavior.
