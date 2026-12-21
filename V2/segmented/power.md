# V2 power delivery

**Current input design** · [Recessed USB-C, protected power and ten haptic drivers](rear/qualification.md). J60 supplies all loads on either a 1.5 A or 3 A Type-C advertisement. See the [source checks](rear/sources.tsv) and [indicator sequences](rear/indicator.tsv). The old cell and boost studies below are historical controls. J40 draws from the regulated S13 output.

[Carrier PCB](sidecar/sidecar.kicad_pcb) · [Schematic](sidecar/sidecar.kicad_sch) · [Wiring](wiring.svg) · [Reproduce](verify.md) · [Bench checks](bench.md)

The speaker, sensor rows, display and haptic logic have their own regulated supply from **U32 on the Seed3 carrier**. With the previous direct feed, losses in the protection path and harness left 52 mV above the [TSR 1-2433 minimum input of 4.75 V](https://www.tracopower.com/model/tsr-1-2433). The new design targets at least 250 mV at steady load and 150 mV through a fast load step. These are project targets.

## Electrical changes

- J60 → F60 → U60 → RUN supplies the [three branches](rear/qualification.md#protected-supply-branches). Only J40 draws from the S13 output. The J32 shunt connects RUN to Seed VIN. Remove the previous two-wire input harness completely.
- U32 is a [TPSM83101SIUR](https://www.ti.com/lit/ds/symlink/tpsm83100.pdf), a buck-boost converter with the inductor inside. It can raise or lower the deck voltage as the input varies. EN follows VIN and MODE is grounded for power saving. A 93.1 kΩ upper resistor and 10 kΩ lower resistor set **5.155 V nominal** at J33. The deck retains its local VIN label at J8. Do not join the two VIN nets through J31 pin 39. That would bypass the converter. Leave 38 insulated too.
- The [SIU land pattern](seed/KK3.pretty/SIU0008A.kicad_mod) uses eight 0.53 × 0.26 mm lands on 0.60 mm pitch and 1.20 mm row spacing per TI page 22. The layout follows the pin orientation of the [example on page 17](https://www.ti.com/lit/ds/symlink/tpsm83100.pdf#page=17). C33 and C35 sit by the input. C34 and C36 sit by the output and C37 adds bulk. Check assembly tolerances, first-pin orientation and paste inspection before the pilot.
- J33 shifted 10 mm to the right to clear the converter. Use a short, restrained PH to wire-tail harness. Keep power wiring away from analog returns, Hall magnets and audio. J33 and speaker J9 have mechanically compatible two-pin housings. Prevent cross-mating with captive routing, separate labels and a continuity fixture. No change to the shell outline, row lands or screw pattern.

## DC and startup

The [486 operating points](power.tsv) cross three source voltages, three cable resistances, three S13 efficiencies, three S13 output voltages, both U32 setpoint corners and 0, 1 or 10 simultaneously active zones. This is an instantaneous check with the speaker at 100 mW, all controls, 100 sensors, 50 mA accessory and full Seed load throughout. Use the [qualified OLED and control budget](rear/qualification.md#display-and-control-current) and the 60 µm minimum finished carrier copper. Worst steady Seed voltage is 4.3666 V. [The solver](rear/input.rs) checks each branch and balances power at the inlet. Use [the periodic thermal analysis](rear/qualification.md) for actual duty assumptions. The older 360-point pack solver in power.rs serves as a regression control only.

The [18 ramp trials](ramp.tsv) use the [TI ramp interval](https://www.ti.com/lit/ds/symlink/tpsm83100.pdf#page=5) with a high U32 setpoint, 4.75 V source, 150 mΩ cable and 83% haptic converter efficiency. All nine quiet starts pass, with at most 0.9643 A and at least 4.4235 V at the Seed. Eight of nine premature full-load starts exceed the revised current limit at its low corner. The unrestricted calculation reaches 4.2744 V. After a limit trip the model cannot predict the rail. The [ARM replay](monitor.txt) checks 73.5 ms of quiet startup, combining the estimated slow RUN rise and longest deck ramp. First J11 triggers occur after 199 ms in both traces. Check timing from actual VBUS attachment and reset. Keep haptics and speaker quiet through startup. Check brownouts, recovery and unplug. The calculation assumes linear charging. FAST_RAMP can charge faster. Measure the real inlet surge, converter startup and effective capacitors.

## Shared supply during ten simultaneous clicks

[ngspice attack and release](rear/clicks.tsv) uses a short pulse to resolve both edges. Constant-power loads step between the idle and active DC solutions. It excludes converter switching, UVLO and hard clamps. Require the USB cable loop ≤500 nH, S13 input pair ≤300 nH and at least 10 µF effective each at C62/C63 and the U32 input. The S13 module's input capacitance is a sweep assumption. Verify on the module. The 36 in-range cases passed with a minimum Seed voltage of 4.3657 V, maximum U32 input 5.4000 V and peak 1.1456 A. Require at least 100 mV of Seed reserve above 4.25 V. U32 has only 100 mV to its 5.5 V input ceiling at the opposite corner. Verify both edges.

The 1,500/800 nH controls at low voltage and 1 µF on the module showed six failures. One missed settling, another pulled S13 below 3.54 V and four crossed the model's lower validity bound. Their extrema are suppressed. The same controls passed at 10 µF. Characterize ringing with the actual tightly paired leads. These cases do not establish the converter's stability.

## Fast load changes

[ngspice results](transient.tsv) · [Circuit generation](transient.rs)

The model steps deck current between 0.30 and 0.70 A in 2 µs. The upper step exceeds the modeled full-load deck current. The converter current follows after a specified lag. The capacitors carry the difference. The model includes harness inductance, resistance and capacitor ESR. It gives the converter no credit for restoring the charge during the remaining 65 µs run. It does not simulate the internal control loop, switch ripple or current limiting.

- All 12 required cases passed at 2, 5 and 10 µs tracking lag with 100 nH / 30 mΩ and 300 nH / 60 mΩ paths. The lowest J8 voltage was **4.9535 V**. The highest was **5.3077 V**. The local output reached 5.3133 V. Check the 5.5 V upper ceiling against the actual [PAM8302A](https://www.electrokit.com/upload/quick/61/a0/bc30_PAM8302AADCR.pdf#page=3) and every other installed part.
- Require at least **40 µF effective** across C34, C36 and C37 and **20 µF effective** across C303 and C314 after bias, tolerance, aging and temperature. Require at least 10 µF effective across C33 and C35. Check the load presented during startup. Nominal output capacitance including the deck is 198 µF. TI specifies 330 µF maximum effective capacitance.
- The remaining 48 cases explore longer wiring, slower response and reduced capacitance. At 16 µF local and 8 µF remote, a 20 µs lag can take the deck below 4.75 V. A 40 µs delay can exceed the maximum even with the target capacitors. Measure both load application and removal before installing the deck. The assumed response is a qualification requirement.

## Signal and instrument tests

![Simulated deck voltage versus the original direct feed and speaker power over the fault trial](replay.svg)

| Trial | Direct at 5 V | Regulated at 5 V | USB-C with accessory |
|---|---:|---:|---:|
| Standalone ARM capture | 4.8061 V | 5.1339 V | 5.0464 V |
| Moving keys, AUX and DIN with fault | 4.8061 V | 5.1339 V | 5.0464 V |
| USB software bus with DIN, AUX and all nine chord groups | — | — | 5.0463 V |

Both ARM runs first sampled the ADC at 105.16 ms and triggered the first haptic pulse near 199 ms. The USB bench replayed the timed zone loads and a continuous accessory and peaked at 12.90 mW speaker power over a 48-frame window.

The orange (old sensors and direct feed) and green (XL40L and U32) curves use the same recorded performance and 5 V input. The blue curve adds 50 mA of accessory load and uses a 4.75 V source with the low feedback setpoint. Overlapping 15 ms row windows are merged for the historical comparison. The protected branch replay counts each active row separately. The curves show the steady operating point for each audio window, assuming the supply has already settled. Use the separate ramp and step tests for faster behavior.

[Row voltage estimates](row-power.tsv) include routed flex lengths and the [deck distribution](distribution.tsv). Row 3 has the lowest estimate, 3.1604 V with 13.86 mV return offset. Check flex gauge and pickup at the sensors with all converters switching.

[Normal and fault simulations](monitor.txt) replay the captured stereo output and J11 edges from both ARM runs against the old and new supplies. The low-input comparison also includes the accessory reserve. The [USB bench](usb-test/enumerate.rs) uses a software bus to combine the timestamped keyboard events with simultaneous USB and DIN input, stereo AUX, timed zone loads and accessory draw. See [reproduction steps](verify.md). The virtual Seed has no USB peripheral model. The power replay is one-way. It does not feed supply noise back into the CPU or emulate the real codec, limiter, cell pack, firmware reset thresholds or actuator.

**Hold fabrication.** Follow the [first article checks](bench.md). Verify the 5 V source stays within the design window, all rails remain in range through startup and unplug, U32 meets the response and efficiency targets, and no GPIO powers an unpowered domain. USB attached while the deck is off remains a separate backfeed risk.
