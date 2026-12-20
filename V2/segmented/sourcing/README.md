# January 2027 purchase plan · 100 instruments

**Hold volume orders.** Get dated offers for the Hall sensors, Seed3 and battery first. Build a cable fixture before freezing lengths. January is the intended purchase month. No supplier has committed to a delivery date.

[Quantity sheet](quantities.tsv) · [Cable fit calculations](cable-fit.tsv) · [Request for quotes](rfq.md) · [First article tests](../bench.md)

## What to quote

The plan uses five separate flat strips, the deck and the remote Seed carrier. Budget **five spare sets** for production and **three independent pilots**. These are planning allowances. Reconcile yield, panel counts, feeder losses, minimum orders and broken reels with the assembler. The rightmost column in the sheet combines both lots if bought together.

| Item | Pilot | 100 builds | Production with spares |
|---|---:|---:|---:|
| Each PCB design, seven designs | 3 | 100 | 105 |
| Total bare boards | 21 | 700 | 735 |
| Hall sensors | 300 | 10,000 | 10,500 |
| Magnetic switch assemblies | 300 | 10,000 | 10,500 |
| Multiplexers | 60 | 2,000 | 2,100 |
| Row sockets | 30 | 1,000 | 1,050 |
| Row cables, five distinct routes | 15 | 500 | 525 |
| Seed modules and J31 harnesses, each | 3 | 100 | 105 |
| Pots | 36 | 1,200 | 1,260 |
| Encoder | 3 | 100 | 105 |

The [footprint audit](../parts.tsv) includes two A1 sites. Fit one module on the carrier. Retain the deck holes for the harness. Group passives by package **and** value. Key sites describe cap widths. Each instrument needs 95 singles and five 1.5U positions. The sheet excludes guide and wire holes and J11 logic pads.

## Buy samples before choosing lengths

