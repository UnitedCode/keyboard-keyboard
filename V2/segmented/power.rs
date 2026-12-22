//! Steady-state power balance for the two supply branches. SI units.
//! Converter efficiencies and cooling are test assumptions, not measured specifications.
use std::fmt::Write;
pub const TARGET: f64 = 5.155;
// XL40L 1 mA max at 25 C plus 20% qualification allowance.
pub const SENSOR_A: f64 = 0.0012;
pub const PACK_ETA: f64 = 0.90;
pub const BANK: f64 = 100. * SENSOR_A;
pub fn previous(branch: f64) -> f64 {
    branch + 3.3 * (0.36 - BANK) / 0.80
}
pub const FLOOR: f64 = 4.75;
pub const MAXIMUM: f64 = 5.5;
const SET_ERROR: f64 = 0.020; // allocation for load and line regulation beyond reference error
pub fn setpoint(corner: f64) -> f64 {
    // R31 and R32 independent opposing tolerance + temperature budgets.
    let delta = 0.0025 * corner;
    (0.500 + 0.005 * corner) * (1. + 9.31 * (1. + delta) / (1. - delta)) + corner * SET_ERROR
}
#[derive(Clone, Copy)]
pub struct Feed {
    pub supply: f64,
    pub leads: f64,
    pub diode: f64,
    pub copper: f64,
    pub loop_r: f64,
    pub target: f64,
    pub efficiency: f64,
}
pub const PLAY: Feed = Feed {
    supply: 5.,
    leads: 0.060,
    diode: 0.079,
    copper: 0.025,
    loop_r: 0.050,
    target: TARGET,
    efficiency: 0.94,
};
pub const STRESS: Feed = Feed {
    supply: 5.,
    leads: 0.085,
    diode: 0.135,
    copper: 0.040,
    loop_r: 0.060,
    target: TARGET,
    efficiency: 0.90,
};
pub const LOW: Feed = Feed {
    supply: 4.75,
    ..STRESS
};
pub struct Rails {
    pub vin: f64,
    pub j8: f64,
    pub pack: f64,
    pub output: f64,
    pub u32_loss: f64,
    pub u31_loss: f64,
    pub j32: f64,
}
impl Feed {
    pub fn solve(self, branch: f64, cpu: f64) -> Rails {
        // Solve the high-voltage roots of V^2 - Vs V + R P = 0 for constant power loads.
        let root = |v: f64, r: f64, p: f64| 0.5 * (v + (v * v - 4. * r * p).sqrt());
        let j8 = root(self.target, self.loop_r, branch);
        let output = branch / j8;
        let u32_loss = output * self.target * (1. / self.efficiency - 1.);
        let total = cpu + output * self.target + u32_loss;
        let r = self.leads + self.diode + self.copper;
        let vin = root(self.supply, r, total);
        let pack = total / vin;
        assert!(
            (self.supply * pack
                - branch
                - cpu
                - output * output * self.loop_r
                - u32_loss
                - pack * pack * r)
                .abs()
                < 1e-8
        );
        Rails {
            vin,
            j8,
            pack,
            output,
            u32_loss,
            u31_loss: pack * pack * self.diode,
            j32: self.supply - pack * self.leads,
        }
    }
}
impl Rails {
    fn passes(&self) -> bool {
        self.vin >= 4.25
            && self.j8 >= FLOOR + 0.25
            && self.j8 <= MAXIMUM - 0.25
            && self.pack <= 1.25
            && self.output <= 0.80
            && self.j32 <= 5.5
    }
}
// Retain the previous current and harness assumptions solely for the matched replay.
pub fn legacy(branch: f64, cpu: f64) -> f64 {
    let (mut vin, mut j8) = (5., 5.);
    for _ in 0..16 {
        vin = 5. - 0.185 * (branch / j8 + cpu / vin);
        j8 = vin - 0.04 * branch / j8;
    }
    j8
}
// J3 acceptance at 3.3 V, all pixels lit. The module vendor quotes ~20 mA,
// so require a measured incoming limit rather than assuming a guaranteed maximum.
pub const OLED_A: f64 = 0.040;
pub const PANEL_A: f64 = 0.025; // pots, status, MIDI and panel allowance
pub const UI_A: f64 = OLED_A + PANEL_A;
pub fn play_branch(audio: f64, selector: f64) -> f64 {
    panel_branch(audio, selector, UI_A)
}
pub fn panel_branch(audio: f64, selector: f64, panel: f64) -> f64 {
    deck_load(audio, false, true, panel + selector)
}
// J10 open in the alternate build. Keep the 40 mW amplifier allowance
// even when muted. Bound fan power with the highest deck voltage.
pub const FAN_RUN_A: f64 = 0.040;
// Incoming motor limit including current ripple. 62.5 ohms can draw 84 mA at 5.25 V.
pub const FAN_START_A: f64 = 0.090;
pub const FAN_CONTROL_A: f64 = 0.001;
pub fn fan_branch(selector: f64, panel: f64, fan_a: f64, accessory: bool) -> f64 {
    deck_load(0., false, accessory, panel + selector) + 5.25 * (fan_a + FAN_CONTROL_A)
}
// Historical simulations retain the original undivided peripheral allowance.
pub fn stress_branch(audio: f64, click: bool, accessory: bool) -> f64 {
    deck_load(audio, click, accessory, 0.135)
}
fn deck_load(audio: f64, click: bool, accessory: bool, peripherals: f64) -> f64 {
    let load = BANK
        + peripherals
        + 0.005
        + 3. * 3.3 / 4700.
        + if click { 0.15 } else { 0. }
        + if accessory { 0.05 } else { 0. };
    3.3 * load / 0.8 + 0.04 + audio / 0.8 + 0.05
}
pub fn calculate() -> String {
    let mut out = String::from(
        "case\tload\tambient_C\tcase_K_W\tsource_V\tfuse_leads_ohm\tU31_ohm\tboard_ohm\tdeck_loop_ohm\tU4_A\tpack_A\tJ32_V\tseed_V\tJ33_V\tJ8_V\tmargin_mV\tU32_A\tU31_loss_W\tU32_loss_W\tpack_loss_W\ttotal_heat_W\tinternal_C\tU31_C\tU32_C\tseed_proxy_C\tU4_C\tamp_C\tHall_C\thours_per_Wh\tgate\n",
    );
    let low = Feed {
        target: setpoint(-1.),
        ..LOW
    };
    for (name, source) in [
        ("typ", PLAY),
        ("stress", STRESS),
        (
            "low",
            Feed {
                supply: 4.90,
                ..STRESS
            },
        ),
        ("floor", low),
        (
            "high",
            Feed {
                supply: 5.25,
                target: setpoint(1.),
                ..STRESS
            },
        ),
        (
            "long",
            Feed {
                leads: 0.2,
                loop_r: 0.10,
                ..low
            },
        ),
        (
            "weak",
            Feed {
                supply: 4.4,
                leads: 0.2,
                loop_r: 0.10,
                ..low
            },
        ),
        (
            "lossy",
            Feed {
                efficiency: 0.85,
                ..low
            },
        ),
    ] {
        let typical = name == "typ";
        let (sensor, seed, aux, eta, boost) = if typical {
            (0.0007, 0.20, 0.085, 0.90, 0.90)
        } else {
            (SENSOR_A, 0.40, 0.135, 0.80, PACK_ETA)
        };
        for (mode, audio, haptic, accessory) in [
            ("muted", 0., 0., 0.),
            ("monitor", 0.10, 0.015, 0.),
            ("click", 0.10, 0.15, 0.),
            ("all", 0.10, 0.15, 0.05),
            ("overdrive", 2., 0.15, 0.05),
        ] {
            let deck = 100. * sensor + aux + 0.005 + 3. * 3.3 / 4700. + haptic + accessory;
            let logic = 3.3 * deck / eta;
            let cpu = 3.3 * seed / eta;
            let amp = if audio == 0. { 0. } else { 0.04 + audio / 0.80 };
            let branch = logic + amp + 0.05;
            if mode == "all" && !typical {
                assert!((stress_branch(audio, true, true) - branch).abs() < 1e-8);
            }
            let rail = source.solve(branch, cpu);
            let drawn = source.supply * rail.pack;
            let loss = drawn * (1. / boost - 1.);
            let heat = drawn + loss;
            let runtime = 0.85 / heat;
            let margin = (rail.j8 - FLOOR) * 1000.;
            let electrical = rail.passes() && deck <= 0.8 && audio <= 0.10;
            let required =
                matches!(name, "typ" | "stress" | "low" | "floor" | "high") && mode != "overdrive";
            if required {
                assert!(electrical, "{name} {mode}");
            }
            if name == "weak" || (!typical && mode == "overdrive") {
                assert!(!electrical);
            }
            for ambient in [25., 40., 55.] {
                for case in [3., 5., 10.] {
                    let air = ambient + heat * case;
                    let diode = air + rail.u31_loss * 192.;
                    let module = air + rail.u32_loss * 100.;
                    let proc = air + (cpu - 3.3 * seed) * 40.;
                    let reg = air + (logic - 3.3 * deck) * 40.;
                    let speaker = air + (amp - audio) * 115.;
                    let hall = air + sensor * 3.3 * 200.;
                    let thermal = air < 50.
                        && diode.max(module).max(proc).max(reg).max(speaker).max(hall) <= 85.;
                    if required && ambient == 25. && case == 3. {
                        assert!(thermal, "{name} {mode} {module}");
                    }
                    let gate = match (electrical, thermal) {
                        (true, true) => "screen_pass",
                        (true, false) => "thermal",
                        (false, true) => "input",
                        _ => "both",
                    };
                    let Feed {
                        supply,
                        leads,
                        diode: ron,
                        copper,
                        loop_r,
                        target,
                        ..
                    } = source;
                    let Rails {
                        pack,
                        j32,
                        vin,
                        j8,
                        output,
                        u31_loss,
                        u32_loss,
                    } = rail;
                    writeln!(out,"{name}\t{mode}\t{ambient}\t{case}\t{supply}\t{leads}\t{ron}\t{copper}\t{loop_r}\t{deck:.4}\t{pack:.4}\t{j32:.4}\t{vin:.4}\t{target:.4}\t{j8:.4}\t{margin:.1}\t{output:.4}\t{u31_loss:.4}\t{u32_loss:.4}\t{loss:.3}\t{heat:.3}\t{air:.1}\t{diode:.1}\t{module:.1}\t{proc:.1}\t{reg:.1}\t{speaker:.1}\t{hall:.1}\t{runtime:.2}\t{gate}").unwrap();
                }
            }
        }
    }
    out
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn entire_sweep() {
        let out = calculate();
        assert_eq!(out.lines().count(), 361);
        assert!(
            out.lines()
                .any(|s| s.starts_with("weak\tall\t25\t3\t") && s.ends_with("input"))
        );
    }
    #[test]
    fn deck_headroom() {
        let p = stress_branch(0.1, true, true);
        assert!(legacy(previous(p), 1.65) < 4.8);
        assert!((setpoint(0.) - TARGET).abs() < 1e-10);
        for v in 475..=525 {
            for k in [-1., 0., 1.] {
                let rail = Feed {
                    supply: v as f64 / 100.,
                    target: setpoint(k),
                    ..STRESS
                }
                .solve(p, 1.65);
                assert!(rail.passes());
            }
        }
    }
}
