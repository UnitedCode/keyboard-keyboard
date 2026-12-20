# AC307046 and ten selectively triggered actuators

**Engineering candidate. Hold fabrication and live-cell testing.** The supplied lower STEP clears the modeled parts. The guard, mounts and thermal contacts still require engineering. The [ten drivers](../controller/README.md) are routed on the control deck. All seven board outlines are unchanged.

[Case plan](../case/plan.svg) · [Full-load results](design.tsv) · [Startup](ramp.tsv) · [ARM playback](standalone.tsv) · [Fault playback](moving.tsv) · [Combined USB, DIN and AUX](usb_din_aux.tsv) · [Reproduce](../verify.md)

## Two actuators per row

[Placement](../case/plan.svg) · [Key assignment](../case/routes.tsv) · [ARM recording](../arm.txt) · [Timed loads and thermal tests](pulses.tsv)

![The ten actuator channels during nine simulated chords](timing.svg)

### Recorded results

Each ARM run produced 30 matching triggers for 90 musical notes. The first ten-note chord reached both sides of all five rows. The second chord used one motor. The [USB, DIN and AUX test](../usb-test/enumerate.rs) replayed these same strobes with a 12.90 mW audio peak and predicted 1.568 A at XH. The table below holds the speaker at the higher design load of 100 mW.

| Repeated load, 40 °C ambient | Active on average | Peak current | Mean heat | Pack | Air |
|---|---:|---:|---:|---:|---:|
| Five-motor control, 15 ms, weak cooling | 1.25 | 1.37 A | 4.39 W | 50.4 °C | 48.2 °C |
| Paired, 15 ms, normal cooling | 1.79 | 1.62 A | 4.56 W | 49.4 °C | 47.4 °C |
| Paired, 15 ms, weak cooling | 1.79 | 1.62 A | 4.56 W | 51.0 °C | 48.4 °C |
| Paired, 15 ms, blocked bottom | 1.79 | 1.62 A | 4.56 W | 55.6 °C | 50.8 °C |
| All ten retriggered every 24 ms, 15 ms drive, weak cooling | 6.25 | 1.62 A | 5.34 W | 54.0 °C | 49.6 °C |
| All ten retriggered every 24 ms, 20 ms drive, weak cooling | 8.33 | 1.62 A | 5.69 W | 55.3 °C | 50.2 °C |

The paired replay adds 0.17 W and 0.61 °C at the pack compared with one actuator per row in weak cooling. The blocked-bottom and extreme 20 ms cases exceed both project targets. Keep the underside clear. Require a measured pulse energy budget, enforced minimum spacing and independent thermal cutoff before releasing hardware. Peak current stays below the guard setting in play. Forcing all ten during the fastest startup ramp predicts 2.057 A, above its 1.98 A low corner. The modeled idle-driver boot peaks at 1.545 A. Keep both trigger banks inhibited through startup.

Each note starts the closer actuator **on its own row**. Two simultaneous keys on the same side share one click. A chord can trigger both sides of a row or all ten motors. A 24 ms per-actuator lockout prevents a second edge when a chord crosses scan boundaries. It also merges fast repeated strikes in the same zone. MIDI timing remains independent of that lockout. Keys 71–80 retain their control functions without musical haptics.

For the 90 musical keys, the mean distance along a row falls from 108.6 to 60.8 mm and the longest drops from 236.8 to 124.0 mm. Of these keys, 61 move closer to their motor. Some central keys are now farther away. The placement follows actual frame seats and flex paths. The [case solver](../case/check.rs) compares both X distances from each key center and regenerates a [lookup table](../firmware/src/zones.rs). Both motors on a row have equal Y and Z. A tie goes left. These distances describe geometry only.

### Tilted cradle

