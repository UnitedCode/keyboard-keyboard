//! Five strips, control deck, unified carrier.
use circuit_workbench::{Result, electrical::rc_pair, netlist::Graph};
use std::{env, fmt::Write, fs};
#[path = "firmware/src/constants.rs"]
#[allow(dead_code)]
mod constants;
use constants::*;
mod arm;
#[path = "firmware/src/corner.rs"]
mod corner;
mod magnetic;
mod monitor;
mod pack;
mod rails;
#[path = "rear/harness.rs"]
mod rear;
mod rotation;
mod speaker;
mod transient;
const CORNER: usize = 113;
const X: [usize; 8] = [13, 14, 15, 12, 1, 5, 2, 4];
#[derive(Default, Clone)]
struct Network {
    keys: [[usize; 8]; 15],
    pots: [[usize; 8]; 2],
    last: [f64; 5],
    harness_pf: f64,
}
fn pin(g: &Graph, p: impl AsRef<str>, net: &str) -> Result<()> {
    let p = p.as_ref();
    if g.net(p)? != net {
        return Err(format!("{p}: expected {net}, got {}", g.net(p)?).into());
    }
    Ok(())
}
fn mux(g: &Graph, m: usize, sel: &str, output: &str, cap: usize) -> Result<()> {
    assert_eq!(g.components[&format!("AM{m}")], "SN74LV4051APWR");
    for (p, n) in [
        (16, "+3V3"),
        (6, "GND"),
        (7, "GND"),
        (8, "GND"),
        (3, output),
    ] {
        pin(g, format!("AM{m}.{p}"), n)?;
    }
    for i in 0..3 {
        pin(g, format!("AM{m}.{}", 11 - i), &format!("{sel}{i}"))?;
    }
    pin(g, format!("C{cap}.1"), "+3V3")?;
    pin(g, format!("C{cap}.2"), "GND")?;
    assert_eq!(g.components[&format!("C{cap}")], "100n");
    Ok(())
}
fn connect(boards: &[Graph], cables: [usize; 5], reverse: bool) -> Result<Network> {
    let mut n = Network::default();
    let c = &boards[5];
    for i in 0..3 {
        pin(c, format!("A1.{}", 5 - i), &format!("ROW{i}"))?;
        pin(c, format!("A1.{}", 8 + i), &format!("SEL{i}"))?;
        pin(c, format!("A1.{}", 22 + i), &format!("BANK{i}"))?;
        mux(c, 16 + i, "ROW", &format!("BANK{i}"), 311 + i)?;
        for p in &X[5..] {
            pin(c, format!("AM{}.{p}", 16 + i), "GND")?;
        }
    }
    for (row, &socket) in cables.iter().enumerate() {
        let g = &boards[row];
        let j = 21 + socket;
        for (a, net) in [
            "GND", "+3V3", "+3V3", "GND", "SEL0", "SEL1", "SEL2", "GND", "ADC0", "ADC1", "ADC2",
            "GND",
        ]
        .iter()
        .enumerate()
        {
            pin(g, format!("J1.{}", a + 1), net)?;
            let contact = format!("J{j}.{}", if reverse { a + 1 } else { 12 - a });
            if (8..11).contains(&a) {
                c.connected(&contact, &format!("AM{}.{}", a + 8, X[socket]))?;
            } else {
                pin(c, contact, net)?;
            }
        }
        pin(g, "J1.MP", "GND")?;
        pin(c, format!("J{j}.MP"), "GND")?;
        for b in 0..3 {
            mux(g, b + 1, "SEL", &format!("ADC{b}"), 201 + b)?;
            for (ch, p) in X.iter().enumerate() {
                let name = g.net(&format!("AM{}.{p}", b + 1))?;
                if name == "GND" {
                    continue;
                }
                let k: usize = name
                    .strip_prefix("HE")
                    .ok_or("unknown mux source")?
                    .parse()?;
                if SWITCH_MAP[k - 1] != ((socket * 3 + b) as u8, ch as u8) {
                    return Err(format!("HE{k} is on the wrong ribbon/bank/slot").into());
                }
                assert_eq!(g.components[name], "XL40L");
                for (p, v) in [(1, "+3V3"), (2, name), (3, "GND")] {
                    pin(g, format!("{name}.{p}"), v)?;
                }
                for (i, v, val) in [(2 * k - 1, "+3V3", "100n"), (2 * k, name, "51p")] {
                    pin(g, format!("C{i}.1"), v)?;
                    pin(g, format!("C{i}.2"), "GND")?;
                    assert_eq!(g.components[&format!("C{i}")], val);
                }
                n.keys[3 * socket + b][ch] = k;
            }
        }
    }
    for (i, &(m, ch)) in SWITCH_MAP.iter().enumerate() {
        assert_eq!(n.keys[m as usize][ch as usize], i + 1);
    }
    for b in 0..2 {
        mux(c, 14 + b, "SEL", &format!("POT_ADC{b}"), 150 + b)?;
        pin(c, format!("A1.{}", 25 + b), &format!("POT_ADC{b}"))?;
        for (ch, p) in X.iter().enumerate() {
            let net = c.net(&format!("AM{}.{p}", 14 + b))?;
            if net == "GND" {
                continue;
            }
            if b == 1 && ch < 4 {
                assert_eq!(net, ["ENC_A", "ENC_B", "ENC_PUSH", "+3V3"][ch]);
                if ch < 3 {
                    pin(c, ["SW1.A", "SW1.B", "SW1.S1"][ch], net)?;
                    pin(c, format!("R{}.1", 14 + ch), net)?;
                    pin(c, format!("R{}.2", 14 + ch), "+3V3")?;
                    assert_eq!(c.components[&format!("R{}", 14 + ch)], "4.7k");
                }
                n.pots[b][ch] = CORNER + ch;
                continue;
            }
            let k: usize = net.strip_prefix("POT").ok_or("bad wiper")?.parse()?;
            for (p, v) in [(1, "+3V3"), (2, net), (3, "GND")] {
                pin(c, format!("RV{k}.{p}"), v)?;
            }
            assert_eq!(c.components[&format!("RV{k}")], "10k linear");
            n.pots[b][ch] = k;
        }
    }
    for (i, &(b, ch, _)) in POT_MAP.iter().enumerate() {
        assert_eq!(n.pots[b as usize - 4][ch as usize], i + 1);
    }
    for p in ["SW1.C", "SW1.S2", "SW1.MP"] {
        pin(c, p, "GND")?;
    }
    assert_eq!(c.components["SW1"], "EC11E18244AU");
    assert_eq!(n.pots[1][..4], [113, 114, 115, 116]);
    assert_eq!(n.keys[0][7], 0);
    Ok(n)
}
impl Network {
    // Each source has recovered during the rest of the frame. Retain the previous bank voltage.
    fn sample(
        &mut self,
        row: usize,
        sel: usize,
        bank: usize,
        dt: f64,
        source: impl FnOnce(usize) -> f64,
    ) -> f64 {
        let v = if bank < 3 {
            let k = self.keys[3 * row + bank][sel];
            if k == 0 {
                0.
            } else {
                let s = source(k);
                rc_pair(
                    s,
                    self.last[bank],
                    s,
                    1000.,
                    200.,
                    51e-12,
                    (70. + self.harness_pf + 10. * row as f64) * 1e-12,
                    dt,
                )
                .1
            }
        } else {
            let k = self.pots[bank - 3][sel];
            if k >= CORNER {
                let v = if k == CORNER + 3 { 3.3 } else { source(k) };
                v + (self.last[bank] - v) * (-dt / (4800. * (125. + self.harness_pf) * 1e-12)).exp()
            } else {
                let s = if k == 0 { 0. } else { source(k + 100) };
                s + (self.last[bank] - s) * (-dt / (2600. * (50. + self.harness_pf) * 1e-12)).exp()
            }
        };
        self.last[bank] = v;
        v
    }
}
fn main() -> Result<()> {
    let dir = env::args().nth(1).ok_or("missing export directory")?;
    let boards = (1..=7)
        .map(|i| Graph::xml(&fs::read_to_string(format!("{dir}/n{i}.xml"))?))
        .collect::<Result<Vec<_>>>()?;
    let cables = [0, 1, 2, 3, 4];
    let n = connect(&boards, cables, false)?;
    let rear_report = rear::verify(&boards[5], &boards[6])?;
    magnetic::check(&boards[5], [0, 1, 2, 3, 4, 5, 6, 7, 8, 9])?;
    magnetic::bus(&boards[5])?;
    assert!(magnetic::check(&boards[5], [1, 0, 2, 3, 4, 5, 6, 7, 8, 9]).is_err());
    assert!(magnetic::check(&boards[5], [2, 1, 0, 3, 4, 5, 6, 7, 8, 9]).is_err());
    assert!(connect(&boards, cables, true).is_err());
    assert!(connect(&boards, [1, 0, 2, 3, 4], false).is_err());
    let card = &boards[6];
    assert_eq!(card.components["A1"], "Seed3");
    assert_eq!(card.components["J32"], "SEED_ISOLATE");
    assert!(!card.components.contains_key("U31") && !card.components.contains_key("C31"));
    for p in ["J32.2", "A1.39"] {
        pin(card, p, "VIN")?;
    }
    for p in [
        "J32.1", "U60.6", "J62.1", "C32.1", "U32.1", "U32.8", "C33.1", "C35.1",
    ] {
        pin(card, p, "RUN")?;
    }
    for p in ["J33.1", "U32.4", "R31.2", "C34.2", "C36.2", "C37.1"] {
        pin(card, p, "DECK_REG")?;
    }
    for p in ["U32.5", "R31.1", "R32.2"] {
        pin(card, p, "DECK_FB")?;
    }
    assert_eq!(card.components["U32"], "TPSM83101SIUR");
    for (part, value) in [
        ("C33", "22u"),
        ("C35", "22u"),
        ("C34", "47u"),
        ("C36", "47u"),
        ("C37", "47u"),
        ("R31", "93.1k"),
        ("R32", "10k"),
    ] {
        assert_eq!(card.components[part], value);
    }
    assert!((0.5 * (1. + card.value("R31")? / card.value("R32")?) - 5.155).abs() < 1e-6);
    for p in [
        "J33.2", "C32.2", "U32.2", "U32.3", "U32.6", "U32.7", "C33.2", "C35.2", "C34.1", "C36.1",
        "C37.2", "R32.1",
    ] {
        pin(card, p, "GND")?;
    }
    // The controller retains its local VIN name. Only the J33 harness feeds that rail.
    pin(&boards[5], "J8.1", "VIN")?;
    pin(card, "J31.39", "unconnected-(J31-Pin_39-Pad39)")?;
    assert_eq!(card.nets[card.net("J31.39")?].len(), 1);
    let map = harness(&boards[5], &boards[6], false)?;
    assert!(harness(&boards[5], &boards[6], true).is_err());
    fs::write("segmented/sidecar/harness.tsv", map)?;
    bench(n.clone(), &boards[5], rear_report)?;
    transient::run(card, &boards[5])?;
    rails::check(&boards[..5])?;
    if let Some(elf) = env::args().nth(2) {
        if elf == "--monitor" {
            return monitor::replay(&boards[5]);
        }
        let mut loaded = n;
        loaded.harness_pf = 60.;
        return arm::run(loaded, &elf);
    }
    magnetic::screen(n)
}

