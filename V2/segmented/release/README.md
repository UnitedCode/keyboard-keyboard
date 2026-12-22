# Keyboard Keyboard v2.0.0

This version pins the integrated Seed3 speaker build with five rows, one deck and one carrier. The board holders are above the PCBs. J9, U4 and J12 sit underneath the deck. J31 and J12 are the ends of the 105 mm cable. The two-board J90 design is a separate development path.

Use the versioned SolidCraft project for the assembly. Use KiCad for component and hole placement. Keep board filenames stable for KiCad project links. Give the enclosing package, native file, STEP and release tag one version. The release bundle carries the native assembly and manufacturing reference files. Git tracks the board sources, release checks and SHA-256 baseline.

## Verify a downloaded package

From its root, run `cargo run --locked --manifest-path Tools/Cargo.toml -- verify`. The manifest hashes include KiCad, SolidCraft, STEP, the mesh companions, BOM and reports. Use an unmodified archive as the reference.

## Check new work

Run the checker in an empty build directory. Set KICAD_CLI and SOLIDCRAFT_CLI to the executable paths if necessary. Supply the absolute path of the source tree as SEGMENTED and the native assembly as MODEL.

```sh
cargo run --locked --manifest-path "$SEGMENTED/release/Cargo.toml" -- "$MODEL" "$SEGMENTED" "$SEGMENTED/sidecar/harness.tsv"
```

The bundle includes the same checker at Tools/Cargo.toml. The harness schedule maps opposing contacts. The checker runs KiCad ERC, DRC and schematic parity, generates seven substrate exports and reopens the assembly. It checks board mass properties and face types, mapped component positions and rotations, and all ribbon nets. A missing, renumbered or substituted occurrence needs review. Generate interference results separately with SolidCraft CLI using interference.json and the same assembly. Document all hits and mesh limitations.

From V2/segmented in the source tree run `shasum -a 256 -c release/inputs.sha256` before reusing an existing baseline. Compare the native and exchange files against release/artifacts.sha256 from the bundle root. Any change requires a new reviewed baseline. For an approved version, run the checker with `seal VERSION COMMIT PARENT_SHA256` inside a clean package, then verify the new manifest. Do not reuse an old clearance report or overwrite a previous version.

Use v2.0.1 for compatible fixes, v2.1.0 for a major revision and v3.0.0 for a new generation. Mark unresolved revisions with -draft.N. Keep the seven board projects and revision checks in the same commit.
