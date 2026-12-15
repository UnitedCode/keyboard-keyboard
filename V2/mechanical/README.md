# Should the Model M PCB bend?

**[Current V2](../segmented/README.md) uses six individually supported, flat boards.** The bending analysis below documents the superseded single-board study.

**That study modeled a 0.50 mm four-layer PCB on a supported curve.** At the same center radius, nominal surface strain falls from 1,837 to 919 µε. This is a proposed laminate build pending fabricator and mechanical qualification. The [independently supported 1 mm strips](../two-row/README.md) were the first rigid prototypes.

The steel-to-PCB gap changes to 4.25 mm to preserve the original center surface. This moves each face 0.25 mm toward that surface. Recheck magnet travel, switch retention and lead clearance. At equal modulus the thickness-cubed plate stiffness estimate is only one eighth of the former value. A close-fitting insulating carrier needs relief for underside components and solder joints and support against playing loads. Check every mounting axis. Never force the Seed module to follow the arc. Verify with a physical coupon before release.

![Side view of the curved board and proposed flat rows](section.svg)

## What the earlier build demonstrates

The [Mod Mmm stack and build procedure](https://github.com/dcpedit/mod-mmm#the-build-stack) show that a 1 mm FR-4 PCB can be assembled on this plate. The author suggests clamping the bare board for 24 hours before soldering and [explicitly identifies damage to copper and components as a risk](https://deskthority.net/viewtopic.php?t=28061). I found no measured residual curvature, component strain or service-life qualification for our assembly in those sources. Preforming might reduce the additional deformation after soldering if the shape is retained. Give it no design credit without measuring springback after reflow.

**Why this board is different.** The outer face stretches as the keys curve upward at the front and rear. V2 has 215 underside 0402 capacitor footprints with their terminals separated along that stretch direction. There are also 100 underside SOT-23 sensors, 15 multiplexers, vias, header joints and many local constraints. The glass laminate can survive while a ceramic part cracks. [Murata describes hidden cracks, electrical failure and process controls](https://article.murata.com/en-us/article/strain-crack-mechanism-and-preventive-measures-for-mlcc). A [published PCB bending experiment](https://www.mdpi.com/2072-666X/15/11/1386) measured electrical changes in loaded ceramic capacitors. Neither source qualifies our exact parts.

## Fit and strain calculation

Use the reference steel inner radius of 276.635 mm, subtract 4.25 mm of standoff and half the 0.50 mm PCB. This gives a neutral surface radius of **272.135 mm**. Assume cylindrical bending about X, a symmetric stack, a flat stress-free assembly and the center of the board depth as the tangent datum. The actual plate and its mounting datums have yet to be measured.

- For flat distance s along depth from the middle, angle = s/R, projected distance = R sin(angle), rise = R (1 − cos(angle)). X stays fixed. For the 162.814 mm developed depth, the projected span is **160.397 mm**, rise **12.086 mm**, and end angles **±17.14°**. Do not shorten the KiCad outline to the chord.
- Nominal face strain in pure bending is ±t/(2R). At a common radius, the thickness sensitivity is given below. This calculation excludes screw torque, unsupported spans, copper imbalance, solder fillets, board cutouts, module stiffness, thermal cycling and repeated key loads. A local gauge may read higher or lower.

| Finished thickness | Absolute surface strain | Interpretation |
|---|---:|---|
| 1.6 mm | 2,940 µε | V1 file thickness for comparison only |
| 1.0 mm | 1,837 µε | V2 reference, 0.184% nominal strain |
| 0.8 mm | 1,470 µε | Still above the screening reference |
| 0.5 mm | 919 µε | Current full V2 candidate |

[Murata](https://article.murata.com/en-us/article/strain-crack-mechanism-and-preventive-measures-for-mlcc) reports 1,000 µε as a common consumer assembly process target. It is **not a universal fracture limit** or a continuous-service rating. At this radius that target corresponds to only 0.544 mm of thickness, with zero allowance for local amplification. A thinner board also deflects more under keystrokes. A single installation reduces cycling compared with a moving hinge, while leaving the assembly under load.

[Curved STL](curved-fit.stl) is a fit envelope in millimetres. KiCad's bare core mesh is rescaled to the finished thickness and subdivided at 3 mm intervals. The mesh includes routed edges and holes, omits components and ignores elastic springback. [Stations](stations.tsv) project each footprint **origin**, including all 54 mounts, onto the neutral surface. Positive is toward the rear, with KiCad Y sign reversed. The reference build lists 58 standoffs. Use the actual hole pattern and inspect clearance to steel, especially under A1, J4/J5, protruding leads and the display. Do not pull a rigid module down against a mismatched arc with screws.

## How to keep the curve

1. Register an insulating support on the existing plate and mounting datums. Give each row a flat seat tangent at its switch centers. Keep the original external envelope, cutouts, X positions and row angles. Support the length of each strip under key load. Keep the speaker remote and strain-relieve its cable to the case.
2. At a 20.56 mm row pitch the normal rotates **4.33°** between rows. Over half a pitch the tangent departs from the ideal arc by just **0.194 mm** at the edge, with zero nominal deviation at the center. This is a fit error to allow for in the support, not additional specified key travel. The drawing uses illustrative 18.5 mm strips. The front lip and outermost fasteners need a separate carrier. A 48 mm rear deck departs by about 1.06 mm at its ends. Support it on shaped seats or divide it if the jacks and pots cannot line up.
3. Move multiplexers onto the rigid areas. Keep sensor traces short, pair sensitive analog returns with ground and test settling with the actual connectors. Use replaceable flat-flex cables for the trial. If the assembly must be a single PCB, quote rigid-flex with dedicated hinge regions. [Würth's flex guidance](https://www.we-online.com/files/pdf1/design-guide-flex-solutions-cbt-en.pdf) keeps components and connectors on rigid areas. [SEMI.flex](https://www.we-online.com/files/pdf1/design-rules-semiflex-cbt-en-v1.pdf) is another manufacturer-specific option with deliberately thinned areas and restricted copper. Obtain approved transition geometry, bend lengths and layer assignments before routing.

**Do not cut the routed PCB.** [Boundary survey](seams.tsv) counts straight trace crossings using a half-open Y test. It excludes planes, pads, vias, trace widths and courtyards. It flags nearby mux origins within 4 mm and mount centers within 3 mm. These distances are search windows only.

| Proposed boundary, KiCad Y (mm) | Track crossings | Distinct routed nets | Muxes to review |
|---:|---:|---:|---|
| −152 | 31 | 19 | Check controls and cable exit |
| −131 | 28 | 22 | AM1, AM2, AM10 |
| −110.5 | 36 | 23 | AM3, AM4, AM12 |
| −90 | 29 | 18 | AM5, AM6 |
| −69.5 | 26 | 14 | AM7, AM8, AM13 |

## Evidence needed to clear a prototype

- Measure the actual plate across several X positions. For chord c and center depth h use R = c²/(8h) + h/2 on the measured surface, then apply stack offsets. Check standoff heights, hole axes, insulation, switch seating and magnet-to-die gap at both endpoints with the steel installed. Changing from 1.6 to 0.5 mm can change a through-board gap by 1.1 mm even with perfect XY alignment.
- For a one-piece trial, first test a representative sacrificial coupon with the actual four-layer stack, copper coverage, solder process, mounting holes and components. Compare current parts with caps rotated so their long axes run left-to-right and with flexible terminations. [Murata's layout guidance](https://www.murata.com/en-global/support/faqs/capacitor/ceramiccapacitor/mnt/0027) and [TDK's termination guidance](https://www.tdk-electronics.tdk.com/en/374108/tech-library/articles/products-technologies/products-technologies/soft-termination-mlccs-with-high-flex-cracking-resistance/980870) identify mitigations. They do not address every failure mode.
- Obtain supplier strain and strain-rate limits for the actual parts. Follow [IPC/JEDEC-9704A strain-gauge guidance](https://www.electronics.org/TOC/IPC-9704A.pdf) with sensors near mounts, MLCCs, header ends, cutouts and midspan. Record assembly, removal, connector insertion and hard playing. Check daisy-chain continuity, insulation, capacitance and leakage before and after temperature cycling, dwell under load and representative life cycling. Section suspect samples. Reject cracks, intermittency, out-of-limit strain or permanent parameter shifts.
- Repeat on a full-width assembly before release. Verify the [electrical criteria](../analysis/README.md) in the closed case. A successful initial power-up provides no durability data.
