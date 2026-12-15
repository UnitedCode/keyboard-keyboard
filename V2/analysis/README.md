# Power, temperature and Hall interference

**Historical single-board study.** Use the [segmented V2 analysis](../segmented/README.md#power-heat-sound-and-feedback) for the current controller with the independent 3.3 V converter.

These are engineering estimates for selecting experiments. No live current, thermal, acoustic, magnetic or strain measurements are available. The [Rust model](check.rs) reads the exported V2 schematic netlist and actual PCB positions. The estimates do not include a field solver, measured case resistance, sampled firmware timing or a regulator stability model.

## Sensor load

The V1 schematic says MT9102ET and the hardware notes say MT9105ET. Check the order record and package markings. The [existing family comparison](../../circuits/experiments/low-power-hall/README.md) gives the following budget at 3.3 V. The [TI DRV5053 datasheet](https://www.ti.com/lit/ds/symlink/drv5053.pdf) specifies 2.7 mA typical at 25 °C and 3.6 mA maximum at 125 °C. The hot columns use the respective datasheet conditions.

| 100 sensors | Typical | Hot current scenario |
|---|---:|---:|
| V1 family | 600 mA · 1.980 W | 700 mA · 2.310 W |
| V2 DRV5053RA | 270 mA · 0.891 W | 360 mA · 1.188 W |
| Reduction | 330 mA · 1.089 W | 340 mA · 1.122 W |

The **55% typical reduction is sensor-only**. The model budgets 320 mA typical and 460 mA stress external to the Seed on pin 38, with 520 and 860 mA total through its regulator. There is no verified available current rating here. Keep the common rail pending power sequencing tests. The [split-rail experiment](../../circuits/experiments/power-offload/README.md) found eight false or stuck-note cases under rail loss.

## Enclosure and source sensitivity

[All 72 cases](power.tsv) vary ambient (25/40/55 °C), enclosure resistance (3/5/10 K/W), input and load. The following slice uses 40 °C ambient and 5 K/W.

| Scenario | Input | VIN | Enclosed heat | Regulator proxy | Amplifier proxy |
|---|---:|---:|---:|---:|---:|
| V1 typical | 642 mA | 4.936 V | 3.167 W | 68.3 °C | — |
| V2 typical, muted | 394 mA | 4.961 V | 1.957 W | 57.4 °C | — |
| V2 typical, 0.5 W audio | 530 mA | 4.947 V | 2.622 W | 60.7 °C | 72.1 °C |
| V2 stress, muted | 783 mA | 4.593 V | 3.597 W | 86.4 °C | — |
| V2 stress, 0.5 W audio | 934 mA | 4.563 V | 4.262 W | 89.7 °C | 80.3 °C |
| V2 stress, 2 W audio | 1,357 mA | 4.479 V | 6.077 W | 98.8 °C | 125.5 °C |

Typical / stress assumptions are 200/400 mA Seed self-load, 50/100 mA other 3.3 V loads, 90/80% regulator efficiency, 5.0/4.75 V at source and 0.10/0.20 Ω round-trip path. Both baselines include 50 mW for MIDI as a comparison allowance. Active amplifier input is output divided by 80% (0.5 W) or 82% (2 W), plus 40 mW. Muted draw is approximated as zero. Count all audio power as heat inside the case for a conservative enclosure calculation, even though the speaker is connected by wire. Subtract delivered audio power for the local amplifier loss.

Solve VIN = source − path × power / VIN, using the higher voltage root. Internal temperature = ambient + enclosure resistance × enclosed watts. Add local losses times 40 K/W (assumed regulator), 115 K/W ([PAM8302A SOP-8](https://cdn-shop.adafruit.com/datasheets/PAM8302A.pdf)) or 333.2 K/W (TI DBZ). Datasheet thermal metrics depend on mounting and airflow. These are sensitivity estimates. The TSV uses a project screen of 4.5 V minimum at the PCB, 2 A maximum input and 85 °C maximum local proxy. A pass cannot establish supplier limits, transient behavior or safe connector temperatures.

**The stress case still misses the temperature goal even when muted.** At 0.5 W under stress this model would need enclosure resistance ≤3.90 K/W at 40 °C. Before choosing a regulator or raising volume, identify the Seed revision and regulator, confirm permitted external load, measure startup and steady-state VIN, pin 38, farthest Hall supply, return drop, ripple and currents. Log closed-case air, regulator, U3, U2 and sensor temperatures to equilibrium during heavy scanning and audio playback. Check brownout, reconnect and warm restart for lost releases. Revisit cooling or power architecture if measured margins fail. The V1 hot-room incident remains unexplained.

## External speaker and key interference

J2 stays stereo. Equal 270 kΩ summing resistors present about 135 kΩ to the amplifier for correlated low-impedance sources. With nominal internal 10 kΩ and 24 dB gain, estimate 1.09 V/V differential, about **0.30 W** into 4 Ω for correlated 1 Vrms channels ([Seed line level](https://www.electrokit.com/upload/product/41020/41020659/Daisy_Seed_datasheet_v1.0.5.pdf)). Opposite phases cancel. The 0.5 and 2 W cases probe margin, they are not promised output levels. Measure noise, distortion, start/stop transients, output filter requirements and emissions using the intended cable and speaker. Use a differential probe on J9. Neither side goes to chassis or ground.

[Per-key results](hall.tsv) cover all 100 sensors. The largest switch-to-Hall **footprint origin** offset is 0.162 mm at HE70. Package die offset, actual magnet location and steel effects are unknown. Each other key is an ideal dipole along its local normal, with a 7 to 3.5 mm gap change normalized to 20 mT on axis. Project its field onto the receiving normal on the curved surface and sum absolute stroke changes for all 99 neighbors. This yields up to 8.73 counts at HE37 at 70 mV/mT and 12 bits over 3.3 V.

[Speaker sweep](speaker.tsv) assumes hypothetical axial leakage of 5 mT DC and 0.5 mT peak AC at 30 mm, scaled by inverse distance cubed. A large magnet at close range may not follow this law. Distance is from the magnetic source to the nearest Hall die, **never from J9**. A separate long straight wire estimate at 1 A peak and 20 mm contributes 0.01 mT or 0.87 count, without credit for twisted-pair cancellation. The calculation omits class-D switching pickup, aliasing, supply coupling and flux redistribution by steel.

| Speaker distance | Static offset | Audio peak | Worst dynamic total with neighbors and wire |
|---:|---:|---:|---:|
| 40 mm | 183.23 counts | 18.32 | 27.92 |
| 60 mm | 54.29 counts | 5.43 | 15.03 |
| 100 mm | 11.73 counts | 1.17 | 10.77 |

Start testing at 100 mm or farther with short, paired leads along the case perimeter. No distance is certified. A fixed DC field can be included in boot calibration but consumes headroom. Moving the speaker after boot can cross the 150-count first threshold. The [current firmware](../../keyboard_keyboard/code/src/constants.rs) also uses 250 for second actuation, 100 for release and 40 for maximum baseline tracking. Use 20 counts as a provisional interference allocation. Record raw and filtered data with and without the installed speaker, powered down, muted, swept in frequency, at maximum intended level, with chords and during hard playing. Require margin at both stroke ends and zero false or stuck notes.

The RA sensitivity magnitude spans 20–70 mV/mT. At the low end, 250 counts requires about 10.1 mT of usable change before noise margin. At the high end, check saturation near the 0.2–1.8 V output limits. The [earlier firmware corner study](../../circuits/experiments/low-power-hall/README.md) passed 36 strong-field cases and failed 60 weak-field cases. Measure polarity, rest drift, stroke and velocity on actual switches, including travel tolerance and the changed stack. Scope settling through the retained 4.7 nF load and mux at acquisition time. Datasheet noise under 50 pF loading does not characterize this circuit.
