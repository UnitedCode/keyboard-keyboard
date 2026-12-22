# Reproduce the segmented V2 checks

**[USB-C power and thermal replay](rear/qualification.md)** uses the current seven boards. Save concurrent USB output to $T/usb.log and run the rear checks after ARM replay. Battery fixture comparisons below are historical.

Run from the repository's **V2** directory. Keep V1 at its existing path for the reused firmware modules and component libraries. Use KiCad 9.0.8, its standard libraries, stable Rust supporting Edition 2024, the thumbv7em-none-eabihf target and libngspice. See [circuit lab setup](../../circuits/virtual-devices.md) for workbench dependencies. The initial Cargo build needs access to pinned dependencies. Add `--offline` to Cargo commands when cached.

## Board and fit checks

Use a fresh temporary directory. The Rust tools write the derived tables, fit drawings, assembly mesh and results here under segmented. The [two-layer revision](review/README.md) has saved ground fills on the outer layers. Refill zones in KiCad and save before manufacturing verification. The export tool checks the saved fills. KiCad 9 CLI does not refill them here.

```sh
T=$(mktemp -d)
export KICAD_CLI=/Applications/KiCad/KiCad.app/Contents/MacOS/kicad-cli
LIB=/Applications/KiCad/KiCad.app/Contents/SharedSupport/footprints
rustc --edition 2024 segmented/export.rs -o "$T/export" && "$T/export" "$T"
rustc --edition 2024 segmented/parts.rs -o "$T/parts" && "$T/parts" "$LIB"
rustc --edition 2024 --test segmented/parts.rs -o "$T/frame-tests" && "$T/frame-tests"
rustc --edition 2024 segmented/fit.rs -o "$T/fit" && "$T/fit" "$T"
```

On other platforms set KICAD_CLI and LIB to the equivalent local paths. Exports 1–5 are the key rows, 6 is the controller, 7 is the Seed3 carrier with all three recessed ports and integrated protection. Review library warnings in e1–7.json and d1–7.json before relying on the pad audit. The programs expect KiCad 9 field names and formatting. The KiCad sources are authoritative.

All five strips now come from this directory. The parts check also runs [frame.rs](frame.rs), verifies the M2 pattern and underside labels, and samples the interconnects. It emits the [underside map](mounts.svg), [cable metrics](ribbons.tsv) and [sampled paths](flex-paths.tsv). The fit check writes the [post locations](seats.tsv) from the six individual meshes and footprint centers. Inspect the full-size print against real hardware. This model omits posts below the seating face, thread engagement, cable spring forces and tool access.

## Simulation and ARM builds

Keep the same shell and temporary directory. The first command after HOST runs the network, analog, transient, steady-load and row distribution checks. Keep the exported tables from the parts check for the ribbon lengths. The separate V2 executable uses the existing embedded build cache. The firmware build does not flash hardware.

```sh
HOST=$(rustc -vV | sed -n 's/^host: //p')
cargo run --locked --release --manifest-path ../tools/circuit-lab/Cargo.toml --bin segmented --features device --target "$HOST" -- "$T"
(cd segmented/firmware && CARGO_TARGET_DIR="$PWD/../../../keyboard_keyboard/code/target" CARGO_INCREMENTAL=0 cargo build --locked --release --features haptic)
ELF=../keyboard_keyboard/code/target/thumbv7em-none-eabihf/release/keyboard-segmented
cargo run --locked --release --manifest-path ../tools/circuit-lab/Cargo.toml --bin segmented --features device --target "$HOST" -- "$T" "$ELF"
cargo run --locked --release --manifest-path ../tools/circuit-lab/Cargo.toml --bin segmented --features device --target "$HOST" -- "$T" "$ELF" moving
cargo run --locked --release --manifest-path ../tools/circuit-lab/Cargo.toml --bin segmented --features device --target "$HOST" -- "$T" "$ELF" magnetic
cargo run --locked --release --manifest-path ../tools/circuit-lab/Cargo.toml --bin segmented --features device --target "$HOST" -- "$T" "$ELF" half-field
cargo run --locked --release --manifest-path ../tools/circuit-lab/Cargo.toml --bin segmented --features device --target "$HOST" -- "$T" "$ELF" shield
cargo run --locked --release --manifest-path ../tools/circuit-lab/Cargo.toml --bin segmented --features device --target "$HOST" -- "$T"
cargo run --locked --release --manifest-path ../tools/circuit-lab/Cargo.toml --bin segmented --features device --target "$HOST" -- "$T" --monitor
rustc --edition 2024 segmented/capture.rs -o "$T/capture" && "$T/capture"
rustc --edition 2024 --test segmented/capture.rs -o "$T/check-midi" && "$T/check-midi"
```

