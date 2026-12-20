# Lower case fit · V2

**Hold fabrication.** The proposed assembly clears the sampled base of the supplied replacement shell. The export has three solids called Base, LeftLeg and RightLeg. It lacks the matching lid. Use the [Mod Mmm stack](https://github.com/dcpedit/mod-mmm#the-build-stack) as a starting point for key positions. This is a fit study for this particular model. Other Model M shells can have different controller brackets.

![Projected lower case with the carrier, battery, ribbons and support locations](plan.svg)

[Minimum gaps](gaps.tsv) · [Placement trials](trials.tsv) · [USB and pin heights](module.tsv) · [Hall field budget](field.tsv) · [Reproduce](../verify.md#case-geometry)

## Registration and mounting

All dimensions in mm. The supplied Part Studio 1.step has SHA-256 b7556c63565f230f87ef83f53a8f327109b22faa51c37b102319511dbc2a2b81. The model spans 482 × 208 in plan. Case coordinates preserve STEP X and Y with +Y toward the rear. Subtract 1.62 from STEP Z to set the rear interior floor near zero. The imported rear floor is about 8 thick. The [Onshape replacement base](https://cad.onshape.com/documents/4e3738608f53b5b20d6f0711/w/90dfacc1691d39f03a9a5c75/e/d94a28daf604a7df283f88a8) is a community design. Confirm that the physical shell matches.

- Place the carrier rear left at (−141, 85.43, 1.50), with KiCad Y toward the front. Guide centers (−129, 80.43) and (−105, 80.43) match the 24 pitch at Y 80.33. The 3.0 pegs in 3.5 holes leave only **0.15 nominal radial margin** after this offset. The front edge at Y 35.43 leaves **0.10** to the catch at Y 35.33. The ledge and clip ramp are intended contacts, including the 0.04 sampled near-contact. The slot from Z 1.495 to 3.995 accommodates the 1.2 board. Check actual tolerances and the insertion path before committing to the profile.
- The [Seed3](../seed/README.md) Z offset is 3.5. The official Rev5 STEP reaches Z 11.06 installed. The as-modeled tails project 2.86 below the carrier and would penetrate the floor. **Use short pins trimmed to 0.75 maximum below the PCB including solder**, deburr and inspect insulation. Confirm header stack and clearance to the module underside. The 12 wide × 7 high USB gauge centered at X −117 and Z 9.48 clears the lower case from Y 86.4 rearward by 2.68 vertically. Check insertion depth, plug overmold and the lid.
- Rotate the [six-board assembly](../assembly.stl) about X by +10° around Y 121.231855, Z 0. Place that axis at case Y −0.8, Z 8.85. Subtract 188.30427 from assembly X. This trial pose clears the front retainers. Moving 4.7 toward the front fails the row 5 allowance. The lid must independently locate the switch centers. Do not force the screws to pull boards into position.
- Use a nonmagnetic frame bridging over the rear components. The 62 seat envelopes extend 4 below the seating faces. No floor posts through the battery. Fit the frame without pressure on the pack. Verify rail stiffness, screw ends, insertion order and removal. The mesh shows individual seats, not the supporting structure.
- J31, J4, J5 and J8 use soldered wire tails on their existing pads. Keep the two rear corners above the legs clear. Route A1 wires on top and restrain the loom. Keep the [J31 pin exclusions](../seed/harness.tsv). J32, J33 and the wired speaker at J9 still use PH plugs. Check that cable bends and restraints fit the envelope.

## Occupied space

The [AC307046 assembly](../battery/README.md) occupies X 89–152 and Y 34–84.5 at Z 1–9. Its protection strip faces +X and the leads exit toward −Y. Reserve X 148–178, Y 28.5–33.5 for the bend, then turn toward the power assembly at X 166–192, Y 45–79. The nominal 70 ±5 lead reaches this region. Confirm plug access, strain relief, wire bend and a dielectric guard in a fit fixture. The allowance below the pack is 1 mm and the nominal gap above is 3.79 mm. Require supplier swelling and assembly tolerances before making a removable restraint. Never apply preload. A 24 mm thick pack fails by 12.21 mm.

Reserve 28 × 28 × 8 for the floating speaker at (−174, 68) and 55 × 27 × 6 for the ten-channel driver assembly, pending layout and connector checks. The left and right purple boxes reserve 9 × 9 × 2.8 per mounted row actuator. These are horizontal envelopes, including adhesive. Verify tilt and casing tolerances. The minimum motor-to-sensor distance is 10.14 mm. The [key routing table](routes.tsv) uses key centers for left or right selection. [Compare coupling, magnetic budget and test method](../battery/README.md#row-feedback-fixture).

## What passed

The [solver](check.rs) samples the exported triangle surfaces at 0.25 spacing. It projects the six board spans, a 2 underside allowance on each row, 3 on the deck, the bare rear corners at |X| above 207 and local Y more than 12 behind deck center, tilted seats and 7 wide ribbons with 0.16 below their paths. It compares these to a height map and component boxes, treating the peg seats and undercut separately. Vertical distances are approximate. Small features, lateral distances and insertion paths need direct checks. Four simultaneous ±0.5 Y/Z placement corners leave as little as 0.239 mm over motor 3 with the motor boxes fixed to the case datum. Resolve this clearance with the actual mount stack. This does not include angular error or part tolerances.

**Missing evidence** includes the top shell and key openings, OLED and bezel, controls at full travel, audio and DIN access, harness bend radii, frame, restraints, fastener stack and moving legs. The 3D review file uses bare core PCBs, simplified accessory boxes and ribbon surfaces. Verify a closed assembly and material tolerances before ordering boards. No case cutting or raised base is assumed.
