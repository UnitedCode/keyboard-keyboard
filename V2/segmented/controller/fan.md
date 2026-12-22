# V2 speaker and fan builds

**Build the speaker version first.** Both assemblies use the same five strips, two-layer control deck, two-layer Seed3 carrier and rear USB-C. Choose one device at the factory grille. There is no external fan port.

![KiCad 9 render of the optional controller components at J90](fan-option.png)

The render shows the alternate fit between the former A1 header rows. The Seed3 is on the separate carrier. Route the A1 wire tails away from the J90 mating and latch area. The render omits leads and case. [Board](controller.kicad_pcb) · [Schematic](controller.kicad_sch) · [Optional parts and omissions](../sourcing/fan-delta.tsv) · [Bench checks](../bench.md#fan-option)

| Connection | Standard | Fan trial |
|---|---|---|
| J9, PH 2 mm | Floating 8 Ω COM-09151, pin 1 OUT−, pin 2 OUT+ | Empty, omit connector for new assemblies |
| J10 | Fit RUN shunt for speaker, remove to mute | Leave open. R11 holds U3 muted |
| J90, SH 1 mm | All nine fan locations unpopulated | Pin 1 switched positive, pin 2 GND |
| Line output | J81 | J81 stays active |
| Extra 3.3 V accessory allowance | 50 mA | Reserve the entire allowance for spin-up |

**Retrofitting a speaker build requires soldering the optional components.** For a prototype that can be switched over easily, have the assembler populate the nine sites and J9. With power disconnected, remove the J10 shunt and unplug the speaker before connecting J90. To return to speaker operation, unplug the fan, fit the speaker and restore the shunt. The extra idle circuitry on a dual-populated prototype draws some power. The standard results assume the fan circuit is absent. There is no automatic connector interlock. Never use a PH-to-SH adapter on the speaker output.

## Circuit

J8 VIN feeds the thermostat and the fan branch on the deck. U91 is independent of the Seed3, speaker amplifier and haptic converter. A stalled music engine cannot suppress the thermostat. Opening J68 cuts instrument power including the fan.

- **U90** uses a [MAX6502UKP045](https://www.analog.com/media/en/technical-documentation/data-sheets/MAX6501-MAX6504.pdf#page=4) with HYST tied high. Nominal switching is 45 °C on and 35 °C off at the sensor die. Threshold error can reach ±4 °C. Board temperature is a proxy. This does not enforce the 50 °C air target.
- **R490 and R491** form a 10 kΩ series drive and 100 kΩ pull-down. The [TLV803EA43DBZR](https://www.ti.com/product/TLV803E/part-details/TLV803EA43DBZR) at U92 can pull enable low during undervoltage and power-up. The nominal falling threshold is 4.38 V. [Release delay](https://www.ti.com/lit/ds/symlink/tlv803e.pdf#page=9) spans 130–270 ms after recovery.
- **U91** uses the five-pin [MAX4785EXK+T](https://www.analog.com/media/en/technical-documentation/data-sheets/MAX4785-MAX4788.pdf#page=2). Active-high enable, current limit 50–120 mA, latch-off after 14–60 ms in limit. It replaces a continuous limiter that could heat under a persistent short. A temperature cycle or power cycle can clear the latch. FLAG is unconnected, so no stall indication or speed feedback is available. The J71 amber indicator monitors instrument power only.
- C490 and C492 are 100 nF. C491 is 2.2 µF. Verify effective capacitance at bias. No PWM or firmware changes. Keep J90 wires short and twisted, clear of the sensor rows and audio leads.

## Factory grille

The [SUNON MF25100V3-10000-A99](https://www.sunon.com/MANAGE/Docs/WEBCONT/Files/290/DC%20Fan_20260210%28255-A%29.pdf#page=19) is a **trial part**, 25 × 25 × 10 mm, nominal 5 V, 40 mA and 1.3 CFM free air. Obtain its actual starting current, voltage range, locked-rotor protection and transient limits before ordering. Avoid substituting the faster variants.

The [printable locating ring](../case/fan-ring.stl) is a fit piece. Its [Rust source](../case/fan-ring.rs) checks the closed mesh and samples [depth](../case/basket.tsv) at the 18 mm radial band. The 49.6 mm rim has a 24 mm bore, 25.5 mm square seat and corner lead exits. The 1.6 mm floor, 0.3 mm attachment allowance and motor leave **2.956 mm** modeled corner clearance at the provisional center. Seat on the rim and secure the frame at the corners outside the rotor sweep. Trial exhaust through the grille and verify makeup air. Check clip engagement, gasket sealing, blade and inlet clearance, cable relief and vibration on a real shell. The STEP omits the clips. The ring alone does not hold the fan captive.

## Whole instrument results

Both populations use the same musical firmware. Five ARM replays exercise the common core and all ten zones. The USB peripheral is tested separately with the host harness. The final U91 substitution changed its value and the name of its unused flag only. All seven firmware-facing pin graphs were compared after that substitution. The [concurrent host runs](../review/usb.txt) exercise USB and DIN MIDI, AUX, 90 notes, line mix and recorded haptic timing. The [netlist audit](../rear/harness.rs) verifies each fan part and connection. The haptic ARM model does not emulate fan airflow or rotor motion.

Worst covered-case baseline at 40 °C ambient, ten haptic pulses together for 15 ms every 24 ms and the qualified panel. The assumed effective CFM is air exchanged with the room after grille losses. Zero exchange represents an obstructed grille while the fan still draws rated current.

| Fit | Effective CFM | Inlet peak | Air | Hottest electronics |
|---|---:|---:|---:|---:|
| 100 mW speaker, 50 mA accessory | 0 | 1.1451 A | 49.56 °C | 75.34 °C |
| Fan disconnected, accessory absent | 0 | 1.0549 A | 48.77 °C | 74.49 °C |
| Fan running, accessory absent | 0 | 1.1128 A | 49.45 °C | 75.13 °C |
| Fan running, accessory absent | 0.25 | 1.1128 A | 46.86 °C | 72.96 °C |
| Fan running, accessory absent | 0.50 | 1.1128 A | 45.39 °C | 71.73 °C |

- [Steady loads](../rear/fan-heat.tsv) and [96 two-hour thermal trials](../rear/fan-soak.tsv) use the shared heat network. Air exchange adds 0.536 W/K per effective CFM. The nominal full-rate test at 25 °C stayed fan-off. At 40 °C, the deck reached 45 °C after 892 modeled seconds. All 72 runs through 40 °C ambient met the air target. At 45 °C ambient, 21 of 24 runs exceeded it, including full load at 0.25 CFM. Do not extrapolate the model to touch safety.
- [Power sweep](../rear/fan-dc.tsv) includes both plug orientations and both advertisements. At 80 mA modeled start the inlet reaches 1.1714 A with 30 mA to the low eFuse estimate. A concurrent 50 mA accessory or 120 mA fan fault fails 18 of 486 points each. The eFuse remains the same on 3 A sources. The fan-terminal estimate allows 2.5 Ω series loss outside limiting. Actual contact and branch losses need measurement.
- [Startup](../rear/fan-ramp.tsv), [81 control observations](../rear/fan-control.tsv) and [click edges](../rear/fan-clicks.tsv) use the ramp model and behavioral ngspice circuits. All 36 in-envelope click trials passed, with 4.3574 V minimum Seed supply. The 800 nH fault harness can fail. Reset timings are imposed. A resistive load verifies control polarity only.
- [Fault screen](../rear/fan-faults.tsv) checks current clamp and blanking corners. All six short and six locked-load proxies latch off. Two slow-start proxies also latch. A motor that draws too much for too long may never start. The model omits short-circuit overshoot, thermal impedance over milliseconds and fault energy in wiring. **Hold the fan option until it reliably starts under the actual limiter.**
- [100 Hall channels](../rear/fan-field.tsv) include a lead pair, deck feed and assumed dipole centered in the grille. At 1 mT at 10 mm the largest modeled addition was 0.388 ADC counts at HE81. The armature field, commutation noise and audio pickup are unmeasured. The existing haptic-only risks still apply.
