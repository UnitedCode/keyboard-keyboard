# Keyboard Keyboard v2.1.2

**[Optional haptics and motor-free assembly](haptics.md)** · The original speaker remains unresolved.

Five key rows, one controller deck, a 143 mm Daisy Seed3 carrier and a detachable USB-C and stereo I/O board. The plastic holders stay above the row PCBs. The deck keeps its backside components and the separate 105 mm J31–J12 signal ribbon.

## Fit and assembly

1. With the deck out, slide the carrier tongue under the Model M catch and lower its two slots onto the locating pegs. The finished board is 1.20 mm thick. Confirm retention and solder-tail clearance on the donor case. The modeled header tails end at Z −0.87 mm.
2. Install the I/O board on four 3 mm M2 spacers. Align the carrier J90 DF40HC(3.0)-30DS-0.4V(51) with the underside J90 DF40C-30DP-0.4V(51). Press evenly. The ten BUS contacts share the fused input. Twelve are ground. The remaining eight carry USB D+/D−, CC1/CC2 and four audio signals. Controller J90 is a separate fan option.
3. For debugging, plug the ST-Link lead onto the Seed before installing the deck. The seated gauge has 1.22 mm above it. Lift the deck before unplugging. The modeled upward removal path is obstructed.
4. Connect J31 to J12 with a same-face 30-contact 0.5 mm pitch cable. The model uses three smooth returns ahead of the MIDI jack. Check the cable supplier's bend limits, the latches and actual plug shells on a prototype.

This is an engineering prototype. Hold fabrication pending a donor fit, electrical qualification and the existing power and thermal reviews. The base model includes revised audio openings. Use the supplied v2.1.0 KiCad outlines for fit tests. Earlier printed templates describe other layouts.

## Verify the design

From V2/segmented, run the following commands.

```sh
shasum -a 256 -c release/inputs.sha256
cargo run --locked --manifest-path release/Cargo.toml -- interfaces .
```

CI pins the KiCad files, cable schedules and J90 models. It checks both J90 pad maps and orientations, mounting and guide coordinates, and each J31–J12 net. Native SolidCraft and STEP files remain in the versioned package. CI checks their versioned hash entries. A local CAD comparison is required for a release.

Run the full checker in an empty working directory with absolute paths. Set KICAD_CLI and SOLIDCRAFT_CLI when the executables are outside PATH.

```sh
cargo run --locked --manifest-path "$SEGMENTED/release/Cargo.toml" -- "$MODEL" "$SEGMENTED" "$SEGMENTED/sidecar/harness.tsv"
```

It runs ERC, DRC and schematic parity at error severity on eight projects. It compares fresh board exports with the reopened assembly, including the placement of the connector pair. Run SolidCraft with interference.json and the same assembly. Export stack.obj in millimetres without moving any bodies. Compile check.rs, surfaces.rs and mesh.rs with rustc --edition 2021 -O for the service sweep, mesh crossings and STL companions. Pass the output directory to mesh. Review any new contacts manually.

## Release policy

Keep KiCad filenames stable. Use v2.1.3 for compatible fixes, v2.2.0 for the next design revision and v3.0.0 for a new generation. Use -draft.N while work is unresolved. Keep all eight projects and checks in one commit.

From the unmodified package root use `(cd V2 && shasum -a 256 -c segmented/release/artifacts.sha256)` and `cargo run --locked --manifest-path V2/segmented/release/Cargo.toml -- verify`. For a new reviewed package, update the version, run all checks, refresh both checksum files, then run the release tool with `seal VERSION COMMIT PARENT_SHA256` before verification. Keep earlier versions intact.

## v2.1.0 review findings

The complete solid scan found the COM-09151 speaker overlapping the controller PCB, AM18, an LED and an axial resistor. Some haptic bodies intersect switch envelopes. Their placements carry over from the previous model. The v2.1.2 fit study clears the haptics. Resolve the speaker before making hardware. The carrier and I/O groups had internal vendor-model contacts but no solid overlap with other groups. The FFC mesh crosses the two FH12 bodies and locks at the terminations. Verify the connector slots and cable seating on actual parts.

## v2.1.1 packaging

The original V1 design is isolated at the repository root. All active V2 firmware modules, display assets, KiCad libraries and simulation targets live under V2. Open the eight projects under V2/segmented. The external release directory places the native model, STEP, mesh companions and review reports directly under V2. Git tracks their checksums. The design is unchanged from v2.1.0.

The V1 guard pins the original tree after excluding four Finder metadata files, two KiCad locks and one autosave list. Run `git diff --name-status 2f9e384^{tree} HEAD:V1` from the root to see those seven exclusions. The original snapshot remains at `hardware-v2.1.1:V1`. For a package without Git history, use the manifest verification command above.
