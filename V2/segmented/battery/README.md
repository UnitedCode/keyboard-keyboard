# Flat Enepower 22E pack and ten selectively triggered actuators

**Earlier battery-only trials.** For the eight-board revision use the [rear power path and charger](../rear/README.md), [current thermal results](../rear/play.tsv) and [SolidCraft placement](../case/solidcraft.md). They supersede the converter, external charging and J40 wiring assumptions below.

**Engineering candidate. Hold fabrication and live-cell testing.** The supplied lower STEP clears the modeled parts. The guard, mounts and thermal contacts still require engineering. The [ten drivers](../controller/README.md) are routed on the control deck. All seven board outlines are unchanged.

[Case plan](../case/plan.svg) · [Full-load results](design.tsv) · [Startup](ramp.tsv) · [ARM playback](standalone.tsv) · [Fault playback](moving.tsv) · [Combined USB, DIN and AUX](usb_din_aux.tsv) · [Reproduce](../verify.md)

## Two actuators per row

[Placement](../case/plan.svg) · [Key assignment](../case/routes.tsv) · [ARM recording](../arm.txt) · [Timed loads and thermal tests](pulses.tsv)

![The ten actuator channels during nine simulated chords](timing.svg)

### Recorded results

Each ARM recording contains 30 zone triggers for 90 musical notes. The first chord reached all ten zones. The [USB, DIN and AUX test](../usb-test/enumerate.rs) peaks at 1.436 A with timed haptics, the accessory and a 12.90 mW speaker peak. The table uses a higher 100 mW continuous speaker load.

| Repeated load, 40 °C ambient | Active on average | Peak current | Mean heat | Pack | Air |
|---|---:|---:|---:|---:|---:|
| Five-motor control, 15 ms, weak cooling | 1.25 | 1.26 A | 4.34 W | 50.11 °C | 48.07 °C |
| Paired, 15 ms, normal cooling | 1.79 | 1.48 A | 4.51 W | 49.03 °C | 47.32 °C |
| Paired, 15 ms, weak cooling | 1.79 | 1.48 A | 4.51 W | 50.72 °C | 48.34 °C |
| Paired, 15 ms, blocked bottom | 1.79 | 1.48 A | 4.51 W | 56.18 °C | 50.67 °C |
| All ten every 24 ms, 15 ms drive, weak cooling | 6.25 | 1.48 A | 5.27 W | 53.67 °C | 49.50 °C |
| All ten every 24 ms, 20 ms drive, weak cooling | 8.33 | 1.48 A | 5.62 W | 55.01 °C | 50.04 °C |

Allow all ten to fire together after boot. The 15 ms case clears the project limits in this model. The blocked-bottom and extreme 20 ms cases fail. Require measured pulse energy and independent cutoff. Keep both trigger banks inhibited through startup.

Each note starts the closer actuator **on its own row**. Two simultaneous keys on the same side share one click. A chord can trigger both sides of a row or all ten motors. A 24 ms per-actuator lockout prevents a second edge when a chord crosses scan boundaries. It also merges fast repeated strikes in the same zone. MIDI timing remains independent of that lockout. Keys 71–80 retain their control functions without musical haptics.

For the 90 musical keys, the mean distance along a row falls from 108.6 to 60.8 mm and the longest drops from 236.8 to 124.0 mm. Of these keys, 61 move closer to their motor. Some central keys are now farther away. The placement follows actual frame seats and flex paths. The [case solver](../case/check.rs) compares both X distances from each key center and regenerates a [lookup table](../firmware/src/zones.rs). Both motors on a row have equal Y and Z. A tie goes left. These distances describe geometry only.

### Flat thermal interface