The [23° cradle](../case/README.md#battery-and-power) makes room for the 50 mm speaker at the stock grille. A pack hanging in air can exceed the 55 °C project ceiling. Target **≤15 K/W from pack skin to floor**, including both interfaces. The earlier table assumes roughly 13.2 K/W normally and 19.8 K/W with weak cooling. The wedge represents available volume only. Its actual thermal resistance is unknown.

The new sweep holds the speaker continuously at either the [12.90 mW USB replay peak](cradle-usb_din_aux.tsv) or the [100 mW design load](cradle-design.tsv). Both use weak cooling at 40 °C ambient and the assumed 15 ms pulse window. The extreme trial repeats all ten zones every 24 ms.

| Speaker load | Skin to floor | Repeated chords, pack °C | Extreme trial, pack °C |
|---|---|---:|---:|
| 12.90 mW | 15 K/W | 50.16 | 52.98 |
| 12.90 mW | No direct path | 56.01 | 60.67 |
| 100 mW | 15 K/W | 50.70 | 53.59 |
| 100 mW | No direct path | 56.88 | 61.66 |

Use an electrically insulating support with a smooth load-spreading face. For a first material screen, the maximum 22 mm thickness over 40 × 43 mm at an assumed 2 W/(m·K) gives about 6.4 K/W in a simple slab. Voids, lining, contact resistance, coverage and tolerances can dominate. Verify the complete path with an instrumented pack dummy, a known heat flow through the support and sensors on both faces. Require the temperature drop divided by through-path watts to meet the target without clamping. Repeat the closed-case soak and validate cutoff and clearances before live-cell testing. The black printed frame alone has no credited thermal performance.

### Timing and thermal assumptions

[The pulse model](../pulse.rs) repeats the nine captured groups every 252 ms, without the silent reset and tail. It uses the actual rising edges and sweeps 10, 15, 20, 30, 50 and 80 ms of equivalent drive. Time on each device is the union of its windows, including wraparound. The five-motor control combines the two sides with the same 24 ms lockout. Independent trials exercise a single key, alternating sides, opposite sides simultaneously, all ten zones at 10 Hz and the maximum firmware retrigger rate. Each trial holds the rest of the keyboard at full load including the 100 mW speaker, 50 mA accessory, display, processor and 100 sensors.

Use 150 mW per active driver including the motor, 3 mW per idle channel and 20 mA total selector current for ten channels. The idle allocation rounds up from 0.65 mA at 4.2 V using [TI’s quiescent current table](https://www.ti.com/lit/ds/symlink/drv2605l.pdf#page=7). The program integrates I²R loss separately for each combination of active devices. It solves equilibrium at 40 °C ambient, 3.50 V loaded XH and 4.80 V boost output. The hottest motor uses its individual duty factor. Treat the electrical peak as a load estimate averaged over the click. Measure faster startup, PWM and braking currents on the bench.

**The 15 ms drive window is an assumption.** J11 sends a microsecond-scale trigger. The driver's ROM effect determines actual energy and duration. [TI’s edge trigger mode](https://www.ti.com/lit/ds/symlink/drv2605l.pdf#page=18) can cancel an unfinished effect on a second edge. The wide-window cases screen heating and cannot establish repeated-click feel. Measure GO, motor voltage and integrated input energy under load. Extend the lockout or change the waveform if clicks cancel, overlap excessively or exceed the tested energy. Check supply noise and false notes with the rear speaker active.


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
   └── J40 on the deck → ten DRV2605L supplies → ten floating pairs → two LRAs per row
J3 → selector logic, I²C and OLED       J11 + ROW[2:0] + SEL0 → two 74HC238 decoders → IN/TRIG
```

Use the [Pololu #4012](https://www.pololu.com/product/4012), 15.2 × 15.2 × 5.6 mm, 5 V ±4%, typical efficiency 90–95%. Its enable pin cannot isolate the load. Switch upstream of both paths. Never connect the 1S feed to J32 or a driver output to ground. Keep all motor currents out of the Hall returns and flex cables. Use local decoupling, paired power and returns, star grounding, twisted motor leads, a keyed loom and a hardware inhibit during partial power. Confirm rail sequencing with USB connected.

The proposed guard uses a [TPS25947 family eFuse](https://www.ti.com/product/TPS25947) with reverse protection and controlled start. Target 2.20 A nominal, 1.98–2.42 A assuming ±10% **including** programming error. Verify resistor and temperature tolerances, short protection, slew, fast trip, initial inrush and fuse coordination. Require latched disconnect on either overtemperature or low battery. Set the falling threshold high enough to keep the loaded XH at or above 3.50 V including error, with no automatic rebound restart. Use independent pack and converter sensors. Set cutoff below the project limits after measuring gradients, sensor error and lag. Qualify on a simulator before connecting any pack. Guard part variant, shutdown circuit, fuse value, thermal contacts and packaging are still open.

## Continuous comparison loads

The [original continuous tests](../battery.rs) remain as controls. Five active drivers use the prior single-motor fixture and 10 mA selector. Ten continuous drivers use the paired fixture with 20 mA selector. Neither describes the timing of normal playing. For that use [the pulse table](pulses.tsv).

| 40 °C ambient, 3.50 V loaded, 4.80 V boost output | Input | Total heat | Air | Pack | Hottest IC estimate |
|---|---:|---:|---:|---:|---:|
| Five drivers on deck, weak cooling | 1.54 A | 5.66 W | 50.3 °C | 55.0 °C | 80.9 °C |
| Five on protected bus, normal | 1.37 A | 5.03 W | 48.0 °C | 50.8 °C | 78.5 °C |
| Five on protected bus, weak cooling | 1.37 A | 5.03 W | 49.2 °C | 52.7 °C | 79.7 °C |
| Ten continuous, weak cooling | 1.62 A | 5.98 W | 50.6 °C | 56.4 °C | 81.1 °C |
| Five, underside blocked | 1.37 A | 5.03 W | 51.7 °C | 57.8 °C | 82.7 °C |

Startup is a separate limit. The [ramp table](ramp.tsv) models ten idle drivers during boot and a fault control with all ten forced on during the ramp. The latter can exceed the 1.98 A minimum guard setting. Do not trigger during startup. Hardware inhibit, inrush, partial power, brownout and restart behavior need scope verification. The 3.30 V cases are out-of-range controls. The 4.20 V endpoint bounds the input range.

**Assumptions to verify.** The [DC calculation](../pack.rs) solves constant power at the guard output with 80 mΩ from XH to that output and the previous 85 mΩ post-boost harness limit. XH voltage includes cell sag. Internal heating uses a separate assumed 120 mΩ DC including PCM and pigtail. The datasheet does not guarantee this value. Measure voltage step and recovery across discharge at the plug. A 200 mΩ trial predicts 57.0 °C in weak cooling. Require measured limits through service life. No runtime guarantee.

The [closed network](../closed.rs) scales the pack patch, skin paths and perimeter to the drawing. It assumes one thermal path per installed motor of 125 K/W each to the row frame, driver losses at the deck and a boost/guard hotspot coupled to air at 100 K/W and to the base node at 65 K/W through an insulated spreader. That last path needs a physical test. With it removed the estimated hotspot exceeds 100 °C. Stagnant air, obstructed bottom, excess resistance and 45 °C ambient also fail at the low corner. Test the [bench gates](../bench.md#closed-case-qualification) before use. Project ceilings are air 50 °C, pack 55 °C, motor 70 °C and IC proxies 85 °C. Apply any lower vendor limits.

## Row feedback fixture

Use the [revised tab coordinates and localization test](../case/placement.md). Mount two wired [VG0825001U](https://www.vybronics.com/coin-vibration-motors/lra/v-g0825001u) actuators on separate removable tabs on each row support, Z axis approximately normal to the key face. Use thin damping interfaces to the shared frame. Avoid attaching anything to a moving key, Hall IC, PCB trace or flexible cable. The 8 × 2.55 mm actuator is rated 1.2 Vrms, 80 mA maximum at rated drive, 240 Hz. Published rise/fall times reach 50/80 ms at half amplitude. A short trigger cannot promise a crisp short physical response.

| Connection | Assignment |
|---|---|
| J3.1–4 | 3.3 V logic, GND, SDA, SCL. OLED upstream. Two [TCA9548A](https://www.ti.com/product/TCA9548A) switches, left at 0x70 and right at 0x71. U50 and U51 have strapped addresses and 10 kΩ RESET pull-ups. Check bus capacitance and pull-ups per segment at 400 kHz. |
| Ports 0–4 | One [DRV2605L](https://www.ti.com/lit/ds/symlink/drv2605l.pdf) at 0x5A per port. VDD from guarded J40, EN on deck 3.3 V. Qualify EN, power-off isolation and local bypass independently. |
| Deck A1 pads 5, 4, 3 | High impedance taps on ROW0, ROW1, ROW2 to A0, A1, A2 on both 3.3 V [74HC238](https://www.nexperia.com/product/74HC238D) decoders. Y0–Y4 on each side drive rows 1–5. Leave the other outputs open. |
| J11.1, J11.2 | Strobe to both active-high E3 inputs, common ground. Tie E2 low on both. Hold the strobe low through reset. |
| Deck A1 pad 8 | SEL0 to left active-low E1, inverted SEL0 to right active-low E1. SEL0 low selects left. Verify loading and setup/hold at the farthest driver. |

The optional `haptic` build selects each port separately, loads the [trial click profile](../firmware/src/clunk.rs), then disconnects all ports. A failed write inhibits trigger pulses. This is write acknowledgement only. On a current-limited fixture verify part IDs, status, rated voltage, clamp, resonance, overdrive and braking, then calibrate each mounted LRA before use. The profile is provisional. An address is held stable while J11 pulses between ADC scans. Coalesce notes on one side of one row for 24 ms. A chord across both sides can start both motors. Different rows operate independently. No I²C writes occur in the scan interrupt.

[Mechanical sensitivity](../case/response.tsv) compares the actual fitted pair against the prior single motor on five modeled 25-node rails with nine elastic seats per row. The [solver](../case/response.rs) sweeps assumed mass, bending stiffness, seat stiffness and inter-row coupling using unit harmonic force and viscous damping of 0.12 times nodal mass times angular frequency. At 240 Hz, using the nearer motor improved the 10th percentile of key response in 34 of 36 comparisons and narrowed the 10th-to-90th percentile spread in 32. Only three paired cases met a trial 6 dB spread. This is a single-key sensitivity study. Simultaneous vibration can interfere and the model cannot establish actual acceleration, isolation or feel.

**First physical test.** Try one adjustable row with its two neighbors, the real fasteners and keys. Log acceleration at both ends, center, adjacent rows and shell. Compare one center motor against two independently selectable positions, equal driver power, with isolated mounts and rigid mounts. Aim for ≤6 dB spread across the middle 80% of keys and ≥6 dB contrast over the adjacent row. Compare attack, ringing and double taps by ear and blind touch. Record all 100 Hall baselines with the motors present, then on, braking and off under chords with the speaker playing. The [combined magnetic budget](../case/field.tsv) assumes worst-aligned inverse-cube decay and leaves approximately 0.727 mT per motor at 10 mm at the tightest sensor before other errors. Reject any false notes, missed releases or calibration drift. Measure actual leakage and vibration-induced magnet travel before freezing the mounts.
