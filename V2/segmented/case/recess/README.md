# V2 · ST-Link access and rear openings

[Carrier project](../../sidecar/sidecar.kicad_pro) · [Measured motion envelopes](programmer.tsv) · [Assembly checks](../../review/README.md) · [Thermal kit](../../rear/qualification.md)

![Removal with the control deck left in place](service.svg)

## Build and service

1. Fixture the Seed3 with **3.10 mm between PCB faces**, down 0.40 mm. Use the straight soldered mounting pins and trim each tail to at most 0.75 mm below the carrier including solder. Ensure the body is parallel to the carrier. Check both end heights, floor insulation and soldering clearance. The [Rev 5 model](https://daisy.nyc3.cdn.digitaloceanspaces.com/products/seed3/Seed3-models.zip) gives 1.044 mm under the lowest modeled package. Keep this area free of fasteners, glue and cables.
2. Populate the middle five pairs of the Seed's seven debug hole pairs. The selected low-profile [Samtec FTS-105-01-L-D](https://www.samtec.com/products/fts-105-01-l-d) has a [1.27 mm body and 3.05 mm posts](https://suddendocs.samtec.com/catalog_english/fts.pdf). Leave one pair empty at each end. Confirm continuity and pin 1 before applying power. A 0.41 mm square post has a 0.580 mm diagonal versus 0.610 mm modeled bores. Go/no-go test actual pins and plated holes before assembly. Never force pins. This is an alternate to the [Daisy team’s suggested 10-pin part](https://community.daisy.audio/t/seed3-and-jtag/9514).
3. Use a 14-position STDC14 flat lead such as the [STLINK-V3SET cable](https://www.st.com/resource/en/user_manual/um2448-stlinkv3set-debuggerprogrammer-for-stm8-and-stm32-stmicroelectronics.pdf#page=29), without a tall latch or additional strain relief. The [FFSD socket](https://suddendocs.samtec.com/catalog_english/ffsd.pdf) envelope is 13.08 × 3.05 × 5.08 mm. Center the socket with one empty pair at each end and check the stripe against [Daisy’s orientation guide](https://docs.daisy.audio/tutorials/cpp-dev-env/). The unshrouded header permits misalignment.
4. Disconnect power, open the lower shell and keep the controller installed. Support the carrier, disconnect any service USB plug and free the service lane marked on **User.Drawings**. Grip the socket ends. Lift squarely 3.50 mm, slide 24 mm toward the Seed USB end and withdraw through the open base. Reverse this sequence to connect. Never pull on the wires. Use the rear input to power the instrument during SWD operation and keep the on-module USB empty.
5. Check five unpowered cycles with the real lead, inspect pin alignment and verify SWD target detection, reset and reconnect on the bench before release. The [motion test](../programmer.rs) clips triangles over the swept socket, ribbon and tool envelopes in both directions. The raised plug has 1.261 mm to the deck and 0.450 mm to the pin tips. A 0.15 mm short lift with 0.10 mm longer posts leaves 0.20 mm. The socket tolerance trial expands X by 0.40 mm and Y by 0.10 mm per side and adds 0.15 mm above the raised body. Use a thin insulated tool within the tested envelope. The rigid gauges omit fingers, ribbon bending, molding flash, grip forces, real wiring and unmodeled supports.

## Ports and fit

- Keep both DIN locations and the original USB opening. J60 handles power and MIDI. J80 and J81 require round holes only. Check the [flush datums](depth.tsv) before drilling.
- The internal USB-C lip remains 0.999 mm beyond the left edge. Its center is 0.40 mm lower. The padded test plug clears the shell rib and deck. Disconnect the rear cable and isolate J31 and J33 and remove the J32 shunt before bench use of the Seed USB.
- Keep both thermal strips, harnesses and clips outside the marked service lane including the space below the free end. Check H4 and the carrier support. The [seven-board SolidCraft assembly](../thermal-assembly.md) registers the header to this seating plane. The older cable gauges use different placements.

## Carrier pad and J32

Print the [underside contact gauge](contact.svg) at actual size. Check the 100 mm line. The outline is shown through the board with USB at the top. The notch avoids the J71 wire tails. The carrier has no backside components. Allow for solder, slots and assembly tolerance. Check pad compression and support loads with the actual board before using the [thermal results](../../rear/qualification.md#internal-heat-paths). The second strip at the shell seam has no verified mating surface yet.

The [contact check](contact.tsv) clips triangles over four adjacent rectangles forming a single cut part and tests clearance to 102 carrier pad and cutout openings (small vias excluded). Minimum nominal hole-edge clearance is 1.79 mm. The 6 × 3.2 × 10 mm J32 shunt envelope has 3.915 mm to the modeled deck. It lies beyond the ST-Link sweep. Route the J31 wires toward the keys and keep them out of the shunt area. Confirm finger or tool clearance with a sample.

## Reproduce the gauges

From V2/segmented set T to an empty temporary directory, KICAD_CLI to KiCad 9.0.8, SHELL_STEP to the supplied Part Studio 1.step and SEED3_MODELS to the extracted manufacturer folder. The KiCad 9 export uses a 1.04 mm core and places the module on a 1.16 mm datum. The gauge registers it to the 5.245 mm assembled top face before adding the 3.10 mm standoff. Inspect the export log for missing parts. The driver package models unavailable in this check are outside the swept region.

```sh
set -e
rustc --edition 2024 case/import.rs -o "$T/import"
"$T/import" "$SHELL_STEP" "$T"
"$KICAD_CLI" pcb export stl -o "$T/ref.stl" "$T/reference.kicad_pcb"
"$KICAD_CLI" pcb export stl --no-dnp --subst-models -o "$T/controller.stl" controller/controller.kicad_pcb
sed 's|${SEED3_MODELS}|'"$SEED3_MODELS"'|g' sidecar/sidecar.kicad_pcb > "$T/resolved.kicad_pcb"
"$KICAD_CLI" pcb export stl --component-filter A1 -o "$T/sidecar.stl" "$T/resolved.kicad_pcb"
rustc --edition 2024 -O case/programmer.rs -o "$T/gauge"
"$T/gauge" "$T" --contact
"$T/gauge" "$T" --kicad
```
