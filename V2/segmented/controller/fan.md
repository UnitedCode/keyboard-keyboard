# V2 speaker and fan builds

**Build the speaker version first.** Both assemblies use the same five strips, two-layer control deck, two-layer Seed3 carrier and rear USB-C. Choose one device at the factory grille. There is no external fan port.

![KiCad 9 render of the optional controller components at J90](fan-option.png)

The optional fan circuit sits near the MIDI tails. Keep its leads clear of the J12 ribbon and latch. The Seed3 sits on the carrier. The image omits leads and case. [Board](controller.kicad_pcb) · [Schematic](controller.kicad_sch) · [Optional parts and omissions](../sourcing/fan-delta.tsv) · [Bench checks](../bench.md#fan-option)

| Connection | Standard | Fan trial |
|---|---|---|
| J9, PH 2 mm, back face | Floating 8 Ω COM-09151, pin 1 OUT−, pin 2 OUT+ | Empty, omit connector for new assemblies |
| J10 | Fit RUN shunt for speaker, remove to mute | Leave open. R11 holds U3 muted |
| J90, SH 1 mm | All nine fan locations unpopulated | Pin 1 switched positive, pin 2 GND |
| Line output | J81 | J81 stays active |
| Extra 3.3 V accessory allowance | 50 mA | Reserve the entire allowance for spin-up |

**Retrofitting a speaker build requires soldering the optional components.** For a prototype that can be switched over easily, have the assembler populate the nine sites and J9. With power disconnected, remove the J10 shunt and unplug the speaker before connecting J90. To return to speaker operation, unplug the fan, fit the speaker and restore the shunt. The extra idle circuitry on a dual-populated prototype draws some power. The standard results assume the fan circuit is absent. There is no automatic connector interlock. Never use a PH-to-SH adapter on the speaker output.

## Circuit

J8 VIN feeds the thermostat and the fan branch on the deck. U91 is independent of the Seed3, speaker amplifier and haptic converter. A stalled music engine cannot suppress the thermostat. Opening J68 cuts instrument power including the fan.

- **U90** uses a [MAX6502UKP045](https://www.analog.com/media/en/technical-documentation/data-sheets/MAX6501-MAX6504.pdf#page=4) with HYST tied high. Nominal switching is 45 °C on and 35 °C off at the sensor die. Threshold error can reach ±4 °C. Board temperature is a proxy. This does not enforce the 50 °C air target.
- **R490 and R491** form a 10 kΩ series drive and 100 kΩ pull-down. The [TLV803EA43DBZR](https://www.ti.com/product/TLV803E/part-details/TLV803EA43DBZR) at U92 can pull enable low during undervoltage and power-up. The nominal falling threshold is 4.38 V. [Release delay](https://www.ti.com/lit/ds/symlink/tlv803e.pdf#page=9) spans 130–270 ms after recovery.
- **U91** uses the five-pin [MAX4787EXK+T](https://www.analog.com/media/en/technical-documentation/data-sheets/MAX4785-MAX4788.pdf#page=2). Active-high enable, current limit 100–240 mA, latch-off after 14–60 ms in limit. It replaces a continuous limiter that could heat under a persistent short. A temperature cycle or power cycle can clear the latch. FLAG is unconnected, so no stall indication or speed feedback is available. The J71 amber indicator monitors instrument power only.
- C490 and C492 are 100 nF. C491 is 2.2 µF. Verify effective capacitance at bias. No PWM or firmware changes. Keep J90 wires short and twisted, clear of the sensor rows and audio leads.

## Factory grille

The [SUNON MF25100V3-10000-A99](https://www.sunon.com/MANAGE/Docs/WEBCONT/Files/290/DC%20Fan_20260210%28255-A%29.pdf#page=19) is a **trial part**, 25 × 25 × 10 mm, nominal 5 V, 40 mA and 1.3 CFM free air. Obtain its actual starting current, voltage range, locked-rotor protection and transient limits before ordering. Avoid substituting the faster variants.

The [printable locating ring](../case/fan-ring.stl) is a fit piece. Its [Rust source](../case/fan-ring.rs) checks the closed mesh and samples [depth](../case/basket.tsv) at the 18 mm radial band. The 49.6 mm rim has a 24 mm bore, 25.5 mm square seat and corner lead exits. The 1.6 mm floor, 0.3 mm attachment allowance and motor leave **2.956 mm** modeled corner clearance at the provisional center. Seat on the rim and secure the frame at the corners outside the rotor sweep. Trial exhaust through the grille and verify makeup air. Check clip engagement, gasket sealing, blade and inlet clearance, cable relief and vibration on a real shell. The STEP omits the clips. The ring alone does not hold the fan captive.

## Whole instrument results

Both populations use the same musical firmware. Five ARM replays exercise the common core and all ten zones. The USB peripheral is tested separately with the host harness. KiCad exported identical netlists before and after the final ground pours. Five ARM runs use a Rev4 proxy for the common firmware. The [concurrent host runs](../review/usb.txt) exercise USB and DIN MIDI, AUX, 90 notes, line mix and recorded haptic timing. The [netlist audit](../rear/harness.rs) verifies each fan part and connection. The haptic ARM model does not emulate fan airflow or rotor motion.

Worst covered-case baseline at 40 °C ambient, ten haptic pulses together for 15 ms every 24 ms and the qualified panel. The assumed effective CFM is air exchanged with the room after grille losses. Zero exchange represents an obstructed grille while the fan still draws rated current.

| Fit | Effective CFM | Inlet peak | Air | Hottest electronics |
|---|---:|---:|---:|---:|
| 100 mW speaker, 50 mA accessory | 0 | 1.1451 A | 49.56 °C | 75.34 °C |
| Fan disconnected, accessory absent | 0 | 1.0549 A | 48.77 °C | 74.49 °C |
| Fan running, accessory absent | 0 | 1.1128 A | 49.45 °C | 75.13 °C |
| Fan running, accessory absent | 0.25 | 1.1128 A | 46.86 °C | 72.96 °C |
| Fan running, accessory absent | 0.50 | 1.1128 A | 45.39 °C | 71.73 °C |

- [Steady loads](../rear/fan-heat.tsv) and [96 two-hour thermal trials](../rear/fan-soak.tsv) use the shared heat network. Air exchange adds 0.536 W/K per effective CFM. The nominal full-rate test at 25 °C stayed fan-off. At 40 °C, the deck reached 45 °C after 892 modeled seconds. All 72 runs through 40 °C ambient met the air target. At 45 °C ambient, 21 of 24 runs exceeded it, including full load at 0.25 CFM. Do not extrapolate the model to touch safety.
- [Power sweep](../rear/fan-dc.tsv) covers 1.5 A and 3 A advertisements and both orientations. The 90 mA spin-up trial passes 486 corners per combination, reaching 1.1862 A, 15.3 mA below the low eFuse estimate. Minimum fan estimate is 4.8183 V with up to 2.5 Ω series loss. A simultaneous 50 mA accessory fails 30 of 486 points. A 120 mA start fails 18 and the 240 mA limit corner fails 108. Both sources share the same protection.
- All 36 in-envelope [click transients](../rear/fan-clicks.tsv) pass at 4.3528 V minimum Seed and 1.1867 A peak. See also [ramp](../rear/fan-ramp.tsv), [thermostat](../rear/fan-control.tsv) and [fan field](../rear/fan-field.tsv). At 1 mT at 10 mm the largest modeled fan contribution is 0.388 ADC counts at HE81. Real startup, commutation, actuator fields and acoustic pickup need measurement.
- The old MAX4785 tripped in two of six slow-start trials. The new U91 passes all six slow and six fast [resistive starts](../rear/fan-faults.tsv). [Capacitor charging](../rear/fan-start.tsv) stays below 5.27 ms in 144 cases up to 10.12 µF and 90 mA load, versus 14 ms minimum blanking. The 47.12 µF control includes failures. The charge model checks branch timing alone. Short capacitor inrush above 90 mA can still overload the upstream eFuse. Measure it at J60 and J90.
- **Stall risk remains.** All six shorts and six 10 Ω trials latch off. Only four of six 25 Ω trials do. The upper limit can leave about 200 mA flowing continuously. Require verified motor stall protection and supervised fault and hot-start tests before approving the fan. Do not rely on the thermostat to detect rotation.

## 45 °C ambient

This sweep uses the [revised carrier heat paths](../review/thermal.md). The separate 40 °C table above uses the earlier contact targets. The [168 cases](../rear/hot-45.tsv) cover ten simultaneous pulses and a USB/DIN/AUX replay. Each uses the same 50 °C air, 85 °C electronics and 70 °C actuator limits, a two-hour transient and equilibrium. The fan sweep includes 41, 45 and 49 °C switching. Here are equilibrium temperatures for the ten-pulse workload. Flow is **effective room air exchange** after recirculation, measured in CFM.

| Closed case | Flow | Speaker | Running fan |
|---|---:|---:|---:|
| Desk, no exchange | 0 | 51.303 °C | 51.290 °C |
| Desk | 0.40 | 49.364 °C | 49.355 °C |
| Weak exterior cooling | 0.40 | 49.903 °C | 49.874 °C |
| Covered | 0.40 | 51.042 °C | 50.971 °C |
| Covered | 0.75 | 49.567 °C | 49.512 °C |

**Neither build qualifies unconditionally.** 105 cases pass and 63 miss a limit. On the desk the first passing steady points at 0.01 CFM resolution are 0.24 for both builds. The covered case needs 0.63 for the speaker and 0.62 for the fan. Treat 0.40 on a desk and 0.75 covered as test targets. The speaker has no blower. Do not assume these flows in still air.

The [trial gauges](../case/vent-trial.svg) align six 5.6 mm holes per replaceable knob insert with the actual RV centers. Use sacrificial inserts only, keeping the shell intact. Verify the provisional 75.8 × 19.05 mm openings, knob skirts, nuts, support ribs and a clear path around the deck. The pressure screen assumes 443 mm² of vents, 900 mm² at the keys, 80% mixing, discharge coefficient 0.60 and 250 and 240 mm² restrictions for the fan. At 0.40 effective CFM it needs about 0.54 Pa across the passive path or 2.89 Pa with the fan. A 25 mm buoyancy head at 5 °C rise gives only about 0.004 Pa. Fan free-air flow cannot establish installed flow. Verify actual exchange, fan pressure curve and temperatures before assigning a 45 °C rating.
