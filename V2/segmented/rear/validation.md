# Revision C verification record

> **Historical reference.** The [current seven-board design](../review/README.md) combines protection, ports and Seed3 on one carrier. Earlier board counts, rear layouts, battery options, CAD placements and quotes are superseded.

The [instrument](../README.md) uses the five row boards, controller, Seed3 carrier, rear protection PCB and recessed USB-C inlet. This record applies to the encoder configuration with R74 fitted, J69 vacant and the J68 interlock healthy.

| Check | Observed |
|---|---|
| [KiCad 9](../kicad.tsv) | All nine projects had zero ERC or DRC errors, open connections and parity errors. Review 156 library footprint warnings and one symbol warning. |
| [Netlist and analog checks](../virtual.txt) | 132 inlet and rear pins, five ribbons and remote Seed harness checked. Swapped leads rejected. 100 sensor pairs, 12 pots and EC11 tested. The 8 Ω speaker model produced 33.43 mW at the specified sine stimulus. |
| [ARM replay](../arm.txt) | Prior USB-disabled reference traces reused for haptic timing. Normal run recorded 83,271 ADC reads, 34,018 audio frames, 30 triggers across all ten zones and a silent tail. |
| [USB replay](../usb-test/enumerate.rs) | Eleven host tests passed including the 90-note panel replay with concurrent USB, DIN, AUX, zone timing and accessory. 12.90 mW peak in the mix and 1.393 A peak modeled input. |
| [Thermal network](play.tsv) | 15 unit tests passed including historical controls. 19 operating points passed and nine held for heat. [Read the limits](qualification.md) before interpreting the controls. |
| [Mechanical checks](../case/solidcraft.md) | Three geometry unit tests passed. SolidCraft checked 1,780 bodies with 52 pre-existing internal and plug-envelope overlaps. 33 out-and-back movements restored all 790 transforms to 1 µm. |
| [Round openings](wall.tsv) | Two new audio bores intersect both case halves. 2,160 of 2,160 radial samples found the wall. No production drilling coordinates established for the physical donor. |
| [Field screen](stray.tsv) | Paired-current cancellation unit test passed. This estimate does not resolve near-threshold actuation, actual shield leakage, force or feel. |

The [switch sweep](guards.tsv) checks 52 combinations. With R74 installed, opening J69 has no effect. Removing R74 gives J69 control. Opening J68 always disables RUN. Amber follows the powered but inhibited condition.

The ARM run uses a Rev4 processor proxy. The combined USB1 and haptic image builds. USB hardware emulation has not been verified on this interface. The five ARM runs use the haptic image with USB disabled. The USB class and combined synth replay run on the host, with their results and ARM timing fed to the power models. No simultaneous USB interrupt timing, physical serial link, real enclosure soak or destructive fault test has been demonstrated. [Bench plan](../bench.md).