The [speaker replay](monitor.rs) reads both ARM stereo PCM files and their trigger timestamps. It confirms R9, R10, C304 and C305 from the deck export, compares a 440 Hz reference with the ngspice linear model and estimates output power in 48-frame windows. The matched control merges overlapping 15 ms windows into one 150 mA deck load. The USB-C replay uses 150 mW per active motor plus 3 mW per idle driver at the protected branch instead. The replay compares the original and regulated power paths at 5 V. A second pass uses 4.75 V, the low divider limit and a 50 mA accessory load. The resulting [power replay](monitor.txt) excludes switching transients, dynamic cable sag, actual actuator waveforms and loudspeaker impedance variation.

The capture tool checks note pairing by channel and pitch, then exports both UART streams as format 0 MIDI with 0.5 ms ticks. The paired note table preserves nanosecond simulator timestamps. Each trial must produce 30 independently checked left and right pulses across nine ten-note groups with 70 melody and 20 percussion notes in total. The last command reads the files back and compares each event and its rounded time with the original trace.

Compare the SHA-256 recorded in each trace against the ELF just tested. Paths, compiler version and debug info can affect the ELF digest. The default trial uses the push encoder, quiet startup and zero AUX. The unnormalized codec output is saved in standalone.wav. The moving trial saves moving.wav and adds a 440 Hz stereo return and a held C5 on DIN, omits SW1, moves keys during calibration and forces midrail readings after 520 ms of live operation. MIDI, GPIO, OLED, audio and ADC observations are generated by running ARM instructions in Virtual Daisy. The supply, analog switches, RC behavior, user motions and induced faults use simplified models. Verify each command exits successfully. Old trace files can survive a failed check.

