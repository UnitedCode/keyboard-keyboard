# AC307046 and five row actuators

**Engineering candidate. Hold fabrication and live-cell testing.** The supplied lower STEP clears the modeled parts. The guard, mounts, thermal contacts and haptic electronics below are proposed accessory assemblies. The seven KiCad boards keep their existing outlines and copper. The simulation exercises firmware and checks performance targets for the attached assemblies. It cannot certify them.

[Case plan](../case/plan.svg) · [Full-load results](design.tsv) · [Startup](ramp.tsv) · [ARM playback](standalone.tsv) · [Fault playback](moving.tsv) · [Combined USB, DIN and AUX](usb_din_aux.tsv) · [Reproduce](../verify.md)

## Part to request

Specify **PKCELL LP785060 AC307046, drawing 20230717**, assembled with protection, 24 AWG leads 70 ±5 mm and XHR-2P. Require confirmation of revision, lead orientation, connector polarity, discharge curves, resistance across temperature and age, swelling allowance, transport documents and matching external charger. [Manufacturer specification, pp. 3, 8 and 9](https://www.batterypkcell.com/uploads/LP785060-2500mAh-3.7V-AC307046-20230717.pdf). No current stock or January allocation confirmed. The [older 1500 mA version](https://cdn-shop.adafruit.com/product-files/328/LP785060+2500mAh+3.7V+20190510.pdf) lacks the same continuous rating. Reject unverified substitutions.

| Published parameter | Value |
|---|---|
| Pack envelope including PCM | 63 × 50.5 × 8 mm maximum |
| Nominal | 3.7 V, 2500 mAh, 9.25 Wh |
| Charge ceiling / discharge endpoint | 4.2 V / 3.0 V |
| Maximum continuous discharge | 2.5 A |
| Discharge / charge temperature | −20 to 60 °C / 0 to 45 °C |
| Emergency PCM detection | 2.4 ±0.1 V undervoltage, 4–9 A overcurrent |

The PCM trips well outside normal operating limits. Never use it as routine cutoff. Use a replaceable protected assembly, held clear of screws, sharp edges, heat sources and moving parts. Charge outside the instrument only with a supplier-approved charger. No USB charging path.

## Wiring proposal

```text
XH → fuse → DC master switch → current and thermal guard → protected 1S bus
   ├── Pololu U3V40F5 → regulated 5 V → J32 → U31 → Seed3 and U32 → J33 → J8
   └── five DRV2605L supplies → five floating output pairs → five row LRAs
J3 → selector logic, I²C and OLED       J11 + ROW[2:0] → 74HC238 → IN/TRIG
```

Use the [Pololu #4012](https://www.pololu.com/product/4012), 15.2 × 15.2 × 5.6 mm, 5 V ±4%, typical efficiency 90–95%. Its enable pin cannot isolate the load. Switch upstream of both paths. Never connect the 1S feed to J32 or a driver output to ground. Keep all motor currents out of the Hall returns and flex cables. Use local decoupling, paired power and returns, star grounding, twisted motor leads, a keyed loom and a hardware inhibit during partial power. Confirm rail sequencing with USB connected.

The proposed guard uses a [TPS25947 family eFuse](https://www.ti.com/product/TPS25947) with reverse protection and controlled start. Target 2.20 A nominal, 1.98–2.42 A assuming ±10% **including** programming error. Verify resistor and temperature tolerances, short protection, slew, fast trip, initial inrush and fuse coordination. Require latched disconnect on either overtemperature or low battery. Set the falling threshold high enough to keep the loaded XH at or above 3.50 V including error, with no automatic rebound restart. Use independent pack and converter sensors. Set cutoff below the project limits after measuring gradients, sensor error and lag. Qualify on a simulator before connecting any pack. Guard part variant, shutdown circuit, fuse value, thermal contacts and packaging are still open.

## Continuous full-load test

The [solver](../battery.rs) applies every load simultaneously through equilibrium. It includes 100 Hall sensors, Seed3, five active motors, 10 mA for selector logic, controls, display, a 50 mA accessory and a 100 mW speaker load. USB supplies zero watts. Each driver gets 150 mW including distribution and losses, with 96 mW allocated to its motor. The design ceiling is intentionally higher than the captured audio. The data tables also hold each measured software peak indefinitely. The [trace replay](../monitor.txt) separately applies 15 ms power windows at the observed row triggers. Timing windows are illustrative. The continuous test takes no duty-cycle or runtime credit.

| 40 °C ambient, 3.50 V loaded, 4.80 V boost output | Input | Total heat | Air | Pack | Hottest IC estimate |
|---|---:|---:|---:|---:|---:|
| Five drivers on deck, weak cooling | 1.54 A | 5.66 W | 50.3 °C | 55.0 °C | 80.9 °C |
| Five on protected bus, normal | 1.37 A | 5.03 W | 48.0 °C | 50.8 °C | 78.5 °C |
| Five on protected bus, weak cooling | 1.37 A | 5.03 W | 49.2 °C | 52.7 °C | 79.7 °C |
| Ten continuous, weak cooling | 1.62 A | 5.98 W | 50.6 °C | 56.4 °C | 81.1 °C |
| Five, underside blocked | 1.37 A | 5.03 W | 51.7 °C | 57.8 °C | 82.7 °C |

With the five-driver branch the low corner gave 4.610 V at Seed VIN and 5.042 V at J8. The fastest linear U32 ramp with 237.6 µF, full audio and all motors forced on reached 1.803 A at XH. Startup of the boost itself, downstream capacitance, instantaneous motor peaks and switching noise still need scope measurements. The 3.30 V cases are out-of-range controls. The 4.20 V endpoint bounds the input range.

**Assumptions to verify.** The [DC calculation](../pack.rs) solves constant power at the guard output with 80 mΩ from XH to that output and the previous 85 mΩ post-boost harness limit. XH voltage includes cell sag. Internal heating uses a separate assumed 120 mΩ DC including PCM and pigtail. The datasheet does not guarantee this value. Measure voltage step and recovery across discharge at the plug. A 200 mΩ trial predicts 57.0 °C in weak cooling. Require measured limits through service life. No runtime guarantee.

The [closed network](../closed.rs) scales the pack patch, skin paths and perimeter to the drawing. It assumes five motor paths of 125 K/W each to the row frame, driver losses at the deck and a boost/guard hotspot coupled to air at 100 K/W and to the base node at 65 K/W through an insulated spreader. That last path needs a physical test. With it removed the estimated hotspot exceeds 100 °C. Stagnant air, obstructed bottom, excess resistance and 45 °C ambient also fail at the low corner. Test the [bench gates](../bench.md#closed-case-qualification) before use. Project ceilings are air 50 °C, pack 55 °C, motor 70 °C and IC proxies 85 °C. Apply any lower vendor limits.

## Row feedback fixture

Mount one wired [VG0825001U](https://www.vybronics.com/coin-vibration-motors/lra/v-g0825001u) on a removable stiff tab on each row support, Z axis approximately normal to the key face. Use thin damping interfaces to the shared frame. Avoid attaching anything to a moving key, Hall IC, PCB trace or flexible cable. The 8 × 2.55 mm actuator is rated 1.2 Vrms, 80 mA maximum at rated drive, 240 Hz. Published rise/fall times reach 50/80 ms at half amplitude. A short trigger cannot promise a crisp short physical response.

| Connection | Assignment |
|---|---|
| J3.1–4 | 3.3 V logic, GND, SDA, SCL. OLED upstream, [TCA9548A](https://www.ti.com/product/TCA9548A) at 0x70. Strap address low, pull RESET high. Check total capacitance and pull-ups on each side at 400 kHz. |
| Ports 0–4 | One [DRV2605L](https://www.ti.com/lit/ds/symlink/drv2605l.pdf) at 0x5A per port. VDD from protected 1S. Qualify EN, power-off isolation and local bypass independently. |
| Deck A1 pads 5, 4, 3 | High impedance taps on ROW0, ROW1, ROW2 to A0, A1, A2 of a 3.3 V [74HC238](https://www.nexperia.com/product/74HC238D). Check edge loading against actual mux timing. |
| J11.1, J11.2 | Active-high enable E3 and ground. Tie both low-active enables low. Y0–Y4 drive separate rising-edge triggers, leave unused outputs open. |

The optional `haptic` build selects each port separately, loads the [trial click profile](../firmware/src/clunk.rs), then disconnects all ports. A failed write inhibits trigger pulses. This is write acknowledgement only. On a current-limited fixture verify part IDs, status, rated voltage, clamp, resonance, overdrive and braking, then calibrate each mounted LRA before use. The profile is provisional. An address is held stable while J11 pulses between ADC scans. Coalesce notes on one row for 24 ms. A chord spanning several rows can start all five independently. No I²C writes occur in the scan interrupt.

[Mechanical sensitivity](../case/response.tsv) uses five 25-node rails with nine elastic seats per row. It sweeps assumed mass, bending stiffness, seat stiffness and inter-row coupling. The [solver](../case/response.rs) uses unit harmonic force, equal lumped masses and viscous damping of 0.12 times nodal mass times angular frequency. At 240 Hz a second selectable drive position per row improved the weakest tenth of key responses in 34 of 36 comparisons and narrowed the 10th-to-90th percentile spread in 29. None of the single-motor cases and only five paired cases met a trial 6 dB spread. The alternate fixture drives the nearer quarter point alone. These numbers express sensitivity to support design. They cannot establish acceleration in a real keycap, isolation, perceived strength or preference. Ten continuous loads fail the thermal screen. No second set of drivers is fitted.

**First physical test.** Try one adjustable row with its two neighbors, the real fasteners and keys. Log acceleration at both ends, center, adjacent rows and shell. Compare one center motor against two selectable quarter points, equal driver power, with isolated mounts and rigid mounts. Aim for ≤6 dB spread across the middle 80% of keys and ≥6 dB contrast over the adjacent row. Compare attack, ringing and double taps by ear and blind touch. Record all 100 Hall baselines with the motors present, then on, braking and off under chords with the speaker playing. The [combined magnetic budget](../case/field.tsv) assumes worst-aligned inverse-cube decay and leaves approximately 0.528 mT per motor at 10 mm at the tightest sensor before other errors. Reject any false notes, missed releases or calibration drift. Measure actual leakage and vibration-induced magnet travel before freezing the mounts.
