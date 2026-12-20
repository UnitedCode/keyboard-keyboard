# Rear power and audio · V2

**For the [flush recess trial](../case/recess/README.md), use the two round holes in the recessed wall and omit J64–J67 on the power board.** Use [ports](../ports/ports.kicad_pro) for both jacks and USB. Wire J82 to deck J1 and J83 to J2. The positions and drilling instructions below apply to Rev C only.

**USB-C only, prototype C.** Use a regulated 5 V C-to-C supply advertising 3 A. [Plug-in power, MIDI, amber indicator and optional switch](../inlet/README.md). [Test record](validation.md) · [Source, fault, copper and heat limits](qualification.md).

**Engineering prototype. Hold fabrication and production.** [KiCad project](rear.kicad_pro) · [Schematic](rear.kicad_sch) · [Layout](rear.kicad_pcb) · [Component and pin table](parts.tsv) · [Native assembly](../case/solidcraft.md) · [Reproduce checks](../verify.md)

Facing the **back** of the instrument, read left to right.

| Port | Connection |
|---|---|
| LINE OUT | J65, stereo 3.5 mm TRS. J67 to deck J2 |
| LINE IN | J64, stereo 3.5 mm TRS. J66 to deck J1 |
| MIDI OUT | Wired 180° DIN-5 to deck J5 |
| MIDI IN | Wired 180° DIN-5 to deck J4, optically isolated |
| USB MIDI + POWER | J60 in the factory recess. 5 V, 3 A advertisement, USB MIDI 1.0 and UMP with the USB firmware |

MIDI sockets occupy the two existing holes above the seam. DIN carries legacy serial MIDI. Keep deck J1, J2, J4 and J5 unpopulated. Use their pads for strain-relieved tails. J66 and J67 pads 1, 2, 3 go to tip, ring 1, sleeve respectively. Use screened pairs for left and right. J9 retains the floating two-wire 8 Ω speaker at the factory grille. Keep motor, power and speaker pairs away from the audio and Hall runs.

Use the embossed DIN contact numbers. On IN wire 4 → J4.2, 5 → J4.4. Leave 2 isolated. On OUT wire 4 → J5.2, 5 → J5.4, 2 → J5.3. Leave 1 and 3 open on both. Confirm with continuity and a current-loop tester before connecting another instrument.

## Rear of the photographed instrument

**Reuse both existing DIN holes and the cable recess.** The inlet replaces the external access to the Seed3. There is no separate power port or external switch. See the [inlet harness](../inlet/README.md).

[Two round bores](openings.json) through the assembled seam, listed in rear-view order. X increases to the viewer’s left. These are assembly coordinates from the shell STEP, not distances from a case edge.

| Function | X, Z mm | Case bore | Trial plug body |
|---|---|---|---|
| J65 out | 185.3, 12.1 | Ø10 mm | Ø8.5 mm |
| J64 in | 162.3, 12.1 | Ø10 mm | Ø8.5 mm |

[Wall sampling](wall.tsv) tests the lower shell and its lip around each bore and radial offsets of 0.5 and 1 mm at one-degree intervals. The lower shell has a stepped lip. Test the upper half, plug reach, strain relief and both cable orientations before making a jig. The inner bracket has round openings Ø9.6 mm for the jack envelopes only.

**MIDI OUT on the left, IN on the right, viewed from behind.** The [photo fit](../case/solidcraft.md#rear-socket-registration) puts OUT at X +25.4 and IN at −25.4 with both centers at Z 24.9 mm. These are estimates. Keep the actual holes and flange screws as the physical datum. Do not drill the DIN pattern from the render.

## Wiring

- Fit R74, leave J69 empty and plug in to start. For a later switch remove R74 and fit a latching contact across J69. Keep both conductors insulated. Route them to a reachable location. No switch cut is required today.
- Connect a normally closed thermal cutout at the converter across J68. An open lead inhibits power. Select and qualify its trip temperature, mounting and contact life before use. Do not bypass it in the instrument.
- J62.1 RUN and J62.2 GND go to the input of the [S13V20F5](https://www.pololu.com/product/4085). From its regulated output make two separate positive and return pairs to Seed carrier J32 and deck J40. Both pairs use pin 1 positive. No raw USB or RUN on J40. J32’s legacy net label PACK_5V now denotes the regulated supply. Strain-relieve all direct wire tails. J33 still feeds J8.
- J71 is the dedicated two-wire landing for a separate amber LED behind an existing status window. R73 supplies the LED from SWITCH and Q61 shunts it when RUN rises. It may flash during startup. Steady amber means power is present but the protected rail is down. Check the source, thermal contact and protection circuit. With no VBUS it cannot light. Never connect a battery.