These tests do not emulate switch contact dynamics, regulator startup, PCM codec circuitry, backfeeding, a real MIDI receiver, magnet alignment, RF effects or case cooling. See the [bench sequence](README.md#bench-sequence) before any physical work.

The magnetic and half-field runs feed simulated GPIO events into the ADC callback with a trial motor field. Compare the [0.20 mT](controller/magnetic-arm.txt) and [0.10 mT](controller/half-field-arm.txt) reports. The capture tool checks both against the same ELF and compares onsets, releases and velocities by MIDI channel, pitch and occurrence. The no-ELF run after capture regenerates the [sweep](controller/pickup.tsv), [mount tolerance table](controller/placement.tsv) and [map](controller/hall-map.svg) from the normal ARM trace and the [distance matrix](case/coupling-mm.tsv). Regenerate geometry first if you change placements. The parts tool also checks local routes in [copper.tsv](controller/copper.tsv). See [assumptions and limits](controller/README.md).

## Seed3 audio and USB

Run the ARM simulator with the haptic feature as above. It checks ten isolated sets of ten DRV2605L writes, matching left and right triggers for every chord and 64-row display initialization. Run the following after capturing **both** trials. The USB hardware build replaces the local release executable, so compare the simulated image hashes before this step.

```sh
rustc --edition 2021 --test segmented/listen.rs -o "$T/listen-tests" && "$T/listen-tests"
rustc --edition 2021 segmented/listen.rs -o "$T/listen" && (cd segmented && "$T/listen")
cargo test --locked --manifest-path segmented/usb-test/Cargo.toml --target-dir ../tools/circuit-lab/target --target "$HOST" --release -- --nocapture --test-threads=1 > "$T/usb.log" 2>&1 || { cat "$T/usb.log"; exit 1; }
cat "$T/usb.log"
(cd segmented/firmware && CARGO_TARGET_DIR="$PWD/../../../keyboard_keyboard/code/target" CARGO_INCREMENTAL=0 cargo build --locked --release --features usb,haptic)
```

The host test places the real USB class on a simulated bus. It checks bus-powered configuration and the 500 mA descriptor field, then requests the configuration and Group Terminal Block, changes alternate settings, checks endpoint and function block discovery with split requests, checks a fixed packet and plays a USB note. It replays both UART captures in legacy and UMP format through OUT and IN, checks the decoded events and checks for final silence. The round trip ignores original timing. A separate host test schedules panel messages by timestamp at audio-block boundaries, adds USB and DIN notes with AUX during all nine chords, and runs the mixed waveform through the USB-C supply model with the ARM motor timing and a continuous accessory load. The physical product does not loop DIN to USB. Host tests do not validate a physical cable, real OS compatibility, HID, USB signal integrity or concurrent USB interrupt load. Disable the haptic feature until the driver is qualified for the installed actuator.

Regenerate the [production counts](sourcing/README.md) whenever the board audit changes. To see the Seed3 model set SEED3_MODELS as described in the [carrier notes](seed/README.md).

## Speaker and fan

Use the fresh USB log above for [both builds](controller/fan.md). The second concurrent test replays the same music and haptic timing with the amplifier muted, line output retained, fan starting and the accessory budget reserved. Run [the rear replay](rear/qualification.md#reproduce) to regenerate the fan tables, including the intentional overload cases. From V2/segmented, after the board audit and case depth table are available, regenerate the adapter and sourcing delta with the same scratch directory.

```sh
rustc --edition 2024 case/fan-ring.rs -o "$T/ring" && "$T/ring"
rustc --edition 2024 sourcing/plan.rs -o "$T/plan" && "$T/plan"
```

## Regulated power checks

[Power design and limits](power.md) · [Steady states](power.tsv) · [Startup](ramp.tsv) · [ngspice steps](transient.tsv) · [Five row supplies](row-power.tsv)

The no-ELF run writes 486 split-supply DC points and [60 simultaneous haptic edge cases](rear/clicks.tsv). Check the [indicator transitions](rear/indicator.tsv) for each plug orientation. Run the [thermal checks](rear/qualification.md#reproduce) to screen those 486 points against [both current advertisements on both CC pins](rear/sources.tsv). The standalone power.rs tests below exercise the historic pack model only.

```sh
rustc --edition 2021 --test segmented/power.rs -o "$T/power-checks"
"$T/power-checks"
```

The circuit runner verifies all eight pins of U32, both ends of the feedback divider, the input and output capacitors, J33 and isolation from the separate Seed3 VIN net. The integrated checks cover independent U32 and haptic setpoints. The rear solver separately checks overload and collapse. The ngspice load-step circuit uses a delayed current source and two capacitive banks. The selected 12 steps must pass. The reduced-capacitance controls must include a brownout. The ARM image also logs the first ADC read and checks it against the 10.18 ms sum of the module enable and ramp maxima. Simulated reset time and real VIN application can differ. Confirm actual startup sequencing with a scope.

## Closed case model

Run from V2 after regenerating both ARM captures, the power replay and the row supply table. Use the same HOST and temporary directory. Test output is saved to preserve the measured software-bus peak. The following commands regenerate both the [legacy thermal tables](heat/README.md) and the [protected pack runs](battery/README.md).

```sh
(
set -e
export CARGO_INCREMENTAL=0
cargo test --locked --manifest-path segmented/usb-test/Cargo.toml --target-dir ../tools/circuit-lab/target --target "$HOST" --release -- --nocapture --test-threads=1 >"$T/usbtest" 2>&1
cd segmented
rustc --edition 2021 -O closed.rs -o "$T/closed"
"$T/closed" "$T/usbtest"
"$T/closed" --rear "$T/usbtest"
rustc --edition 2021 -O --test closed.rs -o "$T/thermal-tests"
"$T/thermal-tests"
)
```

## Case geometry

The normal geometry pass writes the [speaker placement trials](case/grille.tsv) and [radial depth limits](case/basket.tsv). The tapered basket must clear at the nominal grille, the former battery must overlap and the full-depth cylinder must fail. Keep the four photo corner failures visible. The thermal command also writes the [USB](battery/cradle-usb_din_aux.tsv) and [100 mW](battery/cradle-design.tsv) cradle sweeps. The [flat pack comparison](case/flat.tsv) tests the 22E, an expanded envelope and the old pack laid flat. The [sensitivity sweep](battery/flat-corners.tsv) checks the low-voltage tradeoff and requires all 48 full-load trials at 3.80 V with 100 or 120 mΩ to pass. Check the 10 K/W floor path and failed contact control. Treat the lower-voltage rows as hypothetical loads with cutoff bypassed in simulation only.

When moving actuators or changing keys, run this step before rebuilding the ARM image. The case check regenerates case/routes.tsv and firmware/src/zones.rs. Rerun both ARM trials and the thermal tests afterward.

For the integrated carrier, follow the [current fit replay](case/recess/README.md#rebuild). The original seed placement study below is historical.

Supply the local Part Studio 1.step, plus the [vendor Seed3 STEP](seed/README.md) under SEED3_MODELS. From V2, reuse the exports and temporary directory above. The final argument is an existing local folder for the review OBJ and MTL. Omit that argument to write only the derived results. Keep the input meshes and assembly local.

```sh
(
set -e
cd segmented
export SEED3_MODELS
rustc --edition 2021 case/import.rs -o "$T/import"
"$T/import" "$HOME/Downloads/Part Studio 1.step" "$T"
"$KICAD_CLI" pcb export stl -f -o "$T/ref.stl" "$T/reference.kicad_pcb"
"$KICAD_CLI" pcb export stl -f --component-filter A1 -o "$T/a.stl" seed/seed.kicad_pcb
rustc --edition 2021 -O case/check.rs -o "$T/check"
"$T/check" "$T" "$T"
"$T/check" --shield "$T"
)
```

The importer uses a temporary fixture 1000 mm below the case so that KiCad can triangulate the STEP assembly. The solver discards the fixture. Review the [registration, assumptions and exclusions](case/README.md) before using the results. Recheck model coordinates, mesh offsets and hole sizes if either STEP or the KiCad version changes.

The case run searches [mount options](case/search.tsv), recalculates the previous and selected matrices, writes [rigid offset gains](case/corners.tsv), and compares [local response](case/localization.tsv). Keep the same geometry through every ARM run. The no-ELF circuit run checks the original 12-position boundary control and the selected nominal result, then generates [offset](controller/corners.tsv) and [distance](controller/mount-sensitivity.tsv) stress reports. The capture tool also compares non-note message identities and saves changes to [pitch bend and CC values](controller/note-controls.tsv). See the [placement trial](case/placement.md) for interpretation.

## Shield and printed backplate

From V2/segmented, compile case/check.rs with Rust 2021 and optimization as above. Run the normal case pass and then `"$T/check" --shield "$T"` before the ARM runs. This uses the same imported ref.stl, verifies projected speaker position, and produces shield/gains.tsv, the through-window and fit study, magnetic sweep and printed support comparisons. Without the final mesh directory the shield command only runs the field and rail studies from saved geometry. Keep the generated matrices unchanged during playback.

The added ARM scenario uses the same haptic ELF. The no-ELF circuit run exercises the saved gains at all four offset corners and the new speaker location. Capture verifies shielded notes against the no-field recording. The [shield results](shield/README.md) separate motor-only firmware replay, host speaker injection, mechanical response and assumed fields. The thermal replay retains the same lumped thermal paths and does not resolve the relocated power module or loss of a metal heat path.
