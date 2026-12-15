//! Run from V2 with a fresh KiCad XML netlist. No hardware access.
use circuit_workbench::{
    electrical::KeyboardCircuit, fixture::Fixture, netlist::Graph, profiles, spice, Result,
};
use std::{env, fmt::Write, fs};
#[allow(dead_code)]
#[path = "../../keyboard_keyboard/code/src/constants.rs"]
mod constants;
#[allow(dead_code)]
#[path = "../../keyboard_keyboard/code/src/switch.rs"]
mod switch;
#[allow(dead_code)]
#[path = "../../keyboard_keyboard/code/src/velocity.rs"]
mod velocity;
use constants::{POT_MAP, SWITCH_MAP};
use switch::{ChannelFilter, SwitchEvent, SwitchState};

fn scan(c: &mut KeyboardCircuit, t: u64, m: u8, ch: u8) -> Result<u16> {
    let mut gpio = [0; 11];
    gpio[6] = u16::from(ch & 3) << 10;
    gpio[1] = u16::from(ch >> 2) << 4;
    gpio[2] = u16::from(m.saturating_sub(9)) << 8;
    let adc = [10, 15, 5, 7, 3, 11, 4, 19, 18, 17, 16, 14][if m < 9 {
        m as usize
    } else {
        9 + (m as usize - 9) / 2
    }];
    c.observe(t, &gpio)?;
    let uv = c.sample(t + 6000, adc, &gpio)?;
    Ok((f64::from(uv) * 4095. / 3_300_000.).round() as u16)
}
fn play(g: &Graph, stroke: u32, noise: i32) -> Result<(usize, usize, usize, String)> {
    let f = Fixture::parse(include_str!("../../circuits/fixtures/reference.fixture"))?;
    let mut c = KeyboardCircuit::new(g, &f)?;
    let mut keys = [SwitchState::new(); 100];
    let mut slow = [ChannelFilter::<4>::new(); 100];
    let mut fast = [ChannelFilter::<2>::new(); 100];
    let mut baseline = [0; 100];
    let mut events = [(0u32, 0u32, 0u8); 100];
    let mut stray = 0;
    for k in 1..=100 {
        c.set_microvolts(0, &format!("HE{k}"), 1_020_000)?;
    }
    // Ten staggered ten-key chords. Drive every idle sensor with the same disturbance.
    for ms in 1..=345u32 {
        let t = u64::from(ms) * 1_000_000;
        let disturbance = if (ms / 5) % 2 == 0 { noise } else { -noise };
        for k in 0..100 {
            let age = ms as i32 - 10 - 30 * (k / 10);
            let travel = age.min(18 - age).clamp(0, 6);
            let uv = 1_020_000 + disturbance - stroke as i32 * travel / 6;
            c.set_microvolts(t, &format!("HE{}", k + 1), uv as u32)?;
        }
        for (i, &(m, ch)) in SWITCH_MAP.iter().enumerate() {
            let raw = scan(&mut c, t + 100_000 + i as u64 * 8000, m, ch)?;
            if ms == 1 {
                baseline[i] = raw;
                slow[i].prime(raw);
                fast[i].prime(raw);
            }
            let age = ms as i32 - 10 - 30 * (i / 10) as i32;
            let e = &mut events[i];
            match keys[i].update(slow[i].feed(raw), fast[i].feed(raw), baseline[i], ms, i) {
                Some(SwitchEvent::NoteOn { velocity }) => {
                    if !(1..=18).contains(&age) || e.0 != 0 || velocity == 0 {
                        stray += 1;
                    }
                    e.0 = ms;
                    e.2 = velocity;
                }
                Some(SwitchEvent::NoteOff) => {
                    if e.0 == 0 || e.1 != 0 || age > 29 {
                        stray += 1;
                    }
                    e.1 = ms;
                }
                None => (),
                _ => unreachable!(),
            }
        }
    }
    let mut csv = String::from("sensor\tmux\tchannel\ton_ms\toff_ms\tvelocity\n");
    let mut paired = 0;
    for (i, (on, off, v)) in events.into_iter().enumerate() {
        let (m, ch) = SWITCH_MAP[i];
        writeln!(csv, "HE{}\tAM{}\t{ch}\t{on}\t{off}\t{v}", i + 1, m + 1)?;
        paired += usize::from(on > 0 && off > on);
    }
    Ok((
        paired,
        stray,
        keys.iter().filter(|s| !s.is_idle()).count(),
        csv,
    ))
}
fn main() -> Result<()> {
    let g = Graph::xml(&fs::read_to_string(env::args().nth(1).expect("KiCad XML"))?)?;
    let routes = profiles::keyboard_routes(&g)?;
    assert_eq!(routes.len(), 112);
    for (r, m, ch, _) in routes {
        let (mux, channel) = if let Some(n) = r.strip_prefix("HE") {
            assert_eq!(g.components[&r], "DRV5053RAQDBZR");
            SWITCH_MAP[n.parse::<usize>()? - 1]
        } else {
            let (d, c, _) = POT_MAP[r[2..].parse::<usize>()? - 1];
            (d + 9, c)
        };
        assert_eq!((m, ch), (format!("AM{}", mux + 1), channel as usize));
    }
    let mut report = String::new();
    let mut pots = KeyboardCircuit::new(
        &g,
        &Fixture::parse(include_str!("../../circuits/fixtures/reference.fixture"))?,
    )?;
    for (i, &(dec, ch, _)) in POT_MAP.iter().enumerate() {
        let t = i as u64 * 1_000_000;
        let name = format!("RV{}", i + 1);
        pots.set_microvolts(t, &name, 3_300_000)?;
        assert!(scan(&mut pots, t + 100_000, dec + 9, ch)? >= 4090);
        pots.set_microvolts(t + 200_000, &name, 0)?;
        assert!(scan(&mut pots, t + 300_000, dec + 9, ch)? <= 5);
    }
    writeln!(
        report,
        "{} routes verified, 12 pots swept high and low",
        112
    )?;
    for (label, stroke, noise, expected) in [
        ("nominal", 785714, 0, 100),
        ("pickup", 785714, 16000, 100),
        ("weak", 90000, 0, 0),
    ] {
        let (pairs, stray, stuck, table) = play(&g, stroke, noise)?;
        writeln!(
            report,
            "{label}: {pairs} paired transitions, {stray} stray, {stuck} stuck"
        )?;
        assert_eq!((pairs, stray, stuck), (expected, 0, 0));
        if label == "nominal" {
            fs::write("analysis/presses.tsv", table)?;
        }
    }
    for (a, b) in [
        ("A1.11", "R12.2"),
        ("R12.1", "J11.1"),
        ("R13.2", "J11.1"),
        ("R13.1", "J11.2"),
        ("J11.2", "A1.40"),
    ] {
        g.connected(a, b)?;
    }
    let deck=format!("V2 logic trigger\nVin pin 0 PULSE(0 3.3 1u 10n 10n 10u 30u)\nR12 pin trig {}\nR13 trig 0 {}\nRin trig 0 1meg\nClead trig 0 200p\n.end",g.value("R12")?,g.value("R13")?);
    let tr = spice::solve(&deck, "tran 10n 20u", &["time", "v(trig)"])?;
    let v = |t: f64| tr.vectors["v(trig)"][tr.vectors["time"].partition_point(|x| *x < t)];
    writeln!(
        report,
        "J11 high at 3 us {:.4} V, low at 14 us {:.4} V",
        v(3e-6),
        v(14e-6)
    )?;
    assert!(v(3e-6) > 3. && v(14e-6) < 0.1);
    println!("{report}");
    fs::write("analysis/virtual.txt", report)?;
    Ok(())
}
