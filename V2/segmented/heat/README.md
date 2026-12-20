# Heat in the original case envelope

**Comparison baseline.** This page retains the earlier integrated 5 V supply and single actuator. Use the [AC307046 and ten-zone analysis](../battery/README.md) for the current input candidate.

[Full load sweep](sweep.tsv) · [Six-hour step response](soak.tsv) · [Audio replays](replay.tsv) · [Lower shell](../case/README.md) · [Bench procedure](../bench.md#closed-case-qualification)

**Conditional simulation result.** No external fins, metal base, vents or taller feet. At 40 °C ambient and 4.75 V input, all loads together draw 0.889 A from the pack output. At 90% net pack efficiency the instrument dissipates 4.694 W including conversion inside the pack. The weaker cooling trial leaves only **0.66 °C** to the 55 °C project pack limit. Actual component limits take precedence. Require measured margin before release.

| Same electrical demand except sensor bank and pack conversion | Heat | Air | Estimated core | Hottest IC proxy |
|---|---:|---:|---:|---:|
| Previous sensors, 82% pack | 6.681 W | 50.3 °C | 67.0 °C | 85.1 °C |
| XL40L, 82% pack | 5.152 W | 48.1 °C | 60.6 °C | 78.6 °C |
| XL40L, 90% pack | 4.694 W | 47.6 °C | 52.5 °C | 78.1 °C |
| XL40L, 90% pack, weaker cooling | 4.694 W | 48.7 °C | 54.3 °C | 79.2 °C |
| XL40L, 92% pack, weaker cooling | 4.592 W | 48.5 °C | 52.4 °C | 79.1 °C |

All comparisons use the same hypothetical slim enclosure and thermal paths. Sensor replacement alone saves 1.529 W at the old efficiency. Requiring 90% saves another 0.458 W. Neither the exact pack nor its efficiency has been verified. Request a protected, regulated 5 V 2 A module qualified for operation in a 50 °C cavity with no charging. Target **92% end-to-end** near 4.2 W through discharge, count internal resistance and converter losses, and reject anything below 90% or outside supplier temperature limits. Measure the hottest cell and converter separately. The assumed energy capacity does not determine steady temperatures.

## Sensor and audio changes

The [XL40L datasheet](https://www.xlsemi.com/datasheet/XL40-EN.pdf) gives 0.7 mA typical and 1 mA maximum at 25 °C and 3.3 V. Budget 1.2 mA per sensor hot pending qualification. Each SOT-23 site has VDD on 1, OUT on 2 and GND on 3. Use 100 nF bypass and the optional 51 pF load. Check the new part against the actual footprint and magnet. A press must decrease voltage. Verify the field direction on the assembled underside relative to the marked face. The modeled 17.46 mT change gives 360 mV nominal. The sensor test also uses both sensitivity limits with ±5% field variation, plus 16 mV pickup. The datasheet 2 µs typical to 90% is insufficient to certify the real mux and ADC load. Test temperature, noise, settling and each magnet at full travel.

V2 firmware uses 90 and 150 counts for the two thresholds, 64 for release and 20 for baseline drift. Idle waits for interrupts. The [simulation](../arm.txt) checks continued audio, scanning and MIDI. It awards no power savings for sleep. The [full-load budget](../power.md) retains 400 mA equivalent Seed demand, 150 mA haptic load, display and peripheral reserve, accessory and 100 mW speaker power simultaneously.

The old R9/R10 pair gave a 101.81 mW peak window during the moving-key replay. Two 560 kΩ resistors now feed the [PAM8302A summing stage](https://www.electrokit.com/upload/quick/61/a0/bc30_PAM8302AADCR.pdf#page=7). The resulting rear monitor is about 6 dB quieter. The line outputs are unaffected. The [replay](../monitor.txt) peaks at 23.74 mW on the same audio. The synthetic maximum polarity reversal also stays below 100 mW with ideal gain, 1 Vrms full scale and a resistive 4 Ω load. Measure actual sensitivity, impedance, differential power and transients.

## Model limits

The [14-node solver](../closed.rs) conserves energy at equilibrium and through six-second implicit integration steps. It uses a 447 × 170 effective footprint, 26 side height, assumed 2.5 mm lid and 8 mm floor from the replacement base. Wall conductivity is 0.18 W/(m·K). External coefficients are 9 and 7 W/(m²·K) above and below. A separate 105 × 50 patch below the pack includes a lateral spreading path. Cell-to-skin and skin-to-floor budgets are 3 and 8 K/W. Weak cooling reduces external exchange by 25% and raises the latter to 12 K/W. All thermal masses, exchange coefficients, hotspot resistances and interfaces need calibration.

The gates are air below 50 °C, core below 55 °C, IC proxies below 85 °C and haptic below 70 °C. A blocked base and halved internal air coupling each fail at 40 °C. The steady and six-hour runs presume continuous supply even if a small pack would empty sooner. They are engineering screens. Verify the closed enclosure with instrumentation, independent protection and an inert pack simulator first.
