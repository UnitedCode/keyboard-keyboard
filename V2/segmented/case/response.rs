// Linear harmonic sensitivity, not a calibrated model. Five free-ended rails.
// Real and imaginary components of (K - omega^2 M + i omega C)x = F.
use super::*;
const N: usize = 25;
const D: usize = 5 * N;
const PITCH: f64 = 447.04 / (N - 1) as f64;
fn node(r: usize, x: f64) -> usize {
    assert!(x.abs() <= 224.);
    r * N + ((x + 223.52) / PITCH).round() as usize
}
// Distribute force and read displacement between stations. Nearest-node
// sampling alone would hide the sub-pitch moves in the new fixture.
fn between(r: usize, x: f64) -> [(usize, f64); 2] {
    let q = ((x + 223.52) / PITCH).clamp(0., (N - 1) as f64);
    let i = (q.floor() as usize).min(N - 2);
    let t = q - i as f64;
    [(r * N + i, 1. - t), (r * N + i + 1, t)]
}
fn solve(mut a: Vec<Vec<f64>>) -> Vec<Vec<f64>> {
    let n = a.len();
    for j in 0..n {
        let p = (j..n)
            .max_by(|&x, &y| a[x][j].abs().total_cmp(&a[y][j].abs()))
            .unwrap();
        a.swap(j, p);
        let d = a[j][j];
        assert!(d.abs() > 1e-10);
        for v in &mut a[j][j..] {
            *v /= d;
        }
        let pivot = a[j].clone();
        for (i, row) in a.iter_mut().enumerate() {
            if i == j {
                continue;
            }
            let k = row[j];
            if k != 0. {
                for (v, b) in row[j..].iter_mut().zip(&pivot[j..]) {
                    *v -= k * b;
                }
            }
        }
    }
    a
}
struct Rail {
    pairs: [P; 10],
    seats: Vec<Vec<String>>,
}
impl Rail {
    fn solve_for(
        &self,
        mass: f64,
        ei: f64,
        support: f64,
        cross: f64,
        w: f64,
        extra_kg: f64,
    ) -> Vec<Vec<f64>> {
        let pairs = self.pairs;
        let seats = &self.seats;
        let mut a = vec![vec![0.; 2 * D + 35]; 2 * D];
        for (r, [x, _, _]) in MOTORS.into_iter().enumerate() {
            // Curvature energy EI/(2 dx^3) sum (y_i-1 - 2y_i + y_i+1)^2.
            for j in 1..N - 1 {
                for (u, b) in [1., -2., 1.].into_iter().enumerate() {
                    for (v, c) in [1., -2., 1.].into_iter().enumerate() {
                        a[r * N + j - 1 + u][r * N + j - 1 + v] +=
                            ei * b * c / (PITCH * 0.001).powi(3);
                    }
                }
            }
            let label = format!("row-{}", r + 1);
            for s in seats.iter().filter(|s| s[0] == label) {
                let i = node(r, n(&s[4]) - CENTER);
                a[i][i] += support;
                if r < 4 {
                    let k = cross * support;
                    a[i][i] += k;
                    a[i + N][i + N] += k;
                    a[i][i + N] -= k;
                    a[i + N][i] -= k;
                }
            }
            a[node(r, x)][2 * D + r] = 1.;
            // Alternate fixture with independent left and right drive.
            a[node(r, pairs[2 * r][0])][2 * D + 5 + r] = 1.;
            a[node(r, pairs[2 * r + 1][0])][2 * D + 10 + r] = 1.;
        }
        for (j, q) in ORIGINAL.into_iter().chain(pairs).enumerate() {
            for (i, weight) in between((j % 10) / 2, q[0]) {
                a[i][2 * D + 15 + j] = weight;
            }
        }
        let inertia = mass * w * w / N as f64;
        for i in 0..D {
            for j in 0..D {
                let k = a[i][j];
                assert!((k - a[j][i]).abs() < 0.001);
                a[i + D][j + D] = k;
            }
            a[i][i] -= inertia;
            a[i + D][i + D] -= inertia;
            a[i + D][i] = 0.12 * inertia;
            a[i][i + D] = -0.12 * inertia;
        }
        // Consistent point masses on the two beam nodes under each can.
        for (z, q) in pairs.iter().enumerate() {
            let weights = between(z / 2, q[0]);
            for (i, u) in weights {
                for (j, v) in weights {
                    let added = extra_kg * u * v * w * w;
                    a[i][j] -= added;
                    a[i + D][j + D] -= added;
                }
            }
        }
        solve(a)
    }
}
pub fn screen(pairs: [P; 10]) {
    let rail = Rail {
        pairs,
        seats: rows("seats.tsv"),
    };
    let keys: Vec<_> = (0..5)
        .flat_map(|r| {
            rows(&format!("row-{}/channels.tsv", r + 1))
                .into_iter()
                .map(move |line| (r, n(&line[4]) - CENTER, line[3].parse::<usize>().unwrap()))
        })
        .collect();
    assert_eq!(keys.len(), 100);
    let mut comparison=String::from("row_mass_kg\tEI_Nm2\tseat_N_m\tcross_fraction\tfreq_Hz\told_P10_dB\tnew_P10_dB\told_stronger_neighbor\tnew_stronger_neighbor\told_stronger_opposite\tnew_stronger_opposite\tmin_change_dB\tmax_change_dB\twithin_1dB\tworst_drop_key\n");
    let mut table=String::from("row_mass_kg\tEI_Nm2\tseat_N_m\tcross_fraction\tfreq_Hz\tP10_over_P90_dB\tkeys_with_stronger_neighbor\tP10_local_over_neighbor_dB\tfixture\tP10_dB_re_1m_s2_per_N\n");
    for mass in [0.09, 0.18] {
        for ei in [0.2, 2.0, 20.0] {
            for support in [5000., 50000.] {
                for cross in [0., 0.05, 0.5] {
                    for hz in [220., 240., 260.] {
                        let w = hz * std::f64::consts::TAU;
                        let x = rail.solve_for(mass, ei, support, cross, w, 0.);
                        let mut levels = [vec![], vec![]];
                        let mut neighbor = [0; 2];
                        let mut opposite = [0; 2];
                        let mut delta = vec![];
                        for &(r, col, key) in &keys {
                            if (71..=80).contains(&key) {
                                continue;
                            }
                            let zone = |q: &[P; 10]| {
                                2 * r + usize::from(2. * col > q[2 * r][0] + q[2 * r + 1][0])
                            };
                            let z = zone(&pairs);
                            assert_eq!(z, zone(&ORIGINAL));
                            let mut db = [0.; 2];
                            for run in 0..2 {
                                let amp = |row, source| {
                                    let input = 2 * D + 15 + run * 10 + source;
                                    let mut re = 0.0_f64;
                                    let mut im = 0.0_f64;
                                    for (i, weight) in between(row, col) {
                                        re += x[i][input] * weight;
                                        im += x[i + D][input] * weight;
                                    }
                                    re.hypot(im) * w * w
                                };
                                let local = amp(r, z);
                                let cross_row = (0..5)
                                    .filter(|&j| r.abs_diff(j) == 1)
                                    .map(|j| amp(j, z))
                                    .fold(0., f64::max);
                                neighbor[run] += usize::from(cross_row > local);
                                opposite[run] += usize::from(amp(r, z ^ 1) > local);
                                db[run] = 20. * local.log10();
                                assert!(db[run].is_finite());
                                levels[run].push(db[run]);
                            }
                            delta.push((db[1] - db[0], key));
                        }
                        assert_eq!(delta.len(), 90);
                        delta.sort_by(|a, b| a.0.total_cmp(&b.0));
                        let kept = delta.iter().filter(|d| d.0.abs() <= 1.).count();
                        for levels in &mut levels {
                            levels.sort_by(f64::total_cmp);
                        }
                        writeln!(comparison,"{mass}\t{ei}\t{support}\t{cross}\t{hz}\t{:.3}\t{:.3}\t{}\t{}\t{}\t{}\t{:.3}\t{:.3}\t{kept}\t{}",levels[0][8],levels[1][8],neighbor[0],neighbor[1],opposite[0],opposite[1],delta[0].0,delta[89].0,delta[0].1).unwrap();
                        for split in [false, true] {
                            let mut local = vec![];
                            let mut contrast = vec![];
                            for &(r, col, _) in &keys {
                                let input = 2 * D
                                    + r
                                    + if !split {
                                        0
                                    } else if 2. * col <= pairs[2 * r][0] + pairs[2 * r + 1][0] {
                                        5
                                    } else {
                                        10
                                    };
                                let amp = |row| {
                                    let i = node(row, col);
                                    x[i][input].hypot(x[i + D][input])
                                };
                                let other = (0..5)
                                    .filter(|&j| r.abs_diff(j) == 1)
                                    .map(amp)
                                    .fold(0., f64::max);
                                if cross == 0. {
                                    assert!(other < 1e-12);
                                }
                                local.push(amp(r));
                                contrast.push(20. * (amp(r) / other.max(1e-20)).log10());
                            }
                            local.sort_by(f64::total_cmp);
                            contrast.sort_by(f64::total_cmp);
                            let db = 20. * (local[9] / local[89]).log10();
                            let worse = contrast.iter().filter(|&&v| v < 0.).count();
                            let c = if cross == 0. {
                                "isolated".to_string()
                            } else {
                                format!("{:.2}", contrast[9])
                            };
                            writeln!(
                            table,
                            "{mass}\t{ei}\t{support}\t{cross}\t{hz}\t{db:.2}\t{worse}\t{c}\t{}\t{:.3}",if split{"pair"}else{"single"},20.*(local[9]*w*w).log10()
                        )
                        .unwrap();
                        }
                    }
                }
            }
        }
    }
    assert_eq!(table.lines().count(), 217);
    assert_eq!(comparison.lines().count(), 109);
    fs::write("case/localization.tsv", comparison).unwrap();
    fs::write("case/response.tsv", table).unwrap();
}

