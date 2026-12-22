---
name: embedded-systems-cpp
description: Review, debug or integrate embedded C or C++ firmware when that language is required or requested. For the keyboard's Rust firmware on Daisy Seed, use daisy-seed-rtic.
---

# Embedded C and C++ firmware

Apply this guidance to C and C++ components. For the keyboard's Rust RTIC application, follow [Daisy Seed RTIC](../daisy-seed-rtic/SKILL.md) and the project's Cargo manifest.

- Check the target MCU, board revision, clock tree, pin assignments and peripheral ownership against the hardware documentation and current firmware. Verify register fields and interrupt clearing sequences against the target reference manual and errata.
- Keep interrupt handlers bounded and nonblocking. Defer heavy work, handle overflow and errors, and protect shared state with appropriate synchronization. Use volatile access for memory-mapped registers. Shared data still needs synchronization.
- Respect the target's flash, RAM, stack, power and timing budgets. Check allocation bounds, floating-point support and watchdog behavior when relevant.
- Use the component's configured compiler, warnings and static checks. For timing-sensitive changes, verify latency, jitter and stack headroom under representative load when hardware is available. Report measured results separately from estimates and untested hardware behavior.
