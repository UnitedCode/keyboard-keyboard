# Rear power · V2

> **Historical reference.** The [current seven-board design](../review/README.md) combines protection, ports and Seed3 on one carrier. Earlier board counts, rear layouts, battery options, CAD placements and quotes are superseded.

**[Current rear panel](../case/recess/README.md)** · Both line jacks and USB-C are on the [Seed3 carrier](../sidecar/sidecar.kicad_pro). J64–J67 have been removed.

**USB-C only, prototype C.** Use a regulated 5 V C-to-C supply advertising 1.5 A or 3 A. [Plug-in power, MIDI, amber indicator and optional switch](../inlet/README.md). [Test record](../case/recess/README.md#virtual-checks) · [Source, fault, copper and heat limits](qualification.md).

**Engineering prototype. Hold fabrication and production.** [KiCad project](rear.kicad_pro) · [Schematic](rear.kicad_sch) · [Layout](rear.kicad_pcb) · [Component and pin table](parts.tsv) · [Native assembly](../case/solidcraft.md) · [Reproduce checks](../verify.md)

The two DIN sockets are above the seam. Facing the back, the recessed group runs LINE IN, USB-C, LINE OUT.

| Port | Connection |
|---|---|
| LINE IN | J80 on carrier, stereo 3.5 mm TRS |
| LINE OUT | J81 on carrier, stereo 3.5 mm TRS |
| MIDI OUT | Wired 180° DIN-5 to deck J5 |
| MIDI IN | Wired 180° DIN-5 to deck J4, optically isolated |
| USB MIDI + POWER | J60 in the factory recess. 5 V, 1.5 A or 3 A advertisement, USB MIDI 1.0 and UMP with the USB firmware |

Keep deck J4 and J5 unpopulated. Use their pads for strain-relieved DIN leads.

Use the embossed DIN contact numbers. On IN wire 4 → J4.2, 5 → J4.4. Leave 2 isolated. On OUT wire 4 → J5.2, 5 → J5.4, 2 → J5.3. Leave 1 and 3 open on both. Confirm with continuity and a current-loop tester before connecting another instrument.

## Rear of the photographed instrument

**Reuse both existing DIN holes and the cable recess.** The inlet replaces the external access to the Seed3. There is no separate power port or external switch. See the [inlet harness](../inlet/README.md).

Use the [current port centers](../case/recess/depth.tsv). The Ø6.6 mm line jack bores are in the recess. Do not drill the old Ø10 mm holes.

**MIDI OUT on the left, IN on the right, viewed from behind.** The [photo fit](../case/solidcraft.md#rear-socket-registration) puts OUT at X +25.4 and IN at −25.4 with both centers at Z 24.9 mm. These are estimates. Keep the actual holes and flange screws as the physical datum. Do not drill the DIN pattern from the render.

## Wiring

- Fit R74, leave J69 empty and plug in to start. For a later switch remove R74 and fit a latching contact across J69. Keep both conductors insulated. Route them to a reachable location. No switch cut is required today.
- Connect a normally closed thermal cutout at the measured hot spot (start with the Seed area) across J68. An open lead inhibits power. Select and qualify its trip temperature, mounting and contact life before use. Do not bypass it in the instrument.
- J62.1 RUN and J62.2 GND go to the input of the [S13V20F5](https://www.pololu.com/product/4085). Connect the regulated output only to J40. Never connect raw USB or RUN directly to J40. Fit J32 as a shunt between RUN and Seed VIN, with no external wires. U32 feeds J33 to J8. Use the [active carrier drawing](../review/carrier.svg).
- J71 is the dedicated two-wire landing for a separate amber LED behind an existing status window. R73 supplies the LED from SWITCH and Q61 shunts it when RUN rises. It may flash during startup. Steady amber means power is present but the protected rail is down. Check the source, thermal contact and protection circuit. With no VBUS it cannot light. Never connect a battery.