mod power;
#[path = "../../keyboard_keyboard/code/src/switch.rs"]
#[allow(dead_code)]
mod switch;
#[path = "../../keyboard_keyboard/code/src/velocity.rs"]
#[allow(dead_code)]
mod velocity;
fn screen(mut n: Network, stroke: f64, noise: f64, isolated: bool) -> Result<String> {
    use switch::{ChannelFilter, SwitchEvent, SwitchState};
    let mut key = [SwitchState::new(); 100];
    let mut slow = [ChannelFilter::<4>::new(); 100];
    let mut fast = [ChannelFilter::<2>::new(); 100];
    let mut baseline = [0; 100];
    let mut on = [0; 100];
    let mut off = [0; 100];
    let mut vel = [0; 100];
    let start = |i: usize| 10 + 30 * (if isolated { i } else { i % 10 }) as i32;
    let mut counts = [0; 100];
    for t in 1..=start(99) + 30 {
        let pickup = if (t / 5) % 2 == 0 { noise } else { -noise };
        for s in 0..8 {
            for r in 0..5 {
                for b in 0..3 {
                    let v = n.sample(r, s, b, f64::from(SETTLE_US) * 1e-6, |k| {
                        let age = t - start(k - 1);
                        2.18 + pickup - stroke * f64::from(age.min(18 - age).clamp(0, 6)) / 6.
                    });
                    let k = n.keys[3 * r + b][s];
                    if k != 0 {
                        counts[k - 1] = (v * 4095. / 3.3).round() as u16;
                    }
                }
            }
        }
        for (i, &raw) in counts.iter().enumerate() {
            if t == 1 {
                baseline[i] = raw;
                slow[i].prime(raw);
                fast[i].prime(raw);
                assert!(key[i].set_calibration(velocity::SWITCH_CALIBRATIONS[i]));
            }
            let age = t - start(i);
            match key[i].update(
                slow[i].feed(raw),
                fast[i].feed(raw),
                baseline[i],
                t as u32,
                i,
            ) {
                Some(SwitchEvent::NoteOn { velocity }) => {
                    assert!(on[i] == 0 && velocity > 0 && (1..=18).contains(&age));
                    on[i] = t;
                    vel[i] = velocity;
                }
                Some(SwitchEvent::NoteOff) => {
                    assert!(off[i] == 0 && on[i] > 0 && age <= 29);
                    off[i] = t;
                }
                None => (),
                _ => unreachable!(),
            }
        }
    }
    let mut trace = String::from("sensor\trow\tbank\tselect\ton_ms\toff_ms\tvelocity\n");
    for (i, &(m, s)) in SWITCH_MAP.iter().enumerate() {
        assert!(key[i].is_idle());
        if stroke > 0.2 {
            assert!(on[i] > 0 && off[i] > on[i]);
        } else {
            assert_eq!((on[i], off[i]), (0, 0));
        }
        writeln!(
            trace,
            "HE{}\t{}\t{}\t{s}\t{}\t{}\t{}",
            i + 1,
            m / 3 + 1,
            m % 3,
            on[i],
            off[i],
            vel[i]
        )?;
    }
    Ok(trace)
}
fn bench(mut n: Network, g: &Graph, mut report: String) -> Result<()> {
    use circuit_workbench::spice;
    report.push_str("6 core netlists, 5 ribbons, swapped sockets and reversed wiring rejected.\n");
    for (label, stroke, noise, single) in [
        ("individual", 0.359676, 0., true),
        ("chords", 0.359676, 0., false),
        ("pickup", 0.359676, 0.016, false),
        ("weak", 0.09, 0., false),
    ] {
        let table = screen(n.clone(), stroke, noise, single)?;
        if label == "pickup" {
            fs::write("segmented/presses.tsv", table)?;
        }
        writeln!(
            report,
            "{label}   {} paired, zero stray or stuck transitions",
            if stroke > 0.2 { 100 } else { 0 }
        )?;
    }
    let mut remote = n.clone();
    remote.harness_pf = 60.;
    for (stroke, noise) in [
        (0.01895 * 17.46 * 0.95, 0.016),
        (0.02225 * 17.46 * 1.05, 0.016),
        (0.359676, 0.),
        (0.359676, 0.016),
        (0.09, 0.),
    ] {
        screen(remote.clone(), stroke, noise, false)?;
    }
    writeln!(
        report,
        "Remote Seed, J31 verified, reversed harness rejected, +60 pF per return. Chords, gain endpoints with ±5% field variation and pickup each 100 paired, weak 0, no strays or stuck keys."
    )?;
    n.harness_pf = 60.;
    fs::write("segmented/rotation.tsv", rotation::sweep(n.clone()))?;
    for (i, &(b, s, _)) in POT_MAP.iter().enumerate() {
        for v in [3.3, 0., 1.65, 0.] {
            let actual = n.sample(0, s as usize, b as usize - 1, 10e-6, |k| {
                assert_eq!(k, 101 + i);
                v
            });
            assert!((actual - v).abs() < 0.001);
        }
    }
    writeln!(
        report,
        "All 12 pot routes within 1 mV at high, low and center."
    )?;
    for (a, b) in [
        ("A1.11", "R12.2"),
        ("R12.1", "J11.1"),
        ("R13.2", "J11.1"),
        ("R13.1", "J11.2"),
        ("J11.2", "A1.40"),
        ("R9.1", "A1.18"),
        ("R10.1", "A1.19"),
        ("R9.2", "R10.2"),
        ("R9.2", "C304.1"),
        ("C304.2", "U3.3"),
        ("C305.2", "U3.4"),
        ("C305.1", "A1.40"),
        ("U3.8", "J9.1"),
        ("U3.5", "J9.2"),
        ("U3.6", "J8.1"),
        ("U3.7", "J8.2"),
        ("U3.1", "J10.2"),
        ("J10.2", "R11.2"),
        ("R11.1", "J8.2"),
        ("J10.1", "J8.1"),
        ("J8.1", "A1.39"),
        ("J8.2", "A1.40"),
        ("J3.4", "A1.12"),
        ("J3.3", "A1.13"),
        ("A1.14", "R8.1"),
        ("J5.4", "R8.2"),
        ("R7.2", "J5.2"),
        ("R7.1", "U4.3"),
        ("J4.2", "R4.1"),
        ("R4.2", "U2.2"),
        ("J4.4", "U2.3"),
        ("U2.6", "A1.15"),
        ("U2.8", "J8.1"),
        ("U2.5", "J8.2"),
        ("R5.1", "A1.15"),
        ("R5.2", "U4.3"),
    ] {
        g.connected(a, b)?;
    }
    for (p, net) in [
        ("A1.38", "unconnected-(A1-3V3_D-Pad38)"),
        ("U4.1", "VIN"),
        ("U4.2", "GND"),
        ("U4.3", "+3V3"),
        ("C314.1", "VIN"),
        ("C315.1", "+3V3"),
        ("C314.2", "GND"),
        ("C315.2", "GND"),
        ("A1.40", "GND"),
        ("J8.1", "VIN"),
        ("J9.1", "BTL_N"),
        ("J9.2", "BTL_P"),
        ("U3.1", "AMP_ENABLE"),
        ("J3.1", "+3V3"),
        ("J3.2", "GND"),
    ] {
        pin(g, p, net)?;
    }
    assert_eq!(g.nets[g.net("A1.38")?].len(), 1);
    for (part, val) in [("U4", "TSR_1-2433"), ("C314", "10u"), ("C315", "10u")] {
        assert_eq!(g.components[part], val);
    }
    writeln!(
        report,
        "U60 RUN to Seed3 via J32 shunt and directly to U32. J62 to S13 to J40 only. U32 regulates J33 to 5.155 V nominal for J8, U4 to external 3.3 V loads. J31 pins 38/39 excluded."
    )?;
    let mut encoder = corner::Encoder::default();
    let mut presses = 0;
    let mut steps = vec![];
    for (state, duration) in [
        (0, 20),
        (1, 1),
        (0, 3),
        (1, 4),
        (3, 4),
        (2, 4),
        (0, 4),
        (2, 4),
        (3, 4),
        (1, 4),
        (0, 4),
        (3, 5),
        (0, 5),
        (4, 3),
        (0, 8),
        (4, 50),
        (0, 15),
    ] {
        for _ in 0..duration {
            let mut inputs = [0; 8];
            for (s, v) in inputs.iter_mut().enumerate().take(4) {
                *v = (n.sample(0, s, 4, 10e-6, |k| {
                    if state & (1 << (k - CORNER)) != 0 {
                        0.
                    } else {
                        3.3
                    }
                }) * 4095.
                    / 3.3)
                    .round() as u16;
            }
            assert!(corner::rails_valid(inputs[3], 0));
            let (step, push) = encoder.sample(&inputs);
            if step != 0 {
                steps.push(step);
            }
            presses += usize::from(push);
        }
    }
    assert_eq!(steps, [1, 1, -1, -1]);
    assert_eq!(presses, 1);
    for (hi, lo) in [(0, 0), (2048, 2048), (4095, 4095), (3600, 0)] {
        assert!(!corner::rails_valid(hi, lo));
    }
    writeln!(
        report,
        "EC11 remote, bounce and invalid jumps, steps {steps:?}, {presses} panic. Four invalid rail patterns rejected."
    )?;
    let deck = format!(
        "V2 trigger\nVin pin 0 PULSE(0 3.3 1u 10n 10n 10u 30u)\nR12 pin trig {}\nR13 trig 0 {}\nRin trig 0 1meg\nClead trig 0 200p\n.end",
        g.value("R12")?,
        g.value("R13")?
    );
    let tr = spice::solve(&deck, "tran 10n 20u", &["time", "v(trig)"])?;
    let v = |t: f64| tr.vectors["v(trig)"][tr.vectors["time"].partition_point(|x| *x < t)];
    assert!(v(3e-6) > 3. && v(14e-6) < 0.1);
    writeln!(
        report,
        "J11 pulse into 1 MΩ and 200 pF, {:.4} V high, {:.4} V low",
        v(3e-6),
        v(14e-6)
    )?;
    assert_eq!(g.components["J9"], "EXT 8R BTL");
    assert_eq!(g.components["U3"], "PAM8302AADCR");
    let ohms = speaker::OHMS;
    for (mode, right, gain) in [
        ("mono", 1., 15.),
        ("opposed", -1., 15.),
        ("shutdown", 1., 0.),
    ] {
        let deck = format!(
            "Seed monitor, linear differential model
Vl l 0 SIN(0 1.41421356 440)
Er r 0 l 0 {right}
R9 l sum {}
R10 r sum {}
C304 sum p {}
C305 0 n {}
Rp p 0 10k
Rn n 0 10k
Ep pos 0 p n {}
En neg 0 n p {}
Rsp pos neg {ohms}
.end",
            g.value("R9")?,
            g.value("R10")?,
            g.value("C304")?,
            g.value("C305")?,
            gain / 2.,
            gain / 2.
        );
        let tr = spice::solve(&deck, "tran 5u 75m", &["time", "v(pos)", "v(neg)"])?;
        let ts = &tr.vectors["time"];
        let mut energy = 0.;
        for (i, dt) in ts.windows(2).enumerate() {
            if dt[0] >= 0.05 {
                energy +=
                    (dt[1] - dt[0]) * (tr.vectors["v(pos)"][i] - tr.vectors["v(neg)"][i]).powi(2);
            }
        }
        let watts = energy / 0.025 / ohms;
        if mode == "mono" {
            assert!((0.033..0.034).contains(&watts))
        } else {
            assert!(watts < 1e-8);
        }
        writeln!(
            report,
            "J9 {mode}, 440 Hz, 1 Vrms per channel, {ohms} Ω differential load, {watts:.5} W"
        )?;
    }
    fs::write("segmented/power.tsv", monitor::input::sweep())?;
    println!("{report}");
    fs::write("segmented/virtual.txt", report)?;
    Ok(())
}