The five row links use [Hirose FH12-12S-0.5SH(55)](https://www.hirose.com/product/p/CL0586-0704-0-55) bottom-contact sockets at both ends. Order **12 ways, 0.50 mm pitch, same-face exposed contacts**. The parts below are samples for the [existing geometry](../ribbons.tsv). Stock, prices and lead times throughout this plan are indexed listings reviewed in December 2026. Some pages were months old. Counts are neither live availability nor allocations. Prices are USD before freight, tax and assembly.

| Route | Between mouths | DigiKey sample | Indexed stock | Single / 100 each | Extra length at 3.5 mm insertion per end |
|---|---:|---|---:|---:|---:|
| R1 J21 | 11.536 mm | [Short flex quote](rfq.md) | — | open | 30 mm would leave +11.464 mm |
| R2 J22 | 23.530 mm | [GCT 30 mm](https://www.digikey.com/en/products/detail/gct/05-12-A-0030-A-4-06-4-G/26776019) | 370 | $1.99 / $1.04000 | −0.530 mm |
| R3 J23 | 44.304 mm | [GCT 50 mm](https://www.digikey.com/en/products/detail/gct/05-12-A-0050-A-4-06-4-G/26775533) | 475 | $2.01 / $1.05170 | −1.304 mm |
| R4 J24 | 65.658 mm | [GCT 76 mm](https://www.digikey.com/es/products/detail/gct/05-12-A-0076-A-4-06-4-G/26775692) | 487 | $2.04 / $1.06740 | +3.342 mm |
| R5 J25 | 86.633 mm | [GCT 101 mm](https://www.digikey.com/en/products/detail/gct/05-12-A-0101-A-4-06-4-G/26775906) | 466 | $2.06 / $1.08100 | +7.367 mm |

The sample part numbers are GCT 05-12-A-0030-A-4-06-4-G, 05-12-A-0050-A-4-06-4-G, 05-12-A-0076-A-4-06-4-G and 05-12-A-0101-A-4-06-4-G. [DigiKey sockets](https://www.digikey.com/en/products/detail/hirose-electric-co-ltd/FH12-12S-0-5SH-55/1110316) showed 21,889 at $2 each or $1.22843 at 1,000. Replenishment listings showed 16 weeks for sockets and 10 weeks for ribbons. One of each cable and ten sockets cost about **$28.10** at singles. If all four pass, the same subset costs **$1,652.44 for 100** or **$1,735.06 for 105** at the listed breaks. All three estimates exclude R1 flex and the separate Seed cable. This is a comparison budget only.

Length residual = cut length − curved path between mouths − both seated depths. A negative number means tension or incomplete insertion on this path. A positive number needs space for a safe bend. **3.5 mm is an illustrative insertion depth.** The [Hirose drawing, page 10](https://media.digikey.com/pdf/Data%20Sheets/Hirose%20PDFs/FH12_Rev2018.pdf#page=10) specifies exposed conductor length separately. The [GCT drawing](https://www.mouser.com/datasheet/2/837/GCT_10_25_2023_FFC_Cable_Drawing___July_2023-3359334.pdf#page=1) specifies a 30 mm minimum and a 5,000-piece factory minimum for gold. Distributor pieces and factory replenishment are different purchasing options.

1. Mock up all five [installed angles and seats](../seats.tsv) with real sockets. Measure insertion at each end and get the cable length tolerance. Check the shortest sample with maximum insertion and longest path, then the longest sample with minimum insertion and shortest path. The 6 mm backers can extend beyond the model's 2 mm straight tails. Keep bends off stiffeners.
2. R1 needs a purpose-sized flex unless a new route passes. The illustrative length before allowance is 18.536 mm. Send the same drawing for review to [JLCPCB](https://jlcpcb.com/help/article/fpc-gold-finger-stiffeners-ordering-guide) and [PCBWay](https://www.pcbway.com/flexible.aspx). Confirm minimum size and panel support. Moving J21 back 11–12 mm would put it over AM16 on the underside of the [deck](../controller/controller.kicad_pcb). A stock-only redesign would need placement and routing changes.
3. R2 and R3 may need longer flex. R4 and R5 need slack checks. Alternate same-face Molex samples for R2–R5 are [30](https://www.digikey.com/en/products/detail/molex/0151660117/3280999), [50.8](https://www.digikey.com/en/products/detail/molex/0150270119/21576898), [76.2](https://www.digikey.com/en/products/detail/molex/0151200121/21276933) and [101.6 mm](https://www.digikey.com/en/products/detail/molex/0151200123/22511940). Verify plating, dimensions, stiffness and life separately. Reject [0154661212](https://www.digikey.com/en/products/detail/molex/0154661212/17620635) because its contacts face opposite ways.
4. Require latch access, no pulling, no creases or twist, clearance from posts and sensors, and supplier-approved static radius throughout the 7 mm lanes with 6 mm available depth. Recheck the 5.52 mm R1 radius. Verify all 12 conductors **J1 pin n to deck pin 13 − n** and no shorts before power. Record drawing revision, actual lengths, sample lot and photographs. Re-test after closing the case.

## Supply risks and decisions

**Hall sensors first.** [TI DRV5053RAQDBZR](https://www.ti.com/product/DRV5053/part-details/DRV5053RAQDBZR) is active. [Mouser](https://www.mouser.com/en/ProductDetail/Texas-Instruments/DRV5053RAQDBZR?qs=U0ECReq1GB9ANEPyZDHIBg%3D%3D) showed 3,082 and [DigiKey](https://www.digikey.com/en/products/detail/texas-instruments/DRV5053RAQDBZR/5022224) showed 1,653 with a 20-week lead time. Even if both counts held, 4,735 covers only 47 instruments. The gaps are 5,265 for 100, 5,765 with spares and 6,065 including pilots. Quote 10,500 or four 3,000-piece reels through TI and authorized distributors now. At DigiKey's $0.40108 reel tier, four reels would cost $4,812.96 and cover both lots with 1,200 left. Do not count tape variants or regional listings twice. Avoid the [obsolete DBZT](https://www.digikey.com/en/products/detail/texas-instruments/DRV5053RAQDBZT/6571768).

Also quote [DRV5053RAQDBZRQ1](https://www.ti.com/product/DRV5053-Q1/part-details/DRV5053RAQDBZRQ1) for qualification. The [industrial](https://www.ti.com/lit/ds/symlink/drv5053.pdf#page=6) and [automotive](https://www.ti.com/lit/ds/symlink/drv5053-q1.pdf#page=6) RA versions share nominal −45 mV/mT sensitivity and DBZ package. Compare drawing, orientation, supply current, gain spread, offset, settling and thermal drift. Test full key travel and velocity on every row, adjacent keys, speaker and haptics under load. Keep pilot lots identifiable. No substitutions by distributor description.

**Battery fit and price.** The [Voltaic V50 listing](https://voltaicsystems.com/V50/) gives 118 × 82 × 24 mm, 368 g and $65.12 each at 100 ($6,512). Add cable exit, retention, ventilation and a charging-port opening to the fit study. This pack alone costs more than the Seed3. Verify capacity and revision, request availability and qualify the tray before ordering.

**Seed3 carrier.** Quote the [65 MB Seed3](https://daisy.audio/products/seed3), listed at $33.99 at 100 ($3,399). The December snapshot showed a possible late-January replenishment. Confirm allocation and revision directly. The deck A1 is a harness landing only. Verify the [module](https://docs.daisy.audio/hardware/Seed3/) height, codec and USB-C clearance before release.

| Other items to quote | Indexed inventory | Production need incl. spares | USD each at indicated quantity | Factory lead |
|---|---:|---:|---:|---:|
| [TI SN74LV4051APWR](https://www.digikey.com/en/products/detail/texas-instruments/SN74LV4051APWR/374748) | 72,186 | 2,100 | 0.18394 at 2,000 | 16 wk |
| [Traco TSR 1-2433](https://www.digikey.com/en/products/detail/traco-power/TSR-1-2433/9383776) | 9,534 | 105 | 5.63820 at 100 | 18 wk |
| [PAM8302AADCR](https://www.digikey.com/en/products/detail/diodes-incorporated/PAM8302AADCR/4033280) | 61,684 | 105 | 0.36590 at 100 | 24 wk |
| [Alps EC11E18244AU](https://www.mouser.com/en/c/passive-components/encoders/?series=EC11) | 810 | 105 | 2.82 at 100 | confirm |
| [Lite-On 6N138 candidate](https://www.digikey.com/en/products/detail/lite-on-inc/6N138/1969179) | 4,146 | 105 | 0.85920 at 100 | 24 wk |

**Open before release.** Select the switch and magnet, pot shaft, LED, jacks, passives including voltage ratings, amplifier load and exact mating harness parts. Price case, frame, carrier hardware, keycaps, knobs, 128 × 64 display, panel MIDI wiring, J32 fused pack supply, J9 wired 4 Ω speaker, J10 shunt and the optional haptic assembly. The [J31 breakout](../seed/README.md) uses 40 positions and 25 wired conductors. Omit 38 and 39. Include separate switched J32 input and J33 to J8 power harnesses. Include assembly, test fixture, programming, rework, packaging and freight. The tables are a partial cost screen.

Before committing in January, refresh inventory and prices against the exact manufacturing revisions. Require written, non-overlapping allocated quantities and delivery windows for all critical lines. If one line is short, split the run into complete kits or wait for an approved equivalent. Run the [bench plan](../bench.md) on the pilots including the [partial-power and heat checks](../README.md#power-heat-sound-and-feedback). Hold volume fabrication until the fit, electrical and test issues close.

## Reproduce

After the [parts and frame checks](../verify.md), run from V2/segmented. Regeneration updates quantities and geometry only. Refresh offers and review the tables above manually.

```sh
rustc --edition 2024 sourcing/plan.rs -o "$T/plan" && "$T/plan"
rustc --edition 2024 --test sourcing/plan.rs -o "$T/plan-tests" && "$T/plan-tests"
```

## Regulated carrier additions

The [power design](../power.md) uses the following parts. The [DigiKey listing for TPSM83101SIUR](https://www.digikey.com/en/products/detail/texas-instruments/TPSM83101SIUR/25318415) showed 3,457 in an indexed snapshot. Reconfirm directly before quoting January delivery. The [TPSM83100](https://www.mouser.com/en/ProductDetail/Texas-Instruments/TPSM83100SIUR?qs=17ckDYBRdembJwsYYPsw7Q%3D%3D) showed a backorder. It also lacks the chosen variant's active output discharge. Treat it as an engineering change.

| Seed carrier | Candidate | Pilot | Production incl. spares |
|---|---|---:|---:|
| U32 | [TI TPSM83101SIUR](https://www.ti.com/lit/ds/symlink/tpsm83100.pdf) | 3 | 105 |
| R31 | [Yageo RT0402BRD0793K1L](https://www.digikey.com/en/products/detail/yageo/RT0402BRD0793K1L/1069430) | 3 | 105 |
| R32 | [Yageo RT0402BRD0710KL](https://www.digikey.com/en/products/detail/yageo/RT0402BRD0710KL/1068998) | 3 | 105 |
| C33, C35 | [TDK C2012X5R1A226M125AE](https://www.digikey.com/en/products/detail/tdk/C2012X5R1A226M125AE/9991384) | 6 | 210 |
| C34, C36 | [Murata GRM21BR61A476ME15L](https://www.digikey.com/en/products/detail/murata-electronics/GRM21BR61A476ME15L/4905529) | 6 | 210 |
| C37 | [KYOCERA AVX KGM32LR51E476MU](https://www.digikey.com/en/products/detail/kyocera-avx/KGM32LR51E476MU/11231511) | 3 | 105 |

Confirm that the effective capacitors meet the bias, temperature and aging floor in the RFQ. The 47 µF 1210 count in quantities.tsv includes deck C303 in addition to C37. Review the pairs separately. Do not combine the 0402 divider parts with the pot or generic resistor orders. Verify the divider ratio over temperature. Allow for the 10 mm J33 move in each harness quotation.

## Closed case

The [cooling kit](../cooling/README.md) is included as seven separate HOLD lines in the quantity table. A pair of 190 × 95 spreaders and two external fin blocks are required for the full 40 °C prototype. Obtain pilot quotes before committing to custom extrusion tooling. Confirm case fit, material ratings, adhesive contact and thermal performance first. No supplier allocation or cost is assumed.
