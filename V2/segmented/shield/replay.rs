// Replay against the actual switch filters, ADC quantization and key map.
use super::*;

fn starts(data: &[Response; 100]) -> usize {
    data.iter().filter(|r| r.starts > 0).count()
}
pub(super) fn check(n: &Network, events: &[(u64, usize)], start: u64) -> Result<()> {
    let full = matrix()?;
    let shielded = shield_matrix()?;
    let corners = fs::read_to_string("segmented/case/corners.tsv")?;
    let step: Vec<_> = (0..90)
        .map(|tick| {
            if (30..45).contains(&tick) {
                [-1.; 10]
            } else {
                [0.; 10]
            }
        })
        .collect();
    let mut out=String::from("dy_mm\tdz_mm\tbypass_fraction\tpeak_counts\tstarts_145\tstarts_146\tstarts_147\tstarts_148\tstarts_149\n");
    let mut worst_control = 0;
    let mut worst_selected = 0;
    for (offset, screened) in shields()? {
        let tag = format!("selected\t{offset}\t");
        let mut reference = [0.; 100];
        for line in corners.lines().filter_map(|s| s.strip_prefix(&tag)) {
            let (id, sum) = line.split_once('\t').unwrap();
            let i = id[2..].parse::<usize>()? - 1;
            assert_eq!(reference[i], 0.);
            reference[i] = sum.parse()?;
        }
        assert!(reference.iter().all(|&v| v > 0.));
        for bypass in [0., BYPASS, 0.5, 0.75, 0.9, 1.] {
            // Only equal-phase steps use summed gains. Keep all ten paths in
            // the phase sweep and ARM runs where the motors move independently.
            let mut m = [[0.; 10]; 100];
            for (i, row) in m.iter_mut().enumerate() {
                row[0] = bypass * reference[i] + (1. - bypass) * screened[i].iter().sum::<f64>();
                if offset == "0\t0" && bypass == BYPASS {
                    assert!((row[0] - shielded[i].iter().sum::<f64>()).abs() < 1e-6);
                }
            }
            let peak = m
                .iter()
                .map(|row| volts(row, &[1.; 10], TRIAL) * 4095. / 3.3)
                .fold(0., f64::max);
            write!(out, "{offset}\t{bypass}\t{peak:.4}")?;
            for stroke in 145..=149 {
                let hits = starts(&replay(
                    n.clone(),
                    &m,
                    &step,
                    TRIAL,
                    f64::from(stroke) * 3.3 / 4095.,
                    false,
                ));
                if stroke == 145 {
                    if bypass == 1. {
                        worst_control = worst_control.max(hits);
                    }
                    if bypass == BYPASS {
                        worst_selected = worst_selected.max(hits);
                    }
                }
                write!(out, "\t{hits}")?;
            }
            out.push('\n');
        }
    }
    assert_eq!((worst_control, worst_selected), (6, 0));
    fs::write("segmented/shield/boundary.tsv", out)?;

    // Hold switch motion fixed and vary the phase of the captured clicks.
    // Changing the excursion separately probes sensitivity to altered key gain.
    let mut play=String::from("fixture\tphase_deg\ttravel_scale\tidle_hits\tstarts_145\tstarts_148\tstarts_149\tpaired_full\tvel_changes\tmax_vel_delta\n");
    for phase in [0, 90, 180, 270] {
        let waves: Vec<_> = (0..560)
            .map(|tick| {
                drive(
                    events.iter().copied(),
                    start + tick * 1_000_000,
                    TAU * f64::from(phase) / 360.,
                )
            })
            .collect();
        let control = replay(n.clone(), &full, &waves, 0., 0.359676, true);
        for (label, m, mt, scale) in [
            ("off", &full, 0., 1.),
            ("bare", &full, TRIAL, 1.),
            ("shield", &shielded, TRIAL, 1.),
            ("shield", &shielded, TRIAL, 0.98),
            ("shield", &shielded, TRIAL, 1.02),
        ] {
            write!(play, "{label}\t{phase}\t{scale}")?;
            for stroke in [0., 145., 148., 149.] {
                let hits = starts(&replay(
                    n.clone(),
                    m,
                    &waves,
                    mt,
                    scale * stroke * 3.3 / 4095.,
                    true,
                ));
                if stroke == 0. || (scale == 1. && stroke == 145.) {
                    assert_eq!(hits, 0);
                }
                write!(play, "\t{hits}")?;
            }
            let full_press = replay(n.clone(), m, &waves, mt, scale * 0.359676, true);
            let paired = full_press
                .iter()
                .filter(|r| r.starts == 1 && r.stops == 1)
                .count();
            assert_eq!(paired, 100);
            let diff: Vec<_> = full_press
                .iter()
                .zip(control)
                .map(|(a, b)| a.velocity.abs_diff(b.velocity))
                .collect();
            writeln!(
                play,
                "\t{paired}\t{}\t{}",
                diff.iter().filter(|&&v| v != 0).count(),
                diff.iter().max().unwrap()
            )?;
        }
    }
    fs::write("segmented/shield/playing.tsv", play)?;
    speaker_test(n, events, start, &shielded)?;
    Ok(())
}

