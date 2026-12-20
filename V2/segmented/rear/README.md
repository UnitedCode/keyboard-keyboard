# Rear power and audio · V2

**[Revised copper, heat paths and eddy-current analysis](qualification.md)** covers all four earlier thermal failures. The proposed thermal links require a physical fit check.

**Engineering prototype. Hold fabrication and live-cell testing.** [KiCad project](rear.kicad_pro) · [Schematic](rear.kicad_sch) · [Layout](rear.kicad_pcb) · [Component and pin table](parts.tsv) · [Native assembly](../case/solidcraft.md) · [Reproduce checks](../verify.md)

Facing the **back** of the instrument, read left to right.

| Port | Connection |
|---|---|
| LINE OUT | J65, stereo 3.5 mm TRS. J67 to deck J2 |
| LINE IN | J64, stereo 3.5 mm TRS. J66 to deck J1 |
| POWER | SW60 enables the protected instrument supply. Charging can continue while off |
| CHARGE | J60 USB-C, regulated 5 V source advertising 3 A over CC. No data or PD |
| MIDI OUT | Wired 180° DIN-5 to deck J5 |
| MIDI IN | Wired 180° DIN-5 to deck J4, optically isolated |
| USB MIDI | Existing Seed3 USB-C, MIDI 1.0 and UMP firmware option |

MIDI sockets mount in a separate panel to clear the battery and Seed carrier. DIN carries legacy serial MIDI. Keep deck J1, J2, J4 and J5 unpopulated. Use their pads for strain-relieved tails. J66 and J67 pads 1, 2, 3 go to tip, ring 1, sleeve respectively. Use screened pairs for left and right. J9 retains the floating two-wire 8 Ω speaker at the factory grille. Keep motor, power and speaker pairs away from the audio and Hall runs.

Use the embossed DIN contact numbers. On IN wire 4 → J4.2, 5 → J4.4. Leave 2 isolated. On OUT wire 4 → J5.2, 5 → J5.4, 2 → J5.3. Leave 1 and 3 open on both. Confirm with continuity and a current-loop tester before connecting another instrument.

## Supply paths

```text
                      ┌→ U60 charger → BAT ↔ F60 ↔ J61 protected 1S pack
J60 5 V ──────────────┤                 │
                      └→ U64 VIN1      └→ U64 VIN2
                          ↓ SYS
                SW60 + J68 → U63 eFuse → RUN ┬→ J62 → S13V20F5 → Seed J32
                                              └→ J63 → deck J40 → ten drivers
Seed J33 → deck J8 → deck logic, audio, OLED and five strips
```

