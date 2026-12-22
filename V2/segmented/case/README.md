# Lower case fit · V2

> **Historical reference.** The [current seven-board design](../review/README.md) combines protection, ports and Seed3 on one carrier. Earlier board counts, rear layouts, battery options, CAD placements and quotes are superseded.

**[Current seven-board SolidCraft assembly with upper frame and curved tray](thermal-assembly.md)** uses external USB-C power. The battery, its insulation and its lead no longer exist. The historical drawing and older bay study below are for comparison only.

[Export the movable SolidCraft STEP assembly and render it with KiCad](solidcraft.md)

**Hold fabrication.** The proposed assembly clears the sampled base of the supplied replacement shell. The export has three solids called Base, LeftLeg and RightLeg. It lacks the matching lid. Use the [Mod Mmm stack](https://github.com/dcpedit/mod-mmm#the-build-stack) as a starting point for key positions. This is a fit study for this particular model. Other Model M shells can have different controller brackets.

![Projected lower case with the carrier, battery, ribbons and support locations](plan.svg)

[Minimum gaps](gaps.tsv) · [Placement trials](trials.tsv) · [USB and pin heights](module.tsv) · [Hall field budget](field.tsv) · [Reproduce](../verify.md#case-geometry)

## Registration and mounting

All dimensions in mm. The supplied Part Studio 1.step has SHA-256 b7556c63565f230f87ef83f53a8f327109b22faa51c37b102319511dbc2a2b81. The model spans 482 × 208 in plan. Case coordinates preserve STEP X and Y with +Y toward the rear. Subtract 1.62 from STEP Z to set the rear interior floor near zero. The imported rear floor is about 8 thick. The [Onshape replacement base](https://cad.onshape.com/documents/4e3738608f53b5b20d6f0711/w/90dfacc1691d39f03a9a5c75/e/d94a28daf604a7df283f88a8) is a community design. Confirm that the physical shell matches.

- Place the carrier rear left at (−141, 85.43, 1.50), with KiCad Y toward the front. Guide centers (−129, 80.43) and (−105, 80.43) match the 24 pitch at Y 80.33. The 3.0 pegs in 3.5 holes leave only **0.15 nominal radial margin** after this offset. The front edge at Y 35.43 leaves **0.10** to the catch at Y 35.33. The ledge and clip ramp are intended contacts, including the 0.04 sampled near-contact. The slot from Z 1.495 to 3.995 accommodates the 1.2 board. Check actual tolerances and the insertion path before committing to the profile.
- The [Seed3](../seed/README.md) Z offset is 3.5. The official Rev5 STEP reaches Z 11.06 installed. The as-modeled tails project 2.86 below the carrier and would penetrate the floor. **Use short pins trimmed to 0.75 maximum below the PCB including solder**, deburr and inspect insulation. Confirm header stack and clearance to the module underside. The 12 wide × 7 high USB gauge centered at X −117 and Z 9.48 clears the lower case from Y 86.4 rearward by 2.68 vertically. Check insertion depth, plug overmold and the lid.
- Rotate the [six-board assembly](../assembly.stl) about X by +10° around Y 121.231855, Z 0. Place that axis at case Y −0.8, Z 8.85. Subtract 188.30427 from assembly X. This trial pose clears the front retainers. Moving 4.7 toward the front fails the row 5 allowance. The lid must independently locate the switch centers. Do not force the screws to pull boards into position.
- Use a black 3D-printed polymer backplate bridging over the rear components. The 62 seat envelopes extend 4 below the seating faces. No floor posts through the battery. Fit the frame without pressure on the pack. Verify rail stiffness, screw ends, insertion order and removal. The mesh shows individual seats, not the supporting structure.
- J4 and J5 use soldered MIDI tails. Keep the two rear corners above the legs clear. Lock the [signal ribbon](../sidecar/ribbon.md) into J31 on the carrier and J12 under the deck. J32 takes a shunt. J33 supplies J8. Plug the speaker into J9 on the underside before seating the controller. Check that cable bends and restraints fit the envelope.

## Occupied space

**Mount one [SparkFun COM-09151](https://www.sparkfun.com/speaker-0-5w-8-ohm.html) face down at the molded grille.** The owner confirmed that the speaker fits this location. The passive speaker connects by a floating twisted pair to [J9](../standalone.md). Keep both clips clear, seat the rim only and leave the cone free. No PCB extension, case cutting or additional amplifier.

**J9 underside clearance.** Mount the JST PH header at (312.0, −190.0) mm in KiCad. Using the M3 143 mm case mesh and the documented motherboard ribbon path, the nominal 6.4 × 5.0 × 11.5 mm connector and lead-exit envelope clears the nearest case contents by 2.45 mm and the ribbon by 2.66 mm. The lead-exit envelope includes 3.5 mm beyond the [8 mm mated connector](https://jst.de/file/download/1032/ph-wtb-connector). Confirm the actual lead bend and plug access on the assembled case.

The [underside photo](grille.rs) places the center near X +159, Y +60 on the player’s right. Kickstands are at the rear and X reverses when viewed from underneath. Use the physical grille as the datum. The replacement STEP lacks these grille and clip details.

| Fit check | Result in mm |
|---|---|
| SparkFun dimensions | Ø50 × 16 overall, Ø28 base |
| Trial profile | Face at Z 0.5, 2 thick rim, basket tapers to Ø28 at 10 depth, magnetic center assumed at Z 13 |
| Closest electronics in plan | Old battery overlapped by 8. Revised battery clears by 66.5, boost by 17 and motor 1R by 4.75 |
| Overhead at photo center | 1.124 nominal, 0.438 minimum across ±0.5 deck Y/Z corners |
| Full Ø50 × 16 cylinder control | 3.935 interference at the front edge in the worst pose |

The [grille sweep](grille.tsv) perturbs photo corner picks by ±10 pixels and center by ±4 pixels. Across the resulting rounded X 151–166 and Y 55–66 bounds, the battery and boost retain at least 58.5 and 9 mm horizontally. All four corner trials fail either the floor or deck. The front left trial also crosses the 1R envelope in plan. These trials measure sensitivity to reading the photo. Keep the speaker fixed and verify the real center, gasket, terminals, 1R tab and clips against the actual assembly.

The basket slope is assumed. Check the [available depth by radius](basket.tsv) measured upward from the rim plane, including solder and wires. Each row is the sampled minimum over a 1 mm radial band at the photo center with the deck lowered 0.5 mm. At radius 14 the available depth is 16.44, falling to 12.07 at radius 25. Allow additional margin for manufacturing and movement. Confirm the field with the installed magnet before enabling haptics.

### Archived battery and power trial

The retired trial placed the protected [Enepower 22E](../battery/README.md) flat at X 14–67.5, Y 49–83.4 and Z 1.5–12.5. The [fit comparison](flat.tsv) leaves 6.334 mm nominal overhead and 5.648 at the worst sampled deck offset. Expanding each side and the top by 1 mm still leaves 3.199 mm. This extra envelope is a test assumption. Confirm supplier tolerances and life-cycle dimensions. The old AC307046 laid flat at X 11, Y 36.5 overlaps the molded catch by 4.995 mm.

The dashed outline is a local insulated heat spreader, X 11–73, Y 47.5–85.5 and Z 0–1.5. The proposed stack uses a 0.5 mm aluminum core with dielectric layers and insulated edges within the remaining millimetre. Keep the black printed backplate. The 0.005 mm floor residual is mesh rounding at intended contact. Qualify the [heat path](../battery/README.md#flat-thermal-interface) with a heated dummy, smooth support, independent retention and no preload. Verify retention, insulation and Hall behavior with the assembled pack.

Reserve X 67.5–90, Y 43–55, Z 2–11 for the lead bend toward the power assembly at X 91–117, Y 45–79, Z 1–10. Trial the PCM at the +X end with the wires exiting toward the front. Confirm the 50 mm lead, PHR-3 plug and mating header, guard, loop losses, strain relief and access with a fixture. The lead box is a keepout. It does not simulate the wire path.

See the [shielded variant](../shield/README.md) for the taller through openings. The ten [driver channels](../controller/README.md) are on the underside of the control deck within its existing depth allowance. The former 55 × 27 × 6 box was removed. Wire bends, solder joints and strain relief still need a fit check. The left and right purple boxes reserve 9 × 9 × 2.8 per mounted row actuator. These are horizontal envelopes, including adhesive. Verify tilt and casing tolerances. Use the [revised tab positions](placement.md). The minimum motor-to-sensor distance is 10.98 mm. The [key routing table](routes.tsv) uses key centers for left or right selection. [Compare coupling, magnetic budget and test method](../battery/README.md#row-feedback-fixture).

## What passed

The [solver](check.rs) samples the exported triangle surfaces at 0.25 spacing. It projects the six board spans, a 2 underside allowance on each row, 3 on the deck, the bare rear corners at |X| above 207 and local Y more than 12 behind deck center, tilted seats and 7 wide ribbons with 0.16 below their paths. It compares these to a height map and component boxes, treating the peg seats and undercut separately. Vertical distances are approximate. Small features, lateral distances and insertion paths need direct checks. Four simultaneous ±0.5 Y/Z placement corners leave as little as 0.241 mm over motor 5L with the motor boxes fixed to the case datum. Resolve this clearance with the actual mount stack. This does not include angular error or part tolerances.

**Missing evidence** includes the top shell and key openings, OLED and bezel, controls at full travel, audio and DIN access, harness bend radii, frame, restraints, fastener stack and moving legs. The 3D review file uses bare core PCBs, simplified accessory boxes and ribbon surfaces. Verify a closed assembly and material tolerances before ordering boards. No case cutting or raised base is assumed.