fn speaker_test(n: &Network, events: &[(u64, usize)], start: u64, m: &Matrix) -> Result<()> {
    let mut speaker = [0.; 100];
    let mut allowance = [0.; 100];
    for line in fs::read_to_string("segmented/case/field.tsv")?
        .lines()
        .skip(1)
    {
        let cells: Vec<_> = line.split_whitespace().collect();
        let i = cells[0][2..].parse::<usize>()? - 1;
        speaker[i] = GAIN * 0.5 * (30. / cells[1].parse::<f64>()?).powi(3);
        allowance[i] = cells[3].parse::<f64>()?;
    }
    let mut totals =
        String::from("sensor\tspeaker_counts\tshield_counts\ttotal_including_other_allowances\n");
    for i in 0..100 {
        let motor = volts(&m[i], &[1.; 10], TRIAL) * 4095. / 3.3;
        assert!(speaker[i] > 0. && allowance[i] + motor < f64::from(BASELINE_DRIFT_MAX));
        writeln!(
            totals,
            "HE{}\t{:.3}\t{motor:.3}\t{:.3}",
            i + 1,
            speaker[i] * 4095. / 3.3,
            allowance[i] + motor
        )?;
    }
    fs::write("segmented/shield/combined.tsv", totals)?;
    let mut out=String::from("stimulus\tspeaker_Hz\tphase_deg\tactuators_on\tidle_hits\tstarts_145\tstarts_148\tpaired_full\tspeaker_mT_at_30mm\n");
    let waves: Vec<_> = (0..560)
        .map(|tick| drive(events.iter().copied(), start + tick * 1_000_000, 0.))
        .collect();
    let step: Vec<_> = (0..560)
        .map(|tick| {
            if (30..45).contains(&tick) {
                [-1.; 10]
            } else {
                [0.; 10]
            }
        })
        .collect();
    for leak in [0.1, 0.25, 0.5] {
        for hz in [0, 55, 110, 220, 440] {
            for phase in [0, 90, 180, 270] {
                if hz == 0 && phase != 0 {
                    continue;
                }
                for mt in [0., TRIAL] {
                    let ac = hz != 0;
                    let sample = |i: usize, t: usize| {
                        let wave = if ac {
                            if t == 0 {
                                0.
                            } else {
                                (TAU * (f64::from(hz) * t as f64 / 1000. + f64::from(phase) / 360.))
                                    .cos()
                            }
                        } else if (30..45).contains(&t) {
                            -1.
                        } else {
                            0.
                        };
                        speaker[i] * wave * leak / 0.5
                    };
                    let test = |stroke| {
                        replay_with_speaker(
                            &mut n.clone(),
                            m,
                            if ac { &waves } else { &step },
                            mt,
                            stroke,
                            ac,
                            sample,
                        )
                    };
                    let pairs = test(0.359676)
                        .iter()
                        .filter(|r| r.starts == 1 && r.stops == 1)
                        .count();
                    let idle = starts(&test(0.));
                    assert_eq!((pairs, idle), (100, 0));
                    writeln!(
                        out,
                        "{}\t{hz}\t{phase}\t{}\t{idle}\t{}\t{}\t{pairs}\t{leak}",
                        if ac { "sine" } else { "aligned_step" },
                        mt > 0.,
                        starts(&test(145. * 3.3 / 4095.)),
                        starts(&test(148. * 3.3 / 4095.))
                    )?;
                }
            }
        }
    }
    fs::write("segmented/shield/speaker.tsv", out)?;
    Ok(())
}