// Effective-width surrogate for a printed web, including a stiffer case
// where the attached row PCB contributes to bending stiffness.
pub(super) fn printed(pairs: [P; 10], foil: f64) {
    let rail = Rail {
        pairs,
        seats: rows("seats.tsv"),
    };
    let keys: Vec<_> = rows("case/routes.tsv")
        .into_iter()
        .filter(|r| !(71..=80).contains(&r[0].parse::<usize>().unwrap()))
        .map(|r| {
            let z = NAMES.iter().position(|&id| id == r[5]).unwrap();
            (z, n(&r[2]))
        })
        .collect();
    assert_eq!(keys.len(), 90);
    let mut out=String::from("row_kg\tEI_Nm2\tseat_N_m\tcross_fraction\tHz\tadded_g_per_can\twithin_1dB\tmin_change_dB\tmax_change_dB\tP90_P10_spread_dB\tP10_adjacent_contrast_dB\tneighbor_stronger\twithin_1dB_if_force_down_10pct\n");
    println!("foil mass {:.3} g each", foil * 1e3);
    for mass in [0.09, 0.18] {
        for ei in [
            1e9 * 0.016 * 0.0016_f64.powi(3) / 12.,
            3e9 * 0.016 * 0.002_f64.powi(3) / 12.,
            0.2,
        ] {
            for support in [5000., 50000.] {
                for cross in [0.05, 0.5] {
                    for hz in [220., 240., 260.] {
                        let w = hz * std::f64::consts::TAU;
                        let mut base = vec![];
                        for extra in [0., foil, foil + 0.0001] {
                            let x = rail.solve_for(mass, ei, support, cross, w, extra);
                            let mut dbs = vec![];
                            let mut contrast = vec![];
                            let mut delta = vec![];
                            for (k, &(z, col)) in keys.iter().enumerate() {
                                let amp = |r| {
                                    let input = 2 * D + 25 + z;
                                    let (mut re, mut im) = (0.0_f64, 0.0_f64);
                                    for (i, u) in between(r, col) {
                                        re += x[i][input] * u;
                                        im += x[i + D][input] * u;
                                    }
                                    re.hypot(im) * w * w
                                };
                                let r = z / 2;
                                let local = amp(r);
                                let other = (0..5)
                                    .filter(|&i| r.abs_diff(i) == 1)
                                    .map(amp)
                                    .fold(0., f64::max);
                                let db = 20. * local.log10();
                                assert!(db.is_finite());
                                if extra == 0. {
                                    base.push(db);
                                }
                                dbs.push(db);
                                contrast.push(20. * (local / other).log10());
                                delta.push(db - base[k]);
                            }
                            delta.sort_by(f64::total_cmp);
                            dbs.sort_by(f64::total_cmp);
                            contrast.sort_by(f64::total_cmp);
                            let held = |force: f64| {
                                delta
                                    .iter()
                                    .filter(|&&x| (x + 20. * force.log10()).abs() <= 1.)
                                    .count()
                            };
                            writeln!(out,"{mass}\t{ei:.6}\t{support}\t{cross}\t{hz}\t{:.4}\t{}\t{:.3}\t{:.3}\t{:.3}\t{:.3}\t{}\t{}",extra*1000.,held(1.),delta[0],delta[89],dbs[80]-dbs[8],contrast[8],contrast.iter().filter(|&&x|x<0.).count(),held(0.9)).unwrap();
                        }
                    }
                }
            }
        }
    }
    fs::write("shield/rails.tsv", out).unwrap();
}
