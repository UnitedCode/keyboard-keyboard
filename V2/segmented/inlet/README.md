# One USB-C inlet · V2

> **Historical reference.** The [current seven-board design](../review/README.md) combines protection, ports and Seed3 on one carrier. Earlier board counts, rear layouts, battery options, CAD placements and quotes are superseded.

**[Current carrier](../case/recess/README.md)** integrates the inlet. Only J60 remains. Follow the [current power wiring](../standalone.md#usb-c-power).

**Plug in to play.** J60 occupies the existing Model M cable recess. Rear legend target **USB MIDI · 5 V ⎓ 1.5 A min**. Leave the Seed3's own socket inside, inaccessible in use. It is for servicing an isolated module only.

| Connection at J60 | Expected behavior |
|---|---|
| 5 V source advertising 1.5 A or 3 A, no host | Standalone sound and DIN MIDI |
| 5 V host port advertising 1.5 A or 3 A and a data cable | Same instrument plus USB MIDI with the USB-enabled firmware |
| Default current with 5 V present | Amber warning. No instrument power or USB enumeration. Try a powered hub whose downstream port supports both data and a 1.5 A or 3 A advertisement. Or power J60 from a compatible charger and use DIN MIDI. |
| Unplugged or no usable VBUS | All dark |

No battery or PD request. A power-only cable can run the synth with a suitable source, but the light cannot diagnose missing data. A charger rating alone does not establish what a USB port advertises.

## Superseded split-board wiring

[Layout](../sidecar/sidecar.kicad_pcb) · [Schematic](../sidecar/sidecar.kicad_sch) · [Pin table](../sidecar/ports.tsv) · [Protection](../rear/README.md). Verify pad numbers before powering.

| From | To | Conductors in pad order |
|---|---|---|
| J72 | Rear J73 | 1 fused BUS, 2 GND. Twist the pair. Allow 260 mm each, 20 AWG copper, ≤28 mΩ hot total loop including joints. |
| J74 | Rear J75 | 1 CC1, 2 CC2. Independent insulated wires to the rear 5.1 kΩ resistors and detector. J75 is rotated. |
| Rear J71 | Existing top status lens | 1 cathode, 2 anode of a separate high-efficiency amber LED. Insulate from the normal status LEDs. |

Install **R74 (0 Ω) and leave J69 empty** for plug-in power. To add a switch later, remove R74 and wire a latching dry contact across J69.1 and J69.2. Never bypass the separate J68 thermal cutout. J69 switches the enable and indicator feed. The inlet and detector remain live when switched off.

D65 protects the data pair at the inlet ([TI pinout](https://www.ti.com/lit/ds/symlink/tpd2e2u06.pdf#page=3)). Both Type-C orientations connect to [Seed3 pins 37 and 36](https://daisy.nyc3.cdn.digitaloceanspaces.com/products/seed3/Daisy_Seed3_datasheet.pdf#page=6) on the carrier. The build uses the USB1 internal full-speed PHY on PB15/PB14. Check impedance and the USB eye on the actual stackup.

## Mechanical trial

Follow the [integrated carrier drawing](../case/recess/README.md) for the current design. The standalone board below is historical.

The PCB is 19.2 × 16 × 1.2 mm. Its origin in the assembly is (−126.6, 106.2, 7.05) mm. Board Y increases toward the player. H70 and H71 center at X −124.6 and −109.4, Y 103.7. Use heads and posts no larger than Ø3.8 mm. The [separate support](../rear/panels.json) uses a bonded shelf and two tapped post envelopes. Trial the shelf bond, threads, plug cycling and strain relief before production. Verify wire exit, overmold and upper lid in the donor. Keep the old Seed USB socket empty. No new USB cut, switch hole or LED hole.

**Prototype only.** [Test record](../rear/validation.md) · [Bench gates](../bench.md). Verify torque transfer into the shell, actual light visibility, CC thresholds at both ends of the harness, plug reversal, brownouts, backfeed, USB suspend and closed-case heat.