The [flat mount](../case/README.md#battery-and-power) replaces the wedge. Target ≤10 K/W from the battery skin through the entire insulated spreader stack to the case floor. The normal case assumes 5 K/W and weak cooling assumes 10 K/W. The [62 × 38 mm spreader](envelope.rs) increases the modeled floor area while the air and frame paths retain the smaller pack area. A uniform floor patch is an assumption. Test spreading, edge insulation, temperature gradients and contact without preload. No thermal credit for a metal keyboard backplate.

| Weak cooling at 40 °C | Chords, pack °C | All ten every 24 ms, pack °C |
|---|---:|---:|
| [12.90 mW replay peak held continuously](cradle-usb_din_aux.tsv), 10 K/W | 50.17 | 53.04 |
| [100 mW design load](cradle-design.tsv), 10 K/W | 50.72 | 53.67 |
| 100 mW, pack-sized pad only, 10 K/W | 51.44 | 54.60 |
| 100 mW, direct floor path lost | 60.39 | 66.43 |

The [192-case sensitivity study](flat-corners.tsv) checks both patterns, two loaded battery voltages, three boost outputs, four efficiencies and four DC resistances. At 3.80 V and 100 or 120 mΩ all 48 combinations passed, reaching at most 54.72 °C pack and 49.93 °C air. That leaves little tolerance at 85% efficiency. Require ≥90% measured efficiency and ≤120 mΩ total pack DC resistance for the prototype. At 150 mΩ and 90% efficiency, maximum-rate clicks reach 55.62 °C. At 3.70 V, 85% efficiency and 4.8 V output, peak current exceeds the low guard threshold. The 3.70 V rows show hypothetical loads below cutoff.

### Timing and thermal assumptions

[The pulse model](../pulse.rs) repeats the nine captured groups every 252 ms, without the silent reset and tail. It uses the actual rising edges and sweeps 10, 15, 20, 30, 50 and 80 ms of equivalent drive. Time on each device is the union of its windows, including wraparound. The five-motor control combines the two sides with the same 24 ms lockout. Independent trials exercise a single key, alternating sides, opposite sides simultaneously, all ten zones at 10 Hz and the maximum firmware retrigger rate. Each trial holds the rest of the keyboard at full load including the 100 mW speaker, 50 mA accessory, display, processor and 100 sensors.

Use 150 mW per active driver including the motor, 3 mW per idle channel and 20 mA total selector current for ten channels. The idle allocation rounds up from 0.65 mA at 4.2 V using [TI’s quiescent current table](https://www.ti.com/lit/ds/symlink/drv2605l.pdf#page=7). The program integrates I²R loss separately for each combination of active devices. It solves equilibrium at 40 °C ambient, 3.80 V loaded at PH and 4.80 V boost output. The hottest motor uses its individual duty factor. Treat the electrical peak as a load estimate averaged over the click. Measure faster startup, PWM and braking currents on the bench.

**The 15 ms drive window is an assumption.** J11 sends a microsecond-scale trigger. The driver's ROM effect determines actual energy and duration. [TI’s edge trigger mode](https://www.ti.com/lit/ds/symlink/drv2605l.pdf#page=18) can cancel an unfinished effect on a second edge. The wide-window cases screen heating and cannot establish repeated-click feel. Measure GO, motor voltage and integrated input energy under load. Extend the lockout or change the waveform if clicks cancel, overlap excessively or exceed the tested energy. Check supply noise and false notes with the rear speaker active.


## Part to request

Request [Enepower LIPB-103450-1S1P-22E](https://www.master-instruments.com.au/products/63858/LIPB-103450-1S1P-22E.html), stock 88003-061, [RL802 drawing](https://www.master-instruments.com.au/file/63858/1/Enepower-LIPB-103450-1S1P-22E.pdf). Confirm current revision, supply, wire exit, pin order, tolerances, protection, pack resistance versus temperature and age, transport documents and charger compatibility. January allocation is unconfirmed.

| Published parameter | Value |
|---|---|
| Protected assembly | 53.5 × 34.4 × 11 mm, 42 g |
| Nominal | 2350 mAh. RL802 specifies 3.6 V, 8.46 Wh. The catalog uses 3.7 V, 8.695 Wh. Confirm the delivered label. |
| Charge ceiling / discharge endpoint | 4.2 V / 2.75 V |
| Maximum continuous through PCM | 2.5 A |
| Discharge / charge temperature | −20 to 60 °C / 0 to 40 °C |
| PCM | ≤50 mΩ, overcurrent detection 3.5 ±0.5 A |
| Harness | 50 mm, 24 AWG, JST PHR-3, 10 kΩ NTC, B3435 |

Use the manufacturer drawing for fit. One [reseller](https://www.simpower.co.nz/product/individual-cells-batteries/lithium-batteries/lithium-specialised-batteries/enepower-lipb-103450-1s1p-22e-lithium-ion-battery/) lists a conflicting 45 mm width. Reject a wider substitution pending a fresh fit check. The PCM trips outside the operating window. Keep the pack replaceable, insulated and clear of sharp edges, screws and moving parts. Charge outside the instrument with a supplier-approved charger only.

## Wiring proposal

```text
22E PH power pair → fuse → DC master switch → current and thermal guard → protected 1S bus
   ├── Pololu U3V40F5 → regulated 5 V → J32 → U31 → Seed3 and U32 → J33 → J8
   └── J40 on the deck → ten DRV2605L supplies → ten floating pairs → two LRAs per row
J3 → selector logic, I²C and OLED       J11 + ROW[2:0] + SEL0 → two 74HC238 decoders → IN/TRIG
```

Use the [Pololu #4012](https://www.pololu.com/product/4012), 15.2 × 15.2 × 5.6 mm, 5 V ±4%, typical efficiency 90–95%. Its enable pin cannot isolate the load. Switch upstream of both paths. Never connect the 1S feed to J32 or a driver output to ground. Keep all motor currents out of the Hall returns and flex cables. Use local decoupling, paired power and returns, star grounding, twisted motor leads, a keyed loom and a hardware inhibit during partial power. Confirm rail sequencing with USB connected.

Use a dedicated three-pin mating header at the guard. Confirm +, − and T from the actual supplier drawing and harness fixture. The thermistor goes to the guard with fail-safe open/short detection. Use an independent converter sensor. Keep the two-pin J32, J33 and J9 connections separate.

The [JST PH rating](https://www.jst.com/products/crimp-style-connectors-wire-to-board-type/ph-connector/) is 2 A with 24 AWG. Target 1.78 A nominal for the proposed [TPS25947 family guard](https://www.ti.com/product/TPS25947). The calculation allows ±10% plus one percentage point for programming, giving 1.584–1.976 A. The 1.482 A design peak leaves 102 mA to the low limit. This is a steady limit estimate. Scope inrush, pulse peaks, blanking, fast trip and fuse coordination. The guard variant, programmed values, latch, temperature thresholds and implementation remain open.

**Prioritize simultaneous loads over runtime.** Require latched shutdown before loaded PH falls below 3.80 V including tolerance. Prevent restart on voltage rebound. At 1.482 A and 120 mΩ the model needs about 3.978 V open circuit. A partly depleted pack may stop early on a chord. The thermal cutoff must anticipate sensor lag, gradients and errors. Verify it with an emulator and heated dummy before connecting the pack.

## Continuous comparison loads

[Stress controls](design.tsv) hold either five or ten drivers on. Normal performance uses the pulsed tests above.

| 40 °C ambient, 3.80 V loaded, 4.80 V boost | Input | Heat | Air | Pack | IC peak |
|---|---:|---:|---:|---:|---:|
| Five on deck, weak cooling | 1.407 A | 5.58 W | 50.17 °C | 54.73 °C | 80.76 °C |
| Five on protected bus, normal | 1.257 A | 4.97 W | 47.91 °C | 50.46 °C | 78.42 °C |
| Five on protected bus, weak cooling | 1.257 A | 4.97 W | 49.03 °C | 52.38 °C | 79.55 °C |
| Ten continuous, weak cooling | 1.482 A | 5.90 W | 50.47 °C | 56.09 °C | 80.95 °C |
| Five, underside blocked | 1.257 A | 4.97 W | 51.58 °C | 58.46 °C | 82.54 °C |

[Startup](ramp.tsv) peaks at 1.415 A with the drivers idle. Forcing all ten during the fastest ramp predicts 1.880 A and can trip the guard. The 3.3–3.7 V trials are undervoltage controls. The 4.2 V loaded endpoint checks the supply upper bound only.

The [DC model](../pack.rs) assumes 80 mΩ from PH through the guard, 85 mΩ post-boost wiring and 120 mΩ cell plus PCM and pigtail. Only PCM resistance has a published limit here. Measure the complete assembly and wiring. The [thermal network](../closed.rs) assumes 125 K/W per motor to the row frame and 100 K/W to air and 65 K/W to the base for the boost and guard. Losing the latter path raises that hotspot to about 100 °C. Validate [closed-case limits](../bench.md#closed-case-qualification) of 50 °C air, 55 °C pack, 70 °C motor and 85 °C IC proxies. Any lower part limit takes precedence.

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
