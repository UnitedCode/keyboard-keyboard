# Is the click worth building?

**Keep the ten positions for prototyping. Test two actuators on one row before buying 1,000 for a run of 100.** The intended sensation is a short local impact at note onset. A motor cannot reproduce the change in finger force as a buckling spring gives way.

## What people liked

- The [Rapoo KX announcement](https://www.tweaktown.com/news/40729/rapoo-launches-the-kx-mechanical-keyboard-with-vibration-feedback/index.html) led to a useful distinction. [Tech Critter](https://www.tech-critter.com/unboxing-review-rapoo-kx-mechanical-keyboard/) liked the vibration on its **touch function row**. [An Inet customer](https://www.inet.se/produkt/6607092/rapoo-kx-e) liked the feel of touch but found it very different from a physical F-key. [PCWorld](https://www.pcworld.com/article/430904/rapoo-kx-review-the-mechanical-keyboard-enthusiasts-tiny-traveling-companion.html) reported missed rapid taps and trouble locating keys by touch. Those problems implicate the overall strip design. They do not establish an effect of vibration on sensing.
- [A pianist discussing Yamaha's N2](https://www.reddit.com/r/piano/comments/si0wa2/) liked the sensation of acoustic resonance reaching the fingers. That is an individual reaction to resonance, a different effect from a Model M click.
- In [a study of 11 players](https://avanzini.di.unimi.it/downloads/publications/fontana_smc15.pdf#page=6), roughly two thirds preferred vibration and a third went the other way. Amplified natural vibration did best overall. Synthetic vibration scored poorly for naturalness. A [related timing and dynamics study](https://research.unipd.it/handle/11577/3192483) found a subjective preference without a significant accuracy gain. Neither experiment tested our key action.

## What V2 can deliver

The [ARM replay](../arm.txt) recorded 30 zone triggers for 90 panel notes in nine chord groups. Notes in the same zone share one click and firmware keeps each zone quiet for 24 scan ticks after a hit. A rapid run across adjacent keys can feel different from a run crossing the middle of a row. The MIDI note path remains independent.

| 40 °C ambient, reduced cooling, 100 mW speaker | Internal W | Cavity °C |
|---|---:|---:|
| Drivers powered, no hits | 3.364 | 47.18 |
| Recorded chord triggers | 3.668 | 47.80 |
| Ten zones together, 15 ms every 24 ms | 4.538 | 49.56 |

[Model results](../rear/play.tsv) use a 252 ms repeating performance window for the chord trial. The idle comparison retains the drivers and converter. Removing hardware could save more. The ten-zone case is a deliberately severe load test. None of these simulations can establish whether the effect feels good.

## First player trial

1. Fit a left and right LRA to the actual black printed row support with representative mounting torque, keys, shell and speaker. For a two-driver fixture use a bench trigger. The current firmware [initializes all ten drivers](../firmware/src/clunk.rs) and can reject an incomplete set.
2. Scope the strobe, rail current, audio onset and local acceleration. Include braking in pulse energy. The per-zone model allows 150 mW for 15 ms and 3 mW at idle. Verify the [thermal limits](../rear/qualification.md) and [partial-touch Hall checks](README.md) including offset mounts before player trials.
3. Hide the setting and randomize silent motors, a single short local click, and a paired whole-row click. Match audio, velocity mapping and loudness. Use headphones first, then the speaker. Repeat single notes, fast same-zone runs, left/right trills, sustained chords with one new note and light touches near actuation.
4. Record each player's preferred setting, perceived location, delayed or doubled sensation, unwanted buzz and fatigue. Compare MIDI and line recordings for extra, lost or late notes and audible interference. Stop if a motor can trigger a note. Expand to the full keyboard only if the local click is repeatably preferred and remains clean. Keep an off option for players who prefer silence.
