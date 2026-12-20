# Rear power and audio · V2

**USB-C only, prototype B.** Use a regulated 5 V C-to-C supply advertising 3 A. No cell, charger, mux or fallback input. [Test record](validation.md) · [Source, fault, copper and heat limits](qualification.md).

**Engineering prototype. Hold fabrication and production.** [KiCad project](rear.kicad_pro) · [Schematic](rear.kicad_sch) · [Layout](rear.kicad_pcb) · [Component and pin table](parts.tsv) · [Native assembly](../case/solidcraft.md) · [Reproduce checks](../verify.md)

Facing the **back** of the instrument, read left to right.

| Port | Connection |
|---|---|
| LINE OUT | J65, stereo 3.5 mm TRS. J67 to deck J2 |
| LINE IN | J64, stereo 3.5 mm TRS. J66 to deck J1 |
| 5 V POWER | J60 USB-C, regulated 5 V source advertising 3 A over CC. No data or PD |
| MIDI OUT | Wired 180° DIN-5 to deck J5 |
| MIDI IN | Wired 180° DIN-5 to deck J4, optically isolated |
| USB MIDI | Existing Seed3 USB-C, MIDI 1.0 and UMP firmware option |

MIDI sockets mount in a separate panel to clear the Seed carrier. DIN carries legacy serial MIDI. Keep deck J1, J2, J4 and J5 unpopulated. Use their pads for strain-relieved tails. J66 and J67 pads 1, 2, 3 go to tip, ring 1, sleeve respectively. Use screened pairs for left and right. J9 retains the floating two-wire 8 Ω speaker at the factory grille. Keep motor, power and speaker pairs away from the audio and Hall runs.

Use the embossed DIN contact numbers. On IN wire 4 → J4.2, 5 → J4.4. Leave 2 isolated. On OUT wire 4 → J5.2, 5 → J5.4, 2 → J5.3. Leave 1 and 3 open on both. Confirm with continuity and a current-loop tester before connecting another instrument.

## Rear of the photographed instrument

**Reuse both existing DIN holes and the original recessed USB MIDI opening.** No new switch, speaker jack, charge port or indicator opening. The two audio jacks preserve independent stereo input and output. J60 is a separate power inlet so USB MIDI still works with a low-current host. A host alone cannot run the whole instrument.

[Three round bores](openings.json) in the lower shell, listed in rear-view order. X increases to the viewer’s left. These are assembly coordinates from the shell STEP, not distances from a case edge.

| Function | X, Z mm | Case bore | Trial plug body |
|---|---|---|---|
| J65 out | 185.3, 12.1 | Ø10 mm | Ø8.5 mm |
| J64 in | 162.3, 12.1 | Ø10 mm | Ø8.5 mm |
| J60 supply | 96, 10.9 | Ø13 mm | 10 × 5.4 mm |

Power connector axis Z is 10.4 mm. The drill center sits 0.5 mm higher to keep the bottom of the bore clear of the thick floor radius. [Wall sampling](wall.tsv) tests the bore and radial offsets of 0.5 and 1 mm at one-degree intervals. The lower shell has a stepped lip. Test the upper half, plug reach, strain relief and both cable orientations before making a jig. The inner bracket has round openings Ø9.6 mm for the jack envelopes and Ø11.8 mm for the USB body.

The photos suggest about 2 inches between DIN centers. The [donor model](donor.json) approximates these openings at X +30.8 OUT and −20 IN with Z 17, plus the existing design’s local internal lip relief under the Seed carrier. **Do not use donor geometry as a drilling template.** The generic STEP lacks those installed sockets. Locate the actual holes and screw pattern on the donor and adjust the bracket before fixing its position. No shell cutting has been performed.

## Wiring

- Wire J69.1–2 to an insulated latching contact through the deck W1/W2 guides for the existing top-left toggle. For the encoder build, bridge J69 locally and use plug-in power. J69 switches the enable circuit. Its BUS conductor is live whenever power is attached. Keep the two conductors insulated and together.
- Connect a normally closed thermal cutout at the converter across J68. An open lead inhibits power. Select and qualify its trip temperature, mounting and contact life before use. Do not bypass it in the instrument.
- J62.1 RUN and J62.2 GND go to the input of the [S13V20F5](https://www.pololu.com/product/4085). From its regulated output make two separate positive and return pairs to Seed carrier J32 and deck J40. Both pairs use pin 1 positive. No raw USB or RUN on J40. J32’s legacy net label PACK_5V now denotes the regulated supply. Strain-relieve all direct wire tails. J33 still feeds J8.
- **SW60, J61 and J63 are deleted.** Discard the previous wiring plan. Never connect a battery. J60 data pins are open. The Seed3 USB port can still power its MCU with the deck off. Follow the [partial-power precautions](../standalone.md) until backfeed via the Seed and signal pins is measured. U60 only blocks reverse flow in its own power path.
