# V2 actuator placement trial

> **v2.1.2** · [Optional motor positions and motor-free build](../release/haptics.md). Earlier placement and field trials below use the old positions.

**Use the staggered positions for the adjustable prototype.** Keep two wired actuators on each row support. Leave the boards, driver settings, wiring assignments and key mapping unchanged. The mounting tabs must stay mechanically independent of neighboring rows.

![Comparison of predicted Hall pickup before and after shifting the tabs](placement.svg)

## Where the tabs go

[Full coordinates and moves](mounts.tsv) · [Installed plan](plan.svg) · [Case datum](README.md#registration-and-mounting) · [Wiring](../controller/README.md#assembly)

Dimensions in mm. X and Y locate the center of a horizontal 9 × 9 envelope. Z is the underside of the 2.8 high envelope including adhesive. Positive Y points toward the rear. Each pair shares Y and Z.

| Row | Left X | Right X | Y | Z | Change in Y | Change in Z |
|---|---:|---:|---:|---:|---:|---:|
| 1 | −114 | 142 | 28.50 | 3.50 | +6.50 | −2.50 |
| 2 | −123 | 142 | 8.25 | 0.25 | +7.25 | −1.75 |
| 3 | −113.75 | 107 | −16.75 | −0.16 | +7.25 | +0.60 |
| 4 | −124.10 | 114.75 | −47.50 | −1.65 | −3.50 | −0.15 |
| 5 | −113.15 | 114.15 | −57.75 | −1.45 | +4.25 | −0.20 |

The largest move is 7.46 mm in three dimensions and 1.10 mm along a row. [Sampled clearance](gaps.tsv) is tight. Row 2 has only 0.255 mm below the motors. Row 5 has 0.754 mm above them nominally and 0.241 mm in the tightest [assembly trial](trials.tsv). Rows 4 and 5 have only 1.25 mm between box edges in Y. Check adhesive, tilt, travel, fasteners, wire exits and the lid with real parts. The model includes actuator envelopes and seats. The tabs and their load paths still need physical validation.

## What changed electrically

The [search](placement.rs) scores the highest sum of aligned pickup over 100 Hall locations at the same assumed motor field. It tests fixed X and two small lateral patterns with several movement limits. It samples Y every 0.25 mm within half a nominal row pitch of the projected centerline and picks the lowest feasible Z on a 0.05 mm grid within −2.5 to +1 mm of the previous height. It checks the floor, overhead geometry, nearby component boxes and pair spacing. The search prunes combinations that already exceed the best peak. This is the best of the [tested options](search.tsv), with no claim of a global optimum.

| At 0.20 mT per motor at 10 mm | Previous | Selected |
|---|---:|---:|
| Closest motor center to sensor | 10.14 mm | 10.98 mm |
| Peak with one active motor | 5.30 counts | 4.17 counts |
| Peak with ten aligned | 6.86 counts | 4.67 counts |
| RMS across 100 locations, ten aligned | 2.13 counts | 1.53 counts |
| Peak including other allowances at the former speaker location | 10.05 counts | 7.90 counts |
| Highest injected signal in the ARM performance | 5.4863 mV | 3.7620 mV |

[Sensor by sensor](changes.tsv), 74 readings fell, 24 rose and two were unchanged at the reported precision. HE75 had the largest increase, from 0.65 to 1.31 counts. HE48 now sets the peak. The [previous traces](https://github.com/UnitedCode/keyboard-keyboard/tree/950ad8f/V2/segmented/controller) and [current firmware comparison](../controller/README.md#hall-interference) use the same ARM image. Note timing and velocity deltas were unchanged despite the smaller injected voltages. The Hall-axis leakage of the real motor remains unknown.

The [rigid offset test](../controller/corners.tsv) translates all sensors together against the fixed tabs. At 145 counts of key travel and a simultaneous 15 ms field step at 0.20 mT, the nominal result improved from 12 unintended activations to zero. Four ±0.5 mm Y/Z offsets gave 10–14 before and 1–6 after. At 0.10 mT all four selected offsets gave zero. Even at nominal geometry a 146-count touch produced nine starts at 0.20 mT. A separate [distance stress test](../controller/mount-sensitivity.tsv) shortens every path at once. This pessimistic bound is not a physical translation. The step tests probe a marginal key at every position, not typical playing or continuous drive.

## How local is the click?

The [route table](routes.tsv) retains every original zone. Mean distance along the row remains 60.8 mm over 90 musical keys. A separate [response comparison](localization.tsv) interpolates force and complex displacement between stations on the [five rails](response.rs). This lets movements smaller than a station affect the result. It compares the previous pair against the selected pair for 36 support models at 220, 240 and 260 Hz. The legacy [single versus paired test](response.tsv) rounds to the nearest station.

- In 9,692 of 9,720 key and fixture combinations, local acceleration stayed within 1 dB of its previous value. This is a comparison band, not a perceptual threshold. Key 52 fell by up to 2.10 dB at 220 Hz. At 240 Hz, 3,226 of 3,240 were within 1 dB.
- A neighboring row responded more strongly at the same X in 354 cases in both layouts. Driving the opposite motor on the same row gave a stronger response at the key in 1,585 cases before and 1,579 after. The count is over model cases, not a probability. Nearest does not guarantee strongest.
- The model applies equal normal force at the motor X. It cannot resolve tab stiffness, offset torque from Y/Z changes, transients or felt intensity. A 10% loss of transmitted force alone would reduce the modeled amplitude by 0.92 dB.

Start with rows 3–5. Swap old and new mounts on the same rail at equal drive. Check key 52 and HE48, HE49, HE62, HE63 and HE75. Compare acceleration under the finger, across the row and on the neighbors. Log Hall travel, pitch bend, modulation and note ordering under repeats, shallow touches and chords. Use the [bench criteria](../controller/README.md#bench-gates) before fixing any tabs permanently.
