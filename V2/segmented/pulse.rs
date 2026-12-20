// Repeat the performance through thermal equilibrium. Integrate exactly over
// strobe boundaries, including pulses wrapping into the next period.
use super::*;
#[path = "rear/usb_power.rs"]
pub mod rear;
type Edge = (u64, usize);
fn cycle(edges: &[Edge], period: u64, width: u64) -> Vec<(u16, f64)> {
    let mut times = vec![period, 2 * period];
    let mut repeated = vec![];
    for &(t, z) in edges {
        assert!(t < period && z < 10);
        repeated.push((t, z));
        repeated.push((period + t, z));
        times.extend([period + t, period + (t + width * 1_000_000) % period]);
    }
    times.sort_unstable();
    times.dedup();
    let active = times
        .windows(2)
        .map(|t| {
            let mask = active_mask(&repeated, t[0], t[1], width);
            (mask, (t[1] - t[0]) as f64 / period as f64)
        })
        .collect::<Vec<_>>();
    assert!((active.iter().map(|v| v.1).sum::<f64>() - 1.).abs() < 1e-9);
    active
}
fn performance(file: &str) -> Vec<Edge> {
    let mut events = events(&fs::read_to_string(file).unwrap());
    let start = events[0].0;
    for e in &mut events {
        e.0 -= start;
    }
    assert!((223_000_000..227_000_000).contains(&events.last().unwrap().0));
    events
}
pub fn run(stimulus: &str, audio: f64) {
    let mut corners=String::from("pattern\tPH_V\tboost_V\teta\tpack_DC_ohm\tPH_A\tguard_margin_mA\tmin_OCV_V\tmean_W\tair_C\tpack_C\tIC_C\tload_gate\n");
    let mut qualified_trials = 0;
    let mut study = String::from(
        "pattern\taudio_W\tskin_to_floor_K_per_W\tPH_peak_A\tmean_W\tair_C\tpack_C\tIC_C\tgate\n",
    );
    let mut table=String::from("pattern\tkit\twidth_ms\tperiod_ms\tpeak_active\tmean_active\thottest_duty\tpeak_PH_A\tJ8_V\tmean_W\tair_C\tcell_C\thottest_LRA_C\tpeak_IC_C\tgate\n");
    let arm = performance("arm.txt");
    timing(&arm);
    // Matched five-motor comparison. Collapse each row's two sides into
    // one driver with the same refractory period and the original logic load.
    let mut single = vec![];
    let mut available = [0; 5];
    for &(t, z) in &arm {
        let r = z / 2;
        if t >= available[r] {
            single.push((t, r));
            available[r] = t + 24_000_000;
        }
    }
    assert_eq!(single.len(), 21);
    let fault = performance("moving.txt");
    let all: Vec<_> = (0..10).map(|z| (0, z)).collect();
    for (name, period, events) in [
        ("one_note_10Hz", 100, vec![(0, 0)]),
        ("alternate_20Hz", 100, vec![(0, 0), (50_000_000, 1)]),
        ("two_sides_10Hz", 100, vec![(0, 0), (0, 1)]),
        ("ten_keys_10Hz", 100, all.clone()),
        ("five_control", 252, single),
        ("arm_chords", 252, arm),
        ("fault_chords", 252, fault),
        ("lockout_limit", 24, all),
    ] {
        let channels = if name == "five_control" { 5 } else { 10 };
        let logic = LOGIC_A * channels as f64 / 10.;
        for width in [10, 15, 20, 30, 50, 80] {
            let pulses = cycle(&events, period * 1_000_000, width);
            let mut trials = vec![];
            if stimulus == "design" && width == 15 && matches!(name, "arm_chords" | "lockout_limit")
            {
                for out in [4.8, 5., 5.2] {
                    for eta in [0.85, 0.88, ETA, 0.95] {
                        for r in [0.1, CORE_R, 0.15, 0.2] {
                            for voltage in [3.7, FLOOR_V] {
                                trials.push((Kit::Weak, out, eta, r, voltage, true));
                            }
                        }
                    }
                }
            }
            for kit in [
                Kit::Stock,
                Kit::Weak,
                Kit::PadOnly,
                Kit::Blocked,
                Kit::Suspended,
            ] {
                trials.push((kit, 4.8, ETA, CORE_R, FLOOR_V, false));
            }
            for (kit, out, eta, r, voltage, sweep) in trials {
                let feed = supply(out);
                let rail = feed.solve(branch(audio, logic), 1.65);
                let p = rail.pack * out;
                let mut w = budget(feed, audio, logic, 0.05, power::BANK, 1.);
                let mut duties = [0.; 10];
                let mut maximum = 0;
                let mut ipeak = 0_f64;
                let mut mean = 0.;
                let mut guard = 0.;
                // Start with the continuous selector demand on the deck.
                w[DECK] += w[LRA];
                w[LRA] = 0.;
                for &(mask, weight) in &pulses {
                    for (z, d) in duties.iter_mut().enumerate() {
                        if mask & (1 << z) != 0 {
                            *d += weight;
                        }
                    }
                    let n = mask.count_ones() as usize;
                    let direct = ACTIVE_W * n as f64 + IDLE_W * (channels - n) as f64;
                    let i = input(voltage, p / eta + direct);
                    if channels == 10 && eta == ETA && voltage == FLOOR_V {
                        assert!((i - concurrent(p, n)).abs() < 1e-9);
                    }
                    let motor = 1.2 * 0.080 * n as f64;
                    maximum = maximum.max(n);
                    ipeak = ipeak.max(i);
                    mean += weight * (voltage + r * i) * i;
                    w[CELL] += weight * r * i * i;
                    guard += weight * INPUT_R * i * i;
                    w[LRA] += weight * motor;
                    w[DECK] += weight * (direct - motor);
                }
                let q = p * (1. / eta - 1.) + guard;
                let mut m = Model::build(kit, true);
                if channels == 10 {
                    m.link(LRA, KEYS, 125. / 5.);
                }
                m.link(AIR, BASE, 165.);
                w[AIR] += q * 65. / 165.;
                w[BASE] += q * 100. / 165.;
                assert!((w.iter().sum::<f64>() - mean).abs() < 1e-7);
                let hottest = duties.into_iter().fold(0., f64::max);
                let count = duties.iter().sum::<f64>();
                let assess = |model: &Model| {
                    let mut t = model.steady(w).map(|v| v + 40.);
                    let tb = (65. * t[AIR] + 100. * t[BASE] + q * 6500.) / 165.;
                    let ic = peak(t).max(tb);
                    // Equal frame temperature, separate winding rise for the busiest motor.
                    t[LRA] = t[KEYS] + hottest * 125. * 1.2 * 0.080;
                    let ok = passes(t)
                        && ic < 85.
                        && rail.vin >= 4.25
                        && (5.0..=5.25).contains(&rail.j8)
                        && rail.pack <= 1.25
                        && rail.output <= 0.8
                        && voltage + ipeak * r < 4.2
                        && ipeak < GUARD_MIN;
                    (t, ic, ok)
                };
                if kit == Kit::Suspended
                    && width == 15
                    && matches!(name, "arm_chords" | "lockout_limit")
                {
                    let mut previous = 0.;
                    for resistance in [5., 10., 15., 20., 25., 35., 50., 80., f64::INFINITY] {
                        let mut cradle = Model {
                            g: m.g,
                            outside: m.outside,
                        };
                        cradle.link(SKIN, PATCH, resistance);
                        let (t, ic, ok) = assess(&cradle);
                        assert!(t[CELL] > previous);
                        previous = t[CELL];
                        if resistance == 10. {
                            assert!(ok);
                        }
                        if resistance.is_infinite() {
                            assert!(!ok && t[CELL] > 55.);
                        }
                        writeln!(study,"{name}\t{audio:.5}\t{resistance}\t{ipeak:.4}\t{mean:.3}\t{:.2}\t{:.2}\t{ic:.2}\t{}",t[AIR],t[CELL],if ok{"pass"}else{"hold"}).unwrap();
                    }
                }
                let (t, ic, ok) = assess(&m);
                if sweep {
                    writeln!(corners,"{name}\t{voltage}\t{out}\t{eta}\t{r}\t{ipeak:.4}\t{:.1}\t{:.3}\t{mean:.3}\t{:.2}\t{:.2}\t{ic:.2}\t{}",(GUARD_MIN-ipeak)*1000.,voltage+ipeak*r,t[AIR],t[CELL],if ok{"pass"}else{"hold"}).unwrap();
                    // Lower voltage trials deliberately ignore the early cutoff.
                    if voltage == FLOOR_V && r <= CORE_R {
                        assert!(ok, "{name} {out} {eta} {r}");
                        qualified_trials += 1;
                    }
                    if name == "lockout_limit"
                        && voltage == FLOOR_V
                        && eta == ETA
                        && out == 4.8
                        && r >= 0.15
                    {
                        assert!(!ok && t[CELL] > 55.);
                    }
                    continue;
                }
                if width == 15 && matches!(kit, Kit::Stock | Kit::Weak) {
                    assert!(ok, "{name}");
                }
                if name == "lockout_limit" && width >= 24 && kit == Kit::Weak {
                    assert!(!ok);
                }
                writeln!(table,"{name}\t{kit:?}\t{width}\t{period}\t{maximum}\t{count:.3}\t{hottest:.3}\t{ipeak:.4}\t{:.4}\t{mean:.4}\t{:.2}\t{:.2}\t{:.2}\t{ic:.2}\t{}",rail.j8,t[AIR],t[CELL],t[LRA],if ok{"pass"}else{"hold"}).unwrap();
            }
        }
    }
    fs::write(format!("battery/cradle-{stimulus}.tsv"), study).unwrap();
    if stimulus == "design" {
        assert_eq!(qualified_trials, 48);
        fs::write("battery/flat-corners.tsv", corners).unwrap();
        fs::write("battery/pulses.tsv", table).unwrap();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn wrapped_intervals_and_coincident_strikes() {
        let pulses = cycle(&[(95_000_000, 2), (0, 2), (0, 3)], 100_000_000, 15);
        let count = pulses
            .iter()
            .map(|(m, f)| m.count_ones() as f64 * f)
            .sum::<f64>();
        assert!((count - 0.35).abs() < 1e-9);
        assert!(pulses.iter().any(|p| p.0 == 12));
    }
    #[test]
    fn each_physical_key_maps_to_nearest_side() {
        include_zones::check();
    }
    mod include_zones {
        include!("firmware/src/zones.rs");
        pub fn check() {
            let mut count = [0; 10];
            for row in include_str!("case/routes.tsv").lines().skip(1) {
                let p: Vec<_> = row.split('\t').collect();
                let k = p[0].parse::<usize>().unwrap();
                let x = p[2].parse::<f64>().unwrap();
                let l = p[3].parse::<f64>().unwrap();
                let r = p[4].parse::<f64>().unwrap();
                let z = ZONE[k - 1] as usize;
                assert_eq!(z / 2 + 1, p[1].parse::<usize>().unwrap());
                assert_eq!(z % 2, usize::from(2. * x > l + r));
                if !(71..=80).contains(&k) {
                    count[z] += 1;
                }
            }
            assert_eq!(count.iter().sum::<i32>(), 90);
            assert!(count.into_iter().all(|n| n > 0));
        }
    }
}

fn timing(arm: &[Edge]) {
    let mut svg = String::from(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="1160" height="578" viewBox="0 0 1160 578">
<rect width="1160" height="578" fill="#f7f6f0"/><g font-family="Arial" fill="#142f36">
<text x="44" y="55" font-size="32" font-weight="bold">Keyboard Keyboard   /   Which motors fired?</text>
<text x="44" y="89" font-size="18">Nine ten-note chords   ·   Edges from the virtual ARM run   ·   Bar lengths assume 15 ms of drive</text>
<rect x="863" y="34" width="18" height="18" rx="3" fill="#0b756c"/><text x="890" y="49" font-size="18">Left</text>
<rect x="958" y="34" width="18" height="18" rx="3" fill="#645095"/><text x="985" y="49" font-size="18">Right</text>"##,
    );
    for r in 0..5 {
        let y = 157 + r * 70;
        writeln!(svg,r##"<text x="44" y="{}" font-weight="bold" font-size="18">Row {}</text><rect x="120" y="{y}" width="970" height="58" fill="#e5ebe7"/>"##,y+35,r+1).unwrap();
    }
    let x = |ms: f64| 120. + ms * 970. / 252.;
    for j in 0..9 {
        let x = x((j * 28) as f64);
        let n = arm
            .iter()
            .filter(|(t, _)| (*t + 3_000_000) / 28_000_000 == j)
            .count();
        writeln!(svg,r##"<path stroke="#becdc5" d="M{x} 149v348"/><text x="{x}" y="136" font-size="16">{n} active</text><text x="{x}" y="524" font-size="15">{} ms</text>"##,j*28).unwrap();
    }
    for &(ns, z) in arm {
        let left = x(ns as f64 / 1e6);
        let y = 162 + z / 2 * 70 + z % 2 * 26;
        let color = if z % 2 == 0 { "#0b756c" } else { "#645095" };
        writeln!(
            svg,
            r#"<rect x="{left:.2}" y="{y}" width="57.74" height="22" rx="4" fill="{color}"/>"#
        )
        .unwrap();
    }
    writeln!(svg,r#"<text x="44" y="559" font-size="17">90 Note Ons   ·   {} motor triggers   ·   Simultaneous strikes in one zone share a click.</text></g></svg>"#,arm.len()).unwrap();
    fs::write("battery/timing.svg", svg).unwrap();
}
