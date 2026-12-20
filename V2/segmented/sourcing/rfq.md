# Keyboard Keyboard V2 · request for quotation

Please quote the applicable lines below for a January 2027 purchase. Separate a three-instrument pilot from a 100-instrument production run with five spare sets. This is a request for pricing and availability only. Any production order will follow approval of samples and drawings.

For each line please include manufacturer, exact part and revision, packing, MOQ, order increment, USD price, tooling, shipping terms, quote expiry and any cancellation restrictions. Distinguish stock available to allocate from shared inventory and factory forecasts. Give the quantity that can be held through our purchase date, reservation terms, earliest shipment, balance dates and repeat order lead time. Identify lifecycle notices and lot traceability. List proposed alternatives separately.

## Electronic components

| Manufacturer and part | Pilot | Production incl. spares | Additional offer requested |
|---|---:|---:|---|
| TI DRV5053RAQDBZR | 300 | 10,500 | Price four full 3,000-piece reels as an alternative covering both lots |
| TI DRV5053RAQDBZRQ1 | sample lot | 10,500 | Alternate only, pending qualification |
| TI SN74LV4051APWR | 60 | 2,100 | Reel vs cut tape |
| Hirose FH12-12S-0.5SH(55) | 30 | 1,050 | Also quote ten fixture sockets separately |
| Traco TSR 1-2433 | 3 | 105 | Exact version |
| Diodes PAM8302AADCR | 3 | 105 | Exact version |
| Alps EC11E18244AU | 3 | 105 | Confirm shaft and switch |
| Lite-On 6N138 DIP-8 | 3 | 105 | Qualification sample |
| Daisy Seed3 65 MB | 3 | 105 | Primary, confirm header configuration and hardware revision |
| TI LM66100DCKR | 3 | 105 | U31, SC-70-6 |
| TI TPSM83101SIUR | 3 | 105 | U32, active discharge, SIU0008A, no automatic substitution |
| RT0402BRD0793K1L and RT0402BRD0710KL | 3 each | 105 each | R31 and R32, 0.1%, 25 ppm/K or better |
| C2012X5R1A226M125AE | 6 | 210 | C33 and C35, 22 µF 10 V 0805 |
| GRM21BR61A476ME15L | 6 | 210 | C34 and C36, 47 µF 10 V 0805 |
| KGM32LR51E476MU | 3 | 105 | C37, 47 µF 25 V 1210 |
| JST B2B-PH-SM4-TB | 6 | 210 | Carrier J32 and J33, include mating harnesses |
| 128 × 64 SSD1306 display | 3 | 105 | 3.3 V I²C, 0x3C |
| Enclosed protected V50 pack | 3 | 105 | Confirm fixed 5 V output under load, revision, dimensions, safety and transport documents |
| DRV2605L module and VG1036001D trial LRA | 3 | 105 | Optional, external edge input, 3.3 V logic |

For MLCCs include bias curves and worst-case effective capacitance after tolerance, temperature and aging. Require at least 10 µF total at 5.25 V across C33 and C35, at least 40 µF total at 5.4 V across C34, C36 and C37, and at least 20 µF total at 5.4 V across deck C303 and C314.

## Row jumpers

Quote one sample per route, then 3 and 105 pieces **per route**. Please propose a repeatable custom flex option for R1 and any other route where a stocked jumper cannot fit. Include pricing for panelizing five lengths together, supplying labeled sets and repeating the order from the same drawing.

| Route | Modeled distance between connector mouths | Tightest modeled radius | Catalog sample for comparison |
|---|---:|---:|---|
| R1 | 11.536 mm | 5.52 mm | Custom short flex |
| R2 | 23.530 mm | 28.81 mm | GCT 05-12-A-0030-A-4-06-4-G |
| R3 | 44.304 mm | 68.45 mm | GCT 05-12-A-0050-A-4-06-4-G |
| R4 | 65.658 mm | 12.65 mm | GCT 05-12-A-0076-A-4-06-4-G |
| R5 | 86.633 mm | 12.99 mm | GCT 05-12-A-0101-A-4-06-4-G |

Use [Hirose FH12-12S-0.5SH(55)](https://www.hirose.com/product/p/CL0586-0704-0-55) bottom-contact ZIF sockets on both boards. Provide 12 parallel traces on 0.50 mm centers, same-face gold contacts, no crossover. The facing sockets reverse pin numbers in the assembled instrument. Use the [Hirose termination drawing](https://media.digikey.com/pdf/Data%20Sheets/Hirose%20PDFs/FH12_Rev2018.pdf#page=10) for the proposed cable construction. Target 6.50 mm tail width, 5.50 mm outer conductor center span and **0.30 mm total finished thickness** at each contact end including reinforcement. Identify material, plating, tolerances, stiffener length, exposed contact length and recommended minimum static bend radius.

Please supply a dimensioned drawing showing seated depth, length outside each mouth before bending is permitted, proposed overall cut length and tolerance. Allow for assembly without tension in a lane 7 mm wide and 6 mm deep. The model assumes 2 mm straight beyond each mouth. Flag any conflict. Distances above exclude insertion and assembly allowance. **Do not cut or build to those distances.** Include electrical continuity and isolation test terms.

## Separate controller harness

Quote 3 and 105 keyed 40-position 2.54 mm IDC socket breakouts for a 2 × 20 header with 25 individually identified, solderable tails to the control PCB. Map positions 2–20, 22–26 and 40 straight through by number. Individually insulate unused conductors including pins 38 and 39. Quote strain relief and 100% continuity and isolation test. Cable length, conductor size and termination drawing remain subject to fit and voltage-drop approval.

## Power and speaker harnesses

Quote 3 and 105 of each assembly. Include conductor size, contact resistance, strain relief and keyed plug drawings. Test polarity, continuity, and isolation on each unit. Final lengths depend on the shell trial.

- From the fixed 5 V USB-A output to J32, include a fuse near the source and a DC master switch in the positive line. Target at most 65 mΩ round trip including fuse, switch and contacts. Confirm cold and warm resistance before selecting the fuse.
- From J33 to J8, use JST PH to Micro-Fit 3.0. Target at most 40 mΩ round trip. J33 moved 10 mm right. Keep complete loop inductance below 300 nH. Label the two PH plugs separately for input and output. Pin 1 is positive on J32, J33 and J8.
- From J9 to the rear speaker, use a separate floating twisted pair with JST PH at the board. Pin 1 is OUT− and pin 2 is OUT+. Keep this plug physically segregated from all power leads.

## Passive cooling samples

Quote [the mechanical kit](../cooling/README.md) separately with the cooling HOLD lines from [quantities.tsv](quantities.tsv). Include six samples of each spreader and extrusion type for the three pilot units as counted in the table, then 210 of each for 105 instruments. Include three pilot sets and 105 production sets of the interface, mounting and forming parts. Provide materials, thermal conductivity, minimum dielectric strength, pressure versus deflection, flatness, coating, working temperature and adhesive aging data. Confirm 20 µm finished via wall copper target and solder mask coverage. The [profiles](../cooling/sections.dxf) are for costing. Final tooling depends on measured case dimensions, actual gaps, mechanical isolation, thermal checks and pilot approval.
