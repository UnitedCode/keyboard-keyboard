# Revision B verification record

The [instrument](../README.md) uses the five row boards, controller, Seed3 carrier and rear USB-C PCB. This record applies to the optional encoder configuration with J69 closed and the J68 interlock healthy.

| Check | Observed |
|---|---|
| [KiCad 9](../kicad.tsv) | All eight projects had zero ERC or DRC errors, open connections and parity errors. Review 152 library footprint warnings and one symbol warning. |
| [Netlist and analog checks](../virtual.txt) | 109 rear pins, five ribbons and remote Seed harness checked. Swapped leads rejected. 100 sensor pairs, 12 pots and EC11 tested. The 8 Ω speaker model produced 33.43 mW at the specified sine stimulus. |
| [ARM replay](../arm.txt) | All five haptic firmware traces matched their saved references byte for byte. Normal run recorded 83,271 ADC reads, 34,018 audio frames, 30 triggers across all ten zones and a silent tail. |
| [USB replay](../usb-test/enumerate.rs) | Ten host tests passed including the 90-note panel replay with concurrent USB, DIN, AUX, zone timing and accessory. 12.90 mW peak in the mix and 1.369 A peak modeled input. |
| [Thermal network](play.tsv) | 14 unit tests passed including historical controls. 19 operating points passed and nine held for heat. [Read the limits](qualification.md) before interpreting the controls. |
| [Mechanical checks](../case/solidcraft.md) | Two geometry unit tests passed. SolidCraft checked 1,755 bodies with 52 pre-existing internal and plug-envelope overlaps. 31 out-and-back movements restored all 783 transforms to 1 µm. |
| [Round openings](wall.tsv) | Three new shell bores. 3,240 of 3,240 radial samples found the wall. No production drilling coordinates established for the physical donor. |
| [Field screen](stray.tsv) | Paired-current cancellation unit test passed. This estimate does not resolve near-threshold actuation, actual shield leakage, force or feel. |

The ARM run uses a Rev4 processor proxy. The combined USB and haptic image builds, but the emulator stopped on an unmapped USB peripheral at 0x4008003c. The five ARM runs use the haptic image with USB disabled. The USB class and combined synth replay run on the host, with their results and ARM timing fed to the power models. No simultaneous USB interrupt timing, physical serial link, real enclosure soak or destructive fault test has been demonstrated. [Bench plan](../bench.md).
