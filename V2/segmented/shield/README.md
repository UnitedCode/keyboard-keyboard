# Should V2 ship with ten haptic motors?

> **v2.1.2** · [Optional motor positions and motor-free build](../release/haptics.md). Earlier placement and field trials below use the old positions.

**Keep them optional.** Build one row with its two neighbors on the black printed backplate first. The cup and bottom plate cleared the original 145-count stress case in simulation. A slightly deeper touch, speaker leakage or a change in switch sensitivity can still generate a note. The weakest part of this design is consistent feel across a long plastic support. None of the 72 simulated supports met the proposed 6 dB uniformity goal, even without the shield.

[Case and factory grille](../case/README.md) · [Input geometry](../case/mounts.tsv) · [How to reproduce](../verify.md#shield-and-printed-backplate)

## Mechanical trial

![Ten openings in the proposed black printed backplate](windows.svg)

Keep two removable actuator carriers per row. Use black, nonmagnetic polymer without iron filler. Reserve the [through openings](windows.tsv) and retain the carriers from the sides. Leave room for the actuator termination through 6 mm radius toward the center of the instrument. The opening and slot dimensions are targets for a print coupon. The projected plan is not a manufacturing template. Clip strength, print tolerance, warping, wire bend, vibration isolation and shell closure remain unverified.

The [Vybronics drawing on page 13](https://www.vybronics.com/wp-content/uploads/datasheet-files/Vybronics-VG0825001U-datasheet.pdf#page=13) gives an 8 ±0.1 mm body and 2.55 ±0.1 mm height, with separate 0.15 mm tape and 0.3 mm foam. The manufacturer [warns about attracted iron](https://www.vybronics.com/wp-content/uploads/datasheet-files/Vybronics-VG0825001U-datasheet.pdf#page=11). Mechanically capture and insulate the alloy. Keep loose foil away from the motor. Obtain supplier approval for a foam-free version and verify that the shield never rattles or loads the actuator.

| Proposed stack | Dimension |
|---|---:|
| Clear diameter × height | 8.60 × 2.90 mm |
| Formed cup, bottom plate | 0.051 mm each |
| Exterior dielectric allowance per face | 0.025 mm |
| Outside diameter × height | 8.752 × 3.052 mm |
| Extra space inside above maximum body plus tape, before inner insulation | 0.10 mm |

The [fit sweep](clearance.tsv) tests 10 locations in the lower-shell STEP, including the termination envelope and four ±0.5 mm relative Y/Z offsets. A version enlarged for the stock foam overlaps by 0.035 mm. Omitting foam leaves **0.115 mm** at worst, before tolerances. There is no room for an extra printed floor or roof there. The shield and retaining web are separate. Only the envelopes are clearance tested. Neither the lid nor the full printed plate is available in CAD.

## Field calculation

[Solver](field.rs) · [Material sweep](material.tsv) · [Five sets of 1,000 path gains](gains.tsv)

Model a vertical-axis 2 mm radius current loop centered in the housing. The source is a proxy for changing leakage. Normalize it to an assumed 0.20 mT on axis at 10 mm in free space. The axisymmetric finite-volume solve uses flux divided by 2π as its unknown, with relative reluctivity divided by radius in the diffusion operator. Set flux to zero on the axis and distant boundaries at 800 mm. The fine mesh reproduced the analytical free loop field near 10 mm to within 0.1%. Doubling near-field resolution changed the gapped peak from 1.38 to 1.35 ADC counts. Also test loop radii of 1 and 3 mm.

For each path multiply the existing inverse-cube estimate by the ratio of shielded to bare field **magnitude** at the same mesh cell. This avoids dividing by an axial null. It cannot predict vector cancellation, field rotation at the tilted Hall die or the effect of neighboring shields. Sum the paths with aligned signs for the step test. Use effective relative permeability 1,000 as a trial assumption. Material forming, DC bias, eddy currents, actual magnet and coil geometry and the 3D exit slot remain unknown.

| Shield shape | Highest added counts, ten aligned |
|---|---:|
| Bare | 4.67 |
| Flat disc | 4.91 |
| Open cup | 2.55 |
| Ideal closed shell | 0.68 |
| Cup with a 0.025 mm circumferential joint to the plate | 1.35 |
| Same joint with 20% assumed bypass | 2.01 |

The field bypass blends 20% of each bare path with 80% of its screened equivalent to explore leakage at unmodeled openings. It is an assumption, independent of the simulated joint. The [sweep](boundary.tsv) covers 0–100%. Specify [0.051 mm MuMETAL foil](https://www.magnetic-shield.com/mumetal-perfection-annealed-foil/) with vendor-qualified forming and final anneal. The [material data](https://www.magnetic-shield.com/content/MuMetal%20Fully%20Annealed%20Foil%20Data.pdf) give 8.7 g/cm³ and about 0.74 T saturation. The linear model predicts a peak cell field of 0.446 T for the nominal changing source alone. A permanent bias could saturate it. At 0.20 mT equivalent DC the separate model reaches 0.46 T. Their sum could exceed saturation, invalidating the linear result. Measure DC and AC together before accepting any attenuation figure.

## What the instrument did

- The [shielded ARM replay](../controller/shield-arm.txt) used the same firmware hash and strike pattern as the [bare run](../controller/magnetic-arm.txt). Peak input fell from 3.762 to 1.621 mV. All 90 musical notes paired. The [serial timestamps](note-deltas.tsv) matched the no-field control. Five velocities changed by one step and [three pitch bends](note-controls.tsv) changed by at most 51 steps. These comparisons inject motor leakage only.
- At the original 145-count partial touch under a 15 ms aligned step, the four shifted assemblies went from 1–6 unintended starts per 100 positions to zero. At 148 counts, two below threshold, nine positions still fired. The [alternating click replay](playing.tsv) passed all four nominal phases. Scaling key travel by ±2% separately illustrates sensitivity to possible changes in key magnet gain. This does not calculate the real static bias.
- The speaker belongs at the **factory underside grille**. The [combined budget](combined.tsv) peaks at HE81 with 8.01 counts including neighbors and wiring. The [separate speaker test](speaker.tsv) used nominal geometry, four phases each of 55, 110, 220 and 440 Hz and an aligned fault step, with and without motor pickup. All 102 cases passed idle and full presses. With shielded haptics and 0.50 mT speaker change at 30 mm, the aligned step triggered two positions at 145 counts. A 55 Hz sine triggered up to three at 148. At 0.10 mT, the sine trials triggered none at either depth. Even there the aligned step still affected 148-count touches. Use 0.10 mT as an initial speaker screening target, subject to measurement. The COM-09151 magnet is modeled at Z 13 mm. Its leakage is unknown. The 8 Ω rating gives no magnetic guarantee.

## Printed support and feel

[Rail results](rails.tsv) · [Detuning sensitivity](detuning.tsv)

The five 25-station rails use the real row seat positions. Sweep equivalent 16 mm printed web width with assumed modulus 1 GPa at 1.6 mm thickness and 3 GPa at 2 mm thickness, plus a stiffer composite case with EI of 0.2 N·m². Row mass, seat stiffness, cross-row coupling and frequency vary as in the [previous study](../case/placement.md). These are sensitivity bounds, independent of filament color. The model ignores local cutout stiffness, print direction, torsion and nonlinear clips.

The uncut foil adds about 0.088 g per support location. At unchanged force, all 6,480 key and support combinations stayed within 1 dB of their own unshielded response. Including an extra 0.10 g of retention hardware gave 6,468 within 1 dB. With foil alone and a 10% loss of force, only 4,810 remained within 1 dB. The best 10th-to-90th percentile spread was 7.65 dB. Stronger cross-row coupling raised the number of cases with a louder neighboring row from 93 to 655 out of 3,240. Use compliant row isolation in the printed plate trial.

The detuning screen moves a constant-current equivalent loop along Z, differences its shield-induced magnetic coenergy and subtracts the resulting attraction gradient from a 240 Hz spring. DC equivalents of 0.05–0.20 mT at 10 mm, moving masses 0.2–0.4 g and Q of 5–20 are hypothetical. At the smaller difference step the largest predicted shift was about 2 Hz and the largest fixed-frequency loss about 0.44 dB. This is independent of the rail mass calculation. No driver tracking, friction, real spring or measured magnetic circuit is included.

**Bench decision.** Use the same printed supports and keys for no motor, bare motor, equal nonmagnetic ballast and shielded motor trials. Verify rest and travel with the shield installed before calibration. Log acceleration at center, both ends, opposite side and neighbors, driver resonance and braking, and all raw and filtered Hall values with the speaker playing. Prioritize HE48, HE49, HE62, HE63, HE81 and HE82. Require no false notes, misses or stuck releases, repeatable velocity, ≤6 dB spread and ≥6 dB adjacent contrast. If the row fails, leave the drivers unpopulated or disabled. Keep sensor scans running through clicks.
