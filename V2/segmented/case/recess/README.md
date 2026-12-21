# V2 · carrier and rear openings

Use the [current PCB review](../../review/README.md) and [carrier project](../../sidecar/sidecar.kicad_pro). Five rows, one deck and one carrier. Earlier SolidCraft scenes and scripts predate this placement. Do not derive drilling or support locations from them.

- Keep both existing DIN locations and the USB-C opening. J60 handles power and MIDI. J80 and J81 need only circular openings. Check the [flush datums](depth.tsv) on the donor with actual cables before drilling.
- The Seed service USB-C projects 0.999 mm past the left edge of the carrier, inside the case. It is for isolated bench service only. Its tested overmold clears the shell rib and deck. [ST-Link](programmer.tsv) fits seated but cannot lift 5 mm with the deck installed. Fit the lead first.
- Check H4 at the new location and verify the thermal links. [KiCad checks](kicad.tsv) · [Netlist replay](virtual.txt) · [Trace voltage drop](routes.tsv) · [Magnetic estimates](stray.tsv).

Use [the PCB and firmware procedure](../../verify.md) and [access test instructions](../../review/README.md#repeat-before-ordering). For the older eight-board scene only, retrieve this file and matching sources at revision `0fecdda`.
