# V2 power delivery

[Carrier PCB](seed/seed.kicad_pcb) · [Schematic](seed/seed.kicad_sch) · [Wiring](wiring.svg) · [Reproduce](verify.md) · [Bench checks](bench.md)

The speaker, sensor rows, display and haptics now have their own regulated supply from **U32 on the Seed3 carrier**. With the previous direct feed, losses in the protection path and harness left 52 mV above the [TSR 1-2433 minimum input of 4.75 V](https://www.tracopower.com/model/tsr-1-2433). The new design targets at least 250 mV at steady load and 150 mV through a fast load step. These are project targets.

## Electrical changes

- The switched, fused 5 V pack still enters at J32. [U31](https://www.ti.com/lit/ds/symlink/lm66100.pdf) protects against reversed input. Its protected VIN feeds the Seed3 and the input of U32. There is no short-circuit limit in U31. Keep the source and wiring protected.
- U32 is a [TPSM83101SIUR](https://www.ti.com/lit/ds/symlink/tpsm83100.pdf), a buck-boost converter with the inductor inside. It can raise or lower the deck voltage as the input varies. EN follows VIN and MODE is grounded for power saving. A 93.1 kΩ upper resistor and 10 kΩ lower resistor set **5.155 V nominal** at J33. The deck retains its local VIN label at J8. Do not join the two VIN nets through J31 pin 39. That would bypass the converter. Leave 38 insulated too.
- The [SIU land pattern](seed/KK3.pretty/SIU0008A.kicad_mod) uses eight 0.53 × 0.26 mm lands on 0.60 mm pitch and 1.20 mm row spacing per TI page 22. The layout follows the pin orientation of the [example on page 17](https://www.ti.com/lit/ds/symlink/tpsm83100.pdf#page=17). C33 and C35 sit by the input. C34 and C36 sit by the output and C37 adds bulk. Check assembly tolerances, first-pin orientation and paste inspection before the pilot.
- J33 shifted 10 mm to the right to clear the converter. Use a short, restrained PH to Micro-Fit harness. Keep power wiring away from analog returns, Hall magnets and audio. J32, J33 and speaker J9 have mechanically compatible two-pin housings. Prevent cross-mating with captive routing, separate labels and a continuity fixture. No change to the shell outline, row lands or screw pattern.

## Where the extra headroom comes from

For the current build use the [closed-case thermal network](cooling/README.md). The 3, 5 and 10 K/W cases below preserve the earlier single-temperature enclosure comparison and electrical budget. They omit the new heat paths to the shell.

The [DC solver](power.rs) solves both constant-power branches including cable loss, U31 resistance, carrier copper and U32 conversion loss. It checks source watts against delivered watts plus losses. [The sweep](power.tsv) covers eight source and loss conditions, five loads, three ambients and three enclosure thermal resistances. Off-design rows deliberately expose failures. The model does not promise a regulated output after overload.

| Load at 25 °C, 3 K/W | Pack | Current | Seed3 VIN | Deck J8 | J8 margin | Case air | Estimated runtime |
|---|---:|---:|---:|---:|---:|---:|---:|
| Playing, intermittent clicks | 5 V | 0.496 A | 4.919 V | 5.140 V | 390 mV | 33.3 °C | 14.5 h |
| Stress, intermittent clicks | 5 V | 0.896 A | 4.767 V | 5.128 V | 378 mV | 41.4 °C | 7.3 h |
| Full load with accessory | 5 V | 1.088 A | 4.717 V | 5.119 V | 369 mV | 44.9 °C | 6.0 h |
| Full load, low pack and low setpoint | 4.75 V | 1.153 A | 4.450 V | 5.023 V | 273 mV | 45.0 °C | 6.0 h |
| Full load, high pack and high setpoint | 5.25 V | 1.030 A | 4.982 V | 5.214 V | 464 mV | 44.8 °C | 6.1 h |

The low corner assumes up to 85 mΩ for leads, fuse and switch, 135 mΩ for U31, 40 mΩ for common copper and 60 mΩ total from the regulator to U4, including both conductors, contacts and board traces. The divider uses TI's 495–505 mV reference, independent ±0.25% resistor budgets including drift and an additional ±20 mV regulation allowance. Verify these limits, including ground offset, at U4 pins 1 and 2. A 1.25 A operating ceiling leaves 250 mA under U31's 1.5 A rating. This is a design check, not electronic current limiting.

The full-load case budgets 360 mA for [100 Hall sensors](https://www.ti.com/lit/ds/symlink/drv5053.pdf#page=5), 135 mA for the display and other peripherals, 5 mA for multiplexers, about 2.1 mA for pull-ups, 150 mA continuous haptic draw and 50 mA of optional 3.3 V load. That totals 702 mA on U4. It also includes a 400 mA equivalent Seed3 load at 3.3 V, 100 mW into the rear monitor, amplifier losses and 50 mW for other deck loads. The USB host contributes zero watts. The extra 50 mA is a reserve, pending measurements of any headphone stage. No charging or 2 W speaker drive is included. The speaker limit depends on the firmware and actual amplifier gain.

**Original thermal estimate and runtime.** U32 dissipates about 0.35 W in the low full-load case at 90% efficiency. Using 100 K/W from the TI standard test board gives a junction estimate of 79.9 °C. The estimate for U31 is 79.5 °C. The model uses 94% typical and 90% stress efficiency for U32, 90% and 80% for the logic converters, 80% for the speaker amplifier, and 90% and 82% pack conversion. Runtime assumes 85% of 47 Wh before pack conversion. The prior playing estimate was 15.2 hours. The additional regulation reduces it to 14.5 hours.

At 85% U32 efficiency, full load fails the 85 °C project screen. At 5 K/W enclosure resistance, low-pack full load reaches 58.4 °C internal air. At 40 °C ambient the 3 K/W enclosure also fails. Keep the pack well away from the converters. Target 3 K/W or better in a room-temperature shell and verify the hottest spot of the pack under sustained load. No continuous hot-environment rating is claimed.

## Startup

The [18 ramp cases](ramp.tsv) use a 4.75 V source, high output setpoint and [TI's 6.42–8.68 ms ramp times](https://www.ti.com/lit/ds/symlink/tpsm83100.pdf#page=5). For a linear ramp, capacitor current equals capacitance times the output voltage change divided by ramp time. The calculation places both capacitor banks at the end of the cable and adds their peak charging power to the running load. The upper bound on capacitance here is nominal plus 20%.

With no audio or haptic pulse, the largest predicted current through U31 is **1.228 A**. Forcing full output during the fastest ramp gives **1.435 A**, only 65 mA below the [1.5 A continuous rating](https://www.ti.com/lit/ds/symlink/lm66100.pdf). Keep haptics and audio silent through startup. The replay checks for silent audio and no trigger through 10.18 ms after simulated reset. Confirm this again on brownout and restart. This estimate excludes the initial J32 surge, downstream regulator startup, nonlinear ramp shape and internal Seed3 capacitance.

The selected TPSM83101 has [FAST_RAMP enabled](https://www.ti.com/lit/ds/symlink/tpsm83100.pdf#page=7). It can charge faster than the reference early in startup, so the linear figures cannot bound the actual surge. Capture the current at J32 from first contact through rail settling. If inrush is excessive, qualify the slower [TPSM83101LSIUR](https://www.ti.com/product/TPSM83101L/part-details/TPSM83101LSIUR) and repeat sequencing tests before changing the BOM. [DigiKey](https://www.digikey.com/en/products/detail/texas-instruments/TPSM83101LSIUR/29716445) showed no stock in the indexed listing.

## Fast load changes

[ngspice results](transient.tsv) · [Circuit generation](transient.rs)

The model steps deck current between 0.30 and 0.70 A in 2 µs. The upper step exceeds the predicted 0.619 A full-load draw from U32. The converter current follows after a specified lag. The capacitors carry the difference. The model includes harness inductance, resistance and capacitor ESR. It gives the converter no credit for restoring the charge during the remaining 65 µs run. It does not simulate the internal control loop, switch ripple or current limiting.

- All 12 required cases passed at 2, 5 and 10 µs tracking lag with 100 nH / 30 mΩ and 300 nH / 60 mΩ paths. The lowest J8 voltage was **4.9535 V**. The highest was **5.3077 V**. The local output reached 5.3133 V. Check the 5.5 V upper ceiling against the actual [PAM8302A](https://www.electrokit.com/upload/quick/61/a0/bc30_PAM8302AADCR.pdf#page=3) and every other installed part.
- Require at least **40 µF effective** across C34, C36 and C37 and **20 µF effective** across C303 and C314 after bias, tolerance, aging and temperature. Require at least 10 µF effective across C33 and C35. Check the load presented during startup. Nominal output capacitance including the deck is 198 µF. TI specifies 330 µF maximum effective capacitance.
- The remaining 48 cases explore longer wiring, slower response and reduced capacitance. At 16 µF local and 8 µF remote, a 20 µs lag can take the deck below 4.75 V. A 40 µs delay can exceed the maximum even with the target capacitors. Measure both load application and removal before installing the deck. The assumed response is a qualification requirement.

## Signal and instrument tests

![Simulated deck voltage versus the original direct feed and speaker power over the fault trial](replay.svg)

| Trial | Direct at 5 V | Regulated at 5 V | Low pack with accessory |
|---|---:|---:|---:|
| Standalone ARM capture | 4.8021 V | 5.1213 V | 5.0237 V |
| Moving keys, AUX and DIN with fault | 4.8011 V | 5.1211 V | 5.0234 V |
| USB software bus with DIN, AUX and all nine chord groups | — | — | 5.0235 V |

Both ARM runs first sampled the ADC at 105.16 ms and triggered the first haptic pulse near 199 ms. The USB bench used sustained haptic and accessory loads and peaked at 87.59 mW speaker power over a 48-frame window.

The orange and green curves use the same recorded performance and 5 V input. The blue curve adds 50 mA of accessory load and uses a 4.75 V source with the low feedback setpoint. The colored intervals represent nine 15 ms load pulses. The curves show the steady operating point for each audio window, assuming the supply has already settled. Use the separate ramp and step tests for faster behavior.

[Row voltage estimates](row-power.tsv) use actual sensor counts and routed flex lengths with 20 mm added for terminations and slack. The calculation assumes 0.25 mm × 35 µm conductors, hot copper resistivity 0.022 Ω mm²/m, 50 mΩ per termination, two parallel supplies and four returns. It reserves 2% low U4 output, 25 mV ripple, 25 mV deck loss and 40 mΩ row loss. Row 5 reaches 3.162 V minimum with a 7.77 mV return offset. Confirm flex gauge, reference shifts and noise at the farthest sensors with the converter switching.

[Normal and fault simulations](monitor.txt) replay the captured stereo output and J11 edges from both ARM runs against the old and new supplies. The low-pack comparison also includes the accessory reserve. The [USB bench](usb-test/enumerate.rs) uses a software bus to combine the timestamped keyboard events with simultaneous USB and DIN input, stereo AUX, sustained haptic load and accessory draw. See [reproduction steps](verify.md). The virtual Seed has no USB peripheral model. The power replay is one-way. It does not feed supply noise back into the CPU or emulate the real codec, limiter, cell pack, firmware reset thresholds or actuator.

**Hold fabrication.** Follow the [first article checks](bench.md). Verify the 5 V source stays within the design window, all rails remain in range through startup and unplug, U32 meets the response and efficiency targets, and no GPIO powers an unpowered domain. USB attached while the deck is off remains a separate backfeed risk.
