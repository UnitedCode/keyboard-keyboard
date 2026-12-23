# Keyboard Keyboard

A Hall-effect MIDI keyboard built around the Daisy Seed and an IBM Model M case.

**[Download the SolidCraft model · v2.1.2](https://github.com/UnitedCode/keyboard-keyboard/releases/download/hardware-v2.1.2/Keyboard-Keyboard-v2.1.2.sc)** · [Matching KiCad files and fit notes](https://github.com/UnitedCode/keyboard-keyboard/releases/tag/hardware-v2.1.2) · [Motor-free build](https://github.com/UnitedCode/keyboard-keyboard/blob/hardware-v2.1.2/V2/segmented/release/haptics.md)

| Generation | Start here | Hardware | Firmware |
| --- | --- | --- | --- |
| **V1** · frozen original | [Original documentation](V1/README.md) | [KiCad](V1/keyboard_keyboard/kicad) | [Rust](V1/keyboard_keyboard/code) |
| **V2** · active development | [Current design](V2/segmented/README.md) | [Daisy carrier](V2/segmented/sidecar) · [USB and audio](V2/segmented/io) · [Deck](V2/segmented/controller) | [Rust](V2/segmented/firmware) |

[Version and assembly checks](V2/segmented/release/README.md) · [V2 design history](V2/README.md) · [Listen to the synth](V2/segmented/listen.wav)

V1 preserves the original design from `2f9e384`. The only omissions are four Finder metadata files, two KiCad locks and one autosave list. The complete snapshot remains at `hardware-v2.1.1:V1`. Run its historical commands from inside V1. Keep V1 unchanged. Put new keyboard work under V2, including libraries, test tools and assets. Only repository-wide configuration and this index live at the root.

![Original keyboard](V1/images/keyboard-keyboard.jpg)
