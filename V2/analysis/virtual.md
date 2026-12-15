# Historical one-piece V2 virtual instrument

The current [segmented V2](../segmented/README.md#virtual-instrument) has separate row boards, a different circuit and its own firmware.

[Captured results](virtual.txt) · [Per-sensor transitions](presses.tsv) · [Rust runner](prototype.rs) · [Thermal and field estimates](README.md)

The circuit workbench reads the full KiCad V2 XML export. It traces each of the 100 Hall outputs and 12 wipers through the 15 multiplexers, U1 and Seed ADC connections. It checks every slot against the production firmware maps. A separate [pin and geometry validator](check.rs) covers the complete 1,156-pin graph, including the amplifier and trigger. KiCad checks the actual routed PCB against the schematic.

## Reproduction

Use the pinned circuit-workbench and native libngspice. From V2, after the [KiCad and geometry checks](../README.md#verification), run the following in the same shell.

```sh
kicad-cli sch export netlist --format kicadxml -o "$T/v2.xml" keyboard-v2.kicad_sch
HOST=$(rustc -vV | sed -n 's/^host: //p')
cargo run --locked --release --manifest-path ../tools/circuit-lab/Cargo.toml \
  --bin keyboard-v2 --target "$HOST" -- "$T/v2.xml"
```

- The solver evolves source, installed filter, mux and shared ADC voltages in virtual time. The [fixture](../../circuits/fixtures/reference.fixture) assumes 1 kΩ sources, 100 Ω switches and 50 pF ADC load. Each pot is driven high then low. The Hall test uses ten consecutive groups of ten simultaneous inputs with 6 ms ramps and a 6 ms hold. The host schedules a 1 ms scan with 6 µs settling and primes each channel at the first sample. It executes the instrument's actual Rust filters, velocity and transition code. All 100 inputs are tested as sensors, including the controls.
- Nominal stimulus is 1.02 V at rest and a 785.714 mV drop. The interference run adds a common ±16 mV square wave at 100 Hz, about ±20 ADC counts. Both produced 100 balanced transitions with zero stray or stuck events. A weak 90 mV stroke produced zero activations as expected. These synthetic cases do not predict the installed magnet response. The field model and this disturbance injection are independent tests.
- ngspice drives a hypothetical 3.3 V pulse through the extracted R12 and R13 values into 1 MΩ and 200 pF. J11 reaches 3.264 V at 3 µs and returns below 0.1 V by 14 µs. This checks the logic interface only. The [remote actuator](../two-row/haptics.md) needs a separately powered driver, bracket and firmware triggering. Its vibration, magnetic pickup and tactile response are unmeasured.
- The [Virtual Daisy ARM regression](../../circuits/experiments/low-power-hall/device/README.md) runs the compiled instrument on the matching Hall candidate with its own fixed scan schedule. It covers MIDI, device controls and display. Its frozen graph omits the new J11 and speaker paths. The current firmware outputs MIDI and does not synthesize local speaker audio. The V2 host test above uses the new schematic independently.

The workbench does not extract PCB parasitics or solve mechanical stress, radiated fields or enclosure airflow. The 0.50 mm stack is a design target. The 215 aligned underside capacitors, the rigid module, physical support and hot-case power limits remain release risks.
