# Optional haptics · v2.1.2

**Start with no motors.** The firmware's default feature set leaves haptic control off. The ten amber blocks in the fit study show reserved space. There is no extra PCB, cutout, drilled hole or change to the Model M base or switch holders. The copper and schematic retain the option to test haptics later.

## Motor-free prototype

The full design BOM lists every footprint. Use the following controller population variant for review before ordering a motor-free prototype. This is a proposed assembly override. The KiCad master retains the populated option.

| Action | Parts | Reason |
|---|---|---|
| Omit | All ten wired motors, shields, pads, haptic supply lead and paired leads | No vibration hardware |
| Leave unwired | J40 and J41–J50 | Dedicated motor power and outputs |
| Leave unpopulated | U40–U49 | Ten DRV2605LDGSR drivers |
| Leave unpopulated | U50–U54 | Two bus switches, two decoders and an inverter |
| Leave unpopulated | R400–R421, C400–C419 and C425 | Branch pull-ups, resets and motor supply capacitors |
| Retain | R422, R423 and the existing display circuit | Shared SCL and SDA pull-ups. Check the display's own pull-ups |
| Retain for this trial | C420–C424, R12 and R13 | 3.3 V bypass and trigger components |

Do not enable the haptic firmware feature for this variant. Verify display startup, I²C timing and a complete key scan on hardware. The schematic parity test checks the master design. It cannot validate a partially populated board.

## Optional fit study

The proposed motor is the [Vybronics VG0825001U](https://www.vybronics.com/coin-vibration-motors/lra/v-g0825001u), an 8 mm Z-axis linear resonant actuator rated at 1.2 V RMS and 240 Hz. Use one [DRV2605L](https://www.ti.com/product/DRV2605L) per motor. The [controller schedule](../controller/haptics.tsv) lists the two signal nets and center of each zone. Run one floating pair to the corresponding controller pads. Keep both outputs isolated from ground.

Each optional motor sits above an existing outer ledge. Use a removable insulating pad on the supported part of the ledge. The wider shield envelope overhangs the left ledge slightly. Check a small adhesive sample for full contact on the curved surface, compression, shear resistance and clean removal. The reserved space is 9 × 9 × 3.052 mm per [shielded stack](../shield/README.md), with a 3 mm wide lead exit towards the rear out to 6 mm from center. The adhesive and complete wire paths are not modeled.

| Closest modeled clearance including lead exits | mm |
|---|---:|
| Holder before adhesive | 0.634 |
| Seated upper shell reference | 3.750 |
| PCB mount screw | 3.685 |
| Row substrate | 4.340 |
| Base | 5.466 |
| Hall package | 14.259 |

The holder clearance varies. Fit the adhesive to the measured seating surface rather than assuming one tape thickness. The shell check uses the earlier Lip-Top model at its seated datum. Try the lid installation path and full key travel on a donor. Check Hall readings with the speaker, wiring, fasteners and actuators installed. End mounting may change how strongly the middle keys respond. The previous vibration and magnetic estimates used different positions.

## Keeping KiCad and SolidCraft aligned

The [register](registration.tsv) uses assembly X and local row Y in millimetres. [Row transforms](frames.json) map those datums into the assembly. The motor bottom is 5.25 mm above the local board datum. The KiCad Dwgs.User lines describe off-board parts and the rear lead exits. They do not change copper, drills, outlines or the electrical BOM.

From V2/segmented run `cargo run --release --locked --manifest-path release/Cargo.toml -- drawings .` to regenerate the five drawings and the controller schedule after editing the register. Regenerate after a KiCad save if it reformats the overlay records. The interfaces check compares the drawings, schedule and pad polarities. Run the release binary with `prepare-seats PATH_TO_DOCUMENT_JSON` in a scratch directory to write the ten transforms into a copy called posed.json. Rebuild the private SolidCraft document with the 3.052 mm envelopes before checking it.

The [full release check](README.md) reopens the native file, reads each stored plastic mesh and checks its hash, compares the board and motor transforms and verifies motor volumes and bounds. It measures triangle distances to the loaded geometry including the lead exit allowance. Set LID_OBJ to the unshifted upper shell OBJ to include that separate fit reference. The minimum screening gap is 0.50 mm. The hidden sheet and five old ribbon guides are excluded. The current ribbon is included. Review the full solid scan separately.

**The COM-09151 speaker remains unresolved.** Its original position conflicts with the controller board, AM18, an LED and a resistor. Keep fabrication on hold.
