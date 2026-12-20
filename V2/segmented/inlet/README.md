# One USB-C inlet · V2

**[Current combined board](../case/recess/README.md)** uses the [ports project](../ports/ports.kicad_pro) in place of this standalone inlet. J60, J70, J72 and J74 keep the same connections.

**Plug in to play.** J60 occupies the existing Model M cable recess. Rear legend target **USB MIDI · 5 V ⎓ 3 A**. Leave the Seed3's own socket inside, inaccessible in use. It is for servicing an isolated module only.

| Connection at J60 | Expected behavior |
|---|---|
| 5 V source advertising 3 A, no host | Standalone sound and DIN MIDI |
| 5 V host port advertising 3 A and a data cable | Same instrument plus USB MIDI with the USB-enabled firmware |
| Default current or 1.5 A with 5 V present | Amber warning. No instrument power or USB enumeration. Try a powered hub whose downstream port supports both data and a 3 A advertisement. |
| Unplugged or no usable VBUS | All dark |

No battery or PD request. A power-only cable can run the synth with a suitable source, but the light cannot diagnose missing data. A charger rating alone does not establish what a USB port advertises.

## Build

[Inlet layout](inlet.kicad_pcb) · [Schematic](inlet.kicad_sch) · [Pin table](parts.tsv) · [Rear protection and audio](../rear/README.md). Use straight-through soldered leads. Check the actual pad numbers at both ends before applying power.

| From | To | Conductors in pad order |
|---|---|---|
| J72 | Rear J73 | 1 fused BUS, 2 GND. Twist the pair. Allow 260 mm each, 20 AWG copper, ≤28 mΩ hot total loop including joints. |
| J74 | Rear J75 | 1 CC1, 2 CC2. Independent insulated wires to the rear 5.1 kΩ resistors and detector. J75 is rotated. |
| J70 | Carrier J34 | 1 D+, 2 D−, 3 GND. Short 90 Ω differential cable with a ground return, target ≤60 mm. No VBUS conductor. |
| Rear J71 | Existing top status lens | 1 cathode, 2 anode of a separate high-efficiency amber LED. Insulate from the normal status LEDs. |

Install **R74 (0 Ω) and leave J69 empty** for plug-in power. To add a switch later, remove R74 and wire a latching dry contact across J69.1 and J69.2. Never bypass the separate J68 thermal cutout. J69 switches the enable and indicator feed. The inlet and detector remain live when switched off.

D65 protects the data pair at the inlet ([TI pinout](https://www.ti.com/lit/ds/symlink/tpd2e2u06.pdf#page=3)). Both Type-C orientations connect to [Seed3 pins 37 and 36](https://daisy.nyc3.cdn.digitaloceanspaces.com/products/seed3/Daisy_Seed3_datasheet.pdf#page=6) through J34. The build uses the USB1 internal full-speed PHY on PB15/PB14. Keep the data leads clear of the speaker, converter and haptic wiring. The PCB escapes and solder transitions need impedance and eye checks. Size and test the ground conductor for shared return current, including an open main return fault.

## Mechanical trial

The [flush mounting trial](../case/recess/README.md) places the inlet at Y 89.2168 mm and shifts the Seed carrier 38.5 mm sideways. Its USB cable model covers 55.6 mm of jacket. Budget extra for the terminations and test the complete link. The dimensions below describe the earlier Rev C installation.

The PCB is 19.2 × 16 × 1.2 mm. Its origin in the assembly is (−126.6, 106.2, 7.05) mm. Board Y increases toward the player. H70 and H71 center at X −124.6 and −109.4, Y 103.7. Use heads and posts no larger than Ø3.8 mm. The [separate support](../rear/panels.json) uses a bonded shelf and two tapped post envelopes. Trial the shelf bond, threads, plug cycling and strain relief before production. Verify wire exit, overmold and upper lid in the donor. Keep the old Seed USB socket empty. No new USB cut, switch hole or LED hole.

**Prototype only.** [Test record](../rear/validation.md) · [Bench gates](../bench.md). Verify torque transfer into the shell, actual light visibility, CC thresholds at both ends of the harness, plug reversal, brownouts, backfeed, USB suspend and closed-case heat.