// The Seed3 carrier replaces the module at the deck's A1 pattern.
fn harness(deck: &Graph, carrier: &Graph, reverse: bool) -> Result<String> {
    let mut map = String::from("J31\tdeck_A1_pad\tseed_pin\tnet\n");
    let mut wires = 0;
    for i in 1..=40 {
        let dest = if reverse { 41 - i } else { i };
        let a = format!("A1.{i}");
        let b = format!("J31.{i}");
        let name = deck.net(&format!("A1.{dest}"))?;
        let unused = name.starts_with("unconnected-");
        if i == 39 {
            writeln!(map, "39\t-\t39\tJ31 isolated, deck powered via J33 to J8")?;
            continue;
        }
        if i == 38 {
            pin(deck, &a, "unconnected-(A1-3V3_D-Pad38)")?;
            pin(carrier, &a, "unconnected-(A1-3V3_D-Pad38)")?;
            pin(carrier, &b, "unconnected-(J31-Pin_38-Pad38)")?;
            for pad in [&a, &b] {
                assert_eq!(carrier.nets[carrier.net(pad)?].len(), 1);
            }
            writeln!(map, "38\t-\t38\tSeed 3V3 isolated from J31, no wire")?;
            continue;
        }
        if matches!(i, 16 | 17) {
            if !unused || !carrier.net(&b)?.starts_with("unconnected-") {
                return Err("line inputs must stay on the carrier".into());
            }
            carrier.connected(&a, if i == 16 { "J80.T" } else { "J80.R1" })?;
            writeln!(map, "{i}\t-\t{i}\tLine input from J80 only")?;
            continue;
        }
        if matches!(i, 36 | 37) {
            let (net, pad) = if i == 36 {
                ("USB_DM", 7)
            } else {
                ("USB_DP", 6)
            };
            if !unused || !carrier.net(&b)?.starts_with("unconnected-") {
                return Err("USB pair must bypass J31 and deck".into());
            }
            pin(carrier, &a, net)?;
            carrier.connected(&a, &format!("J60.A{pad}"))?;
            assert_eq!(carrier.nets[net].len(), 4);
            writeln!(map, "{i}\t-\t{i}\t{net} via J60.A{pad} only - no J31 wire")?;
            continue;
        }
        if unused {
            for p in [&a, &b] {
                let net = carrier.net(p)?;
                if !net.starts_with("unconnected-") || carrier.nets[net].len() != 1 {
                    return Err("harness uses an NC pin".into());
                }
            }
            writeln!(map, "{i}\t-\t-\tNC")?;
        } else {
            pin(carrier, &a, name)?;
            carrier.connected(&a, &b)?;
            writeln!(map, "{i}\t{dest}\t{i}\t{name}")?;
            wires += 1;
        }
    }
    assert_eq!(wires, 23);
    Ok(map)
}