J61 board pads 1/2/3 are pack positive, NTC and return. Adapt to a keyed PHR-3 mate according to the **delivered** [Enepower 22E drawing and meter checks](https://www.master-instruments.com.au/file/63858/1/Enepower-LIPB-103450-1S1P-22E.pdf). J62/J63 use 1 positive, 2 return. Connect the [Pololu S13V20F5 #4085](https://www.pololu.com/product/4085) with a common return. Only its regulated 5 V goes to J32. Never join J32 and J40. The Seed USB port can keep the processor awake after SW60 opens. Prove reverse current and power sequencing before attaching both USB cables on hardware.

- R68/R69 provide 5.1 kΩ Rd. [U61](https://www.ti.com/lit/ds/symlink/tlv7044.pdf) and D62 compare either CC against 1.225 V and check VBUS against nominal 4.655–5.096 V limits. Use a regulated 5 V / 3 A C-to-C source. A weak advertisement or out-of-window voltage selects battery operation and inhibits charging. A usable pack is then required. Verify threshold tolerances, insertion races, cable losses, VBUS transients and Type-C inrush. This circuit has no high-voltage negotiation.
- [U64 TPS2116](https://www.ti.com/lit/ds/symlink/tps2116.pdf) feeds the load directly from qualified USB during charging. Its open-drain ST vetoes Q60 when VIN1 is inactive. [U60 BQ24074](https://www.ti.com/lit/ds/symlink/bq24074.pdf) sees only the charging branch. OUT ends at C62. R61 sets about 282 mA fast charge and 28 mA precharge, R60 about 535 mA input limit on this branch. D60 indicates charger input status and D61 charging. Validate the 71.5 kΩ timer, termination, recharge and maximum regulation tolerance against the pack maker’s limits before approving this combination.
- U62 monitors the pack’s 10 kΩ B3435 thermistor. The nominal charge window is about 9–35 °C, inside the specified 0–40 °C range. A wider window inhibits the load near 52 °C or for open and short faults. TH60 monitors the PCB separately at TS. J68 needs a qualified normally closed converter thermal switch. **Leave open until selected and tested.** Verify F60 and its interrupt rating, harness protection, fault cutoff and thermistor contact independently.
- [U63 TPS259530](https://www.ti.com/lit/ds/symlink/tps2595.pdf) targets about 1.78 A. Specify 0.1% R82/R83. Nominal enable and falling thresholds are 3.55 and 3.26 V at SYS. These thresholds protect against dropouts. The validated model range for full performance begins at 3.80 V loaded at the pack plug. Demonstrate a safe derating or earlier shutdown below it. Check the [DRV2605L supply limit](https://www.ti.com/lit/ds/symlink/drv2605l.pdf) at J40 including overshoot and recalibrate haptics across the new voltage range.

## What ran

The [pin check](harness.rs) uses eight KiCad netlists. It compares 198 rear contacts, checks the signal paths and rejects crossed audio and reversed DIN pairs. The [pad audit](../pads.tsv) covers 728 footprints and 2,337 pads including alternate sites. [KiCad](../kicad.tsv) reported zero electrical or layout errors, opens or parity errors. The other seven projects retain 117 footprint warnings and one symbol warning. Rear symbols use passive pins, so ERC alone cannot establish circuit behavior.

The ARM runs exercised calibration, motion, field stress, reduced field and shielding. Normal playback logged 83,271 ADC reads, 34,018 audio frames and 30 triggers across all ten zones. The USB host suite combined 90 musical keys, DIN, USB, AUX and accessory load. [Shield limitations](../shield/README.md) still apply. A near-threshold partial press can produce a false note. Leave haptics optional pending a row prototype.

The [supply and thermal model](charge.rs) consumes the ARM timing and mixed-audio test log. It solves a constant-power load and steady thermal network at each operating point. It assumes 90% conversion, 4.85 V regulated output under load, a 10 K/W floor contact, 50 mA accessory and a 3.80 V pack terminal unless varied. The 100 mW speaker case uses the instrument limit. Maximum rate pulses all ten motors for 15 ms every 24 ms. It is a stress test.

| [Selected trials](play.tsv) at 5 V | Peak input | Charge | Pack | Hottest modeled IC |
|---|---:|---:|---:|---:|
| USB + DIN + AUX, 25 °C | 1.396 A | 282 mA | 29.8 °C | 48.5 °C |
| ARM chords, 100 mW, 25 °C | 1.428 A | 282 mA | 30.0 °C | 49.9 °C |
| Maximum rate, 100 mW, 25 °C | 1.428 A | 282 mA | 30.7 °C | 50.9 °C |
| Maximum rate, 40 °C | 1.147 A | inhibited | 45.2 °C | 65.1 °C |

The combined stress case uses 5.08 V input, 3.10 V pack, high charge-current tolerance, 85% conversion and 70 K/W charger thermal resistance at 25 °C ambient. At maximum rate the first 2.49 kΩ R61 design reached 93.2 °C at U60. The fitted 3.16 kΩ value brought that estimate to 79.2 °C. This trades charging speed for heat margin. Specify 0.1% R62. The [timer range](https://www.ti.com/lit/ds/symlink/bq24074.pdf#page=13) gives about 7.14–11.93 hours. A nominal 2.35 Ah pack from empty would need at least 8.35 hours at 282 mA before accounting for taper. Early timer expiry is possible. Verify full-cycle behavior without disabling the safety timer.

The 81 trials include 42 simultaneous play and charge cases, 18 USB play-only cases, 15 battery cases, three supply failures at high path resistance and 3.80 V, and three thermal holds when all thermal links are removed. Charging is a constant-current or precharge estimate. The model does not predict the CV taper, cell aging, switching noise, charger loop stability or actual closed-case temperatures.

[Hot plugging](handoff.tsv) is a separate constant-power capacitor discharge calculation. At full load, the first 69 µF design dropped to 3.475 V against nominal 3.531 V after 8 µs. Revised C69/C71 are each 100 µF nominal. Require at least 120 µF combined effective after DC bias, temperature, age and tolerance. At 8 µs the revised model predicts 3.516 V against 3.468 V. At 80 µF it fails. Scope both directions with a cell simulator, real cables, contact bounce and maximum load. Measure SYS, RUN, J32, J40, charge current, inrush, audio continuity and resets. Use power before playing until hot plugging is proven.

## Release gates

1. Refill copper in KiCad and rerun DRC. The four-layer 1.2 mm layout has saved ground fill, up to 1.10 mm trunks and narrower escape segments. Check high-current necks, return paths, via-in-pad filling and capping, thermal vias, pad stacks, regulator stability, USB ESD and fault containment with the fabricator and an electrical reviewer. The local PJ320E footprint adapts the [KiCad library](https://gitlab.com/kicad/libraries/kicad-footprints) with shorter silkscreen and the project jack model.
2. Fit the actual panel sockets, cables, strain relief, switch, converter and fasteners in a sacrificial case. Confirm plug insertion and the top shell. The editable [SolidCraft cuts](openings.json) modify a copy of the supplied lower housing. Keep the original intact.
3. Use a current-limited supply and bidirectional cell simulator before any battery. Sweep NTC open, short, cold and hot, both CC orientations, lost VBUS, load faults and a complete charge cycle. Verify thermals in the closed case, including loss of contact with the floor. No physical or production approval is implied.
