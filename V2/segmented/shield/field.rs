// Linear, axisymmetric magnetostatic sensitivity for a circular current loop.
// Lengths in mm. Solve for flux / (2 pi) = r A_phi with mu0 * I normalized to 1.
use super::*;
const R: f64 = 4.30;
const H: f64 = 1.45;
const T: f64 = 0.051;

struct Mesh {
    r: Vec<f64>,
    z: Vec<f64>,
}
fn grid(stops: &[(f64, usize)], fine: usize) -> Vec<f64> {
    let mut points = vec![0.];
    for &(end, k) in stops {
        let start = *points.last().unwrap();
        for j in 1..=k * fine {
            points.push(start + (end - start) * (j as f64) / (k * fine) as f64);
        }
    }
    points
}
impl Mesh {
    fn new(fine: usize) -> Self {
        let outer = [
            (6., 10),
            (10., 12),
            (15., 10),
            (25., 10),
            (50., 10),
            (100., 8),
            (200., 8),
            (400., 8),
            (800., 6),
        ];
        let mut r = grid(
            &[
                (1., 5),
                (2., 6),
                (3., 6),
                (4., 6),
                (R, 5),
                (R + T, 2),
                (4.55, 4),
            ],
            fine,
        );
        let mut z = grid(
            &[
                (0.5, 4),
                (1., 4),
                (1.3, 4),
                (H - 0.025, 3),
                (H, 1),
                (H + T, 2),
                (1.7, 4),
                (3., 9),
                (4.55, 8),
            ],
            fine,
        );
        for a in [&mut r, &mut z] {
            let mut start = *a.last().unwrap();
            for (end, count) in outer {
                let count = if end <= 25. { count * fine } else { count };
                for k in 1..=count {
                    a.push(start + (end - start) * k as f64 / count as f64);
                }
                start = end;
            }
        }
        z = z
            .iter()
            .rev()
            .filter(|&&v| v > 0.)
            .map(|v| -v)
            .chain(z.iter().copied())
            .collect();
        Self { r, z }
    }
}
#[derive(Clone, Copy)]
struct Can {
    kind: &'static str,
    mu: f64,
}
impl Can {
    fn metal(self, r: f64, z: f64) -> bool {
        if r > R + T || z.abs() > H + T {
            return false;
        }
        match self.kind {
            "bare" => false,
            "disc" => z > H,
            "cup" => z > H || (r > R && z > -H),
            "gap" => z.abs() > H || (r > R && z > -H + 0.025),
            "closed" => z.abs() > H || r > R,
            _ => unreachable!(),
        }
    }
}
struct Field<'a> {
    grid: &'a Mesh,
    flux: Vec<f64>,
    peak: f64,
}
impl Mesh {
    fn solve(&self, can: Can, loop_radius: f64) -> Field<'_> {
        self.displaced(can, loop_radius, 0.)
    }
    fn displaced(&self, can: Can, loop_radius: f64, offset: f64) -> Field<'_> {
        let nr = self.r.len();
        let nz = self.z.len();
        let w = nr - 2;
        let count = w * (nz - 2);
        // Symmetric positive system. Store only the upper band. Fixed zero
        // flux on the axis and remote boundaries, one RHS for the source.
        let mut a = vec![0.; count * (w + 1)];
        let mut rhs = vec![0.; count];
        let index = |i: usize, j: usize| {
            (i > 0 && i < nr - 1 && j > 0 && j < nz - 1).then(|| (j - 1) * w + i - 1)
        };
        let mut edge = |u: Option<usize>, v: Option<usize>, g: f64| {
            for k in [u, v].into_iter().flatten() {
                a[k * (w + 1)] += g;
            }
            if let (Some(k), Some(l)) = (u, v) {
                a[k * (w + 1) + l - k] -= g;
            }
        };
        for (i, r) in self.r.windows(2).enumerate() {
            let dr = r[1] - r[0];
            for (j, z) in self.z.windows(2).enumerate() {
                let dz = z[1] - z[0];
                let mu = if can.metal(r[0] + dr / 2., z[0] + dz / 2.) {
                    can.mu
                } else {
                    1.
                };
                for side in 0..2 {
                    edge(
                        index(i, j + side),
                        index(i + 1, j + side),
                        dz / (mu * (r[0] + r[1]) * dr),
                    );
                    if r[side] > 0. {
                        edge(
                            index(i + side, j),
                            index(i + side, j + 1),
                            dr / (mu * 2. * r[side] * dz),
                        );
                    }
                }
            }
        }
        rhs[index(
            self.r.iter().position(|&x| x == loop_radius).unwrap(),
            self.z.iter().position(|&z| z == offset).unwrap(),
        )
        .unwrap()] = 1.;
        for k in 0..count {
            let n = w.min(count - 1 - k);
            let (p, after) = a[k * (w + 1)..].split_at_mut(w + 1);
            let pivot = p[0];
            assert!(pivot > 0.);
            for j in 1..=n {
                if p[j] == 0. {
                    continue;
                }
                let f = p[j] / pivot;
                let start = (j - 1) * (w + 1);
                for (q, v) in after[start..start + n - j + 1].iter_mut().zip(&p[j..=n]) {
                    *q -= f * v;
                }
                rhs[k + j] -= f * rhs[k];
            }
        }
        let mut flux = vec![0.; nr * nz];
        for k in (0..count).rev() {
            let p = &a[k * (w + 1)..][..=w.min(count - 1 - k)];
            rhs[k] = (rhs[k]
                - p[1..]
                    .iter()
                    .zip(&rhs[k + 1..])
                    .map(|(a, b)| a * b)
                    .sum::<f64>())
                / p[0];
            flux[(1 + k / w) * nr + 1 + k % w] = rhs[k];
        }
        let mut field = Field {
            grid: self,
            flux,
            peak: 0.,
        };
        for (i, r) in self.r.windows(2).enumerate() {
            for (j, z) in self.z.windows(2).enumerate() {
                if can.metal((r[0] + r[1]) / 2., (z[0] + z[1]) / 2.) {
                    field.peak = field.peak.max(field.cell(i, j));
                }
            }
        }
        field
    }
}
impl Field<'_> {
    fn cell(&self, i: usize, j: usize) -> f64 {
        let Mesh { r, z } = self.grid;
        let n = r.len();
        let k = j * n + i;
        let f = &self.flux;
        let a = f[k];
        let b = f[k + 1];
        let c = f[k + n];
        let d = f[k + n + 1];
        let bz = ((b - a) + (d - c)) / (r[i + 1] - r[i]);
        let br = ((c - a) + (d - b)) / (z[j + 1] - z[j]);
        bz.hypot(br) / (r[i] + r[i + 1])
    }
    fn at(&self, r: f64, z: f64) -> f64 {
        let i = self.grid.r.partition_point(|&x| x <= r) - 1;
        let j = self.grid.z.partition_point(|&x| x <= z) - 1;
        self.cell(i, j)
    }
}
fn axis_error(f: &Field<'_>, a: f64) -> f64 {
    let j = f.grid.z.partition_point(|&x| x <= 10.) - 1;
    let z = (f.grid.z[j] + f.grid.z[j + 1]) / 2.;
    let exact = 0.5 * a * a / (a * a + z * z).powf(1.5);
    100. * (f.cell(0, j) / exact - 1.)
}
pub(super) fn run(motors: [P; 10], keys: [P; 100]) {
    let mut report=String::from("mesh\tloop_mm\tshape\trelative_mu\taxis_error_pct\tpeak_counts\tmax_field_ratio\tmetal_peak_T\n");
    let mut mapped = String::from("dy_mm\tdz_mm\tsensor\t");
    writeln!(mapped, "{}", NAMES.join("\t")).unwrap();
    let mut coarse = 0.;
    for (fine, a) in [(1, 2.0_f64), (2, 2.), (2, 1.), (2, 3.)] {
        let grid = Mesh::new(fine);
        let free = grid.solve(
            Can {
                kind: "bare",
                mu: 1.,
            },
            a,
        );
        let analytic = 0.5 * a * a / (a * a + 100.).powf(1.5);
        let error = axis_error(&free, a);
        assert!(error.abs() < 3., "{a} {fine} {error}");
        for (kind, mu) in [
            ("bare", 1.),
            ("disc", 1000.),
            ("cup", 1000.),
            ("closed", 1000.),
            ("gap", 100.),
            ("gap", 300.),
            ("gap", 1000.),
            ("gap", 3000.),
        ] {
            if a != 2. && (kind != "gap" || mu != 1000.) {
                continue;
            }
            let f = grid.solve(Can { kind, mu }, a);
            let mut peak = 0.0_f64;
            let mut max_ratio = 0.0_f64;
            let selected = kind == "gap" && mu == 1000. && a == 2.;
            for (dy, dz) in [(0., 0.), (-0.5, -0.5), (0.5, -0.5), (-0.5, 0.5), (0.5, 0.5)] {
                let nominal = dy == 0.;
                let save = selected && fine == 2;
                if !nominal && !save {
                    continue;
                }
                for (i, [x, y, z]) in keys.into_iter().enumerate() {
                    let mut counts = 0.;
                    if save {
                        write!(mapped, "{dy}\t{dz}\tHE{}", i + 1).unwrap();
                    }
                    for [u, v, b] in motors {
                        let r = (x - u).hypot(y + dy - v);
                        let h = z + dz - b - 1.4;
                        let ratio = f.at(r, h) / free.at(r, h);
                        if nominal {
                            max_ratio = max_ratio.max(ratio);
                        }
                        let gain = ratio * (10. / r.hypot(h)).powi(3);
                        counts += gain * 0.2 * 0.02225 * 4095. / 3.3;
                        if save {
                            write!(mapped, "\t{gain:.12}").unwrap();
                        }
                    }
                    if save {
                        mapped.push('\n');
                    }
                    if nominal {
                        peak = peak.max(counts);
                    }
                }
            }
            if selected {
                if fine == 1 {
                    coarse = peak;
                } else {
                    assert!((coarse / peak - 1.).abs() < 0.05);
                }
            }
            if kind == "bare" {
                assert!((peak - 4.67153).abs() < 0.0001);
            }
            writeln!(
                report,
                "{fine}\t{a}\t{kind}\t{mu}\t{error:.3}\t{peak:.4}\t{max_ratio:.4}\t{:.4}",
                f.peak / analytic * 0.0002
            )
            .unwrap();
        }
    }
    assert_eq!(mapped.lines().count(), 501);
    fs::write("shield/gains.tsv", mapped).unwrap();
    fs::write("shield/material.tsv", report).unwrap();
    detuning();
}

// A separate sensitivity test for attraction to the stationary shell.
// Subtract free-space self flux at each z before differencing coenergy.
// The moving magnet is represented by a fixed-current equivalent loop.
fn detuning() {
    let grid = Mesh::new(2);
    let a = 2.0_f64;
    let mut s=String::from("step_mm\tDC_mT_at_10mm\tloop_equiv_At\tmax_DC_T\tnegative_spring_N_m\tmoving_g\tshifted_Hz\tQ\tchange_at_240_dB\n");
    for dz in [0.125, 0.0625] {
        let mut max_flux = 0.0_f64;
        let [minus, zero, plus] = [-dz, 0., dz].map(|z| {
            let bare = grid.displaced(
                Can {
                    kind: "bare",
                    mu: 1.,
                },
                a,
                z,
            );
            let case = grid.displaced(
                Can {
                    kind: "gap",
                    mu: 1000.,
                },
                a,
                z,
            );
            max_flux = max_flux.max(case.peak);
            let k = grid.r.len() * grid.z.iter().position(|&v| v == z).unwrap()
                + grid.r.iter().position(|&v| v == a).unwrap();
            case.flux[k] - bare.flux[k]
        });
        let mu0 = 4e-7 * std::f64::consts::PI;
        let axial = 0.5 * a * a / (a * a + 100.).powf(1.5);
        for dc in [0.05, 0.10, 0.20] {
            let amps = dc * 1e-6 / (mu0 * axial);
            let k = std::f64::consts::PI * mu0 * amps * amps * 1e-3 * (plus + minus - 2. * zero)
                / (dz * 1e-3).powi(2);
            for grams in [0.2, 0.4] {
                let spring = grams * 1e-3 * (std::f64::consts::TAU * 240.).powi(2);
                let hz = 240. * (1. - k / spring).sqrt();
                assert!(hz.is_finite());
                for q in [5., 10., 20.] {
                    let db = -10. * (1. + (q * k / spring).powi(2)).log10();
                    writeln!(
                        s,
                        "{dz}\t{dc}\t{amps:.3}\t{:.4}\t{k:.3}\t{grams}\t{hz:.3}\t{q}\t{db:.3}",
                        dc * 0.001 * max_flux / axial
                    )
                    .unwrap();
                }
            }
        }
    }
    fs::write("shield/detuning.tsv", s).unwrap();
}

// Upper estimate for uncut foil. Two full faces and a sidewall.
// This is added to the support, never to the moving proof mass.
pub(super) fn mass_kg() -> f64 {
    let outer = R + T;
    std::f64::consts::PI * (2. * T * outer.powi(2) + (outer.powi(2) - R * R) * 2. * H) * 8.7e-6
}

pub(super) fn fit(base: &Base, motors: [P; 10]) {
    window_map(motors);
    // Include the drawing's 6 mm radial lead termination on one side.
    // Both exits face the keyboard center, along their own rail.
    let mut out = String::from("variant\tdy_mm\tdz_mm\tzone\tfloor_gap_mm\tupper_gap_mm\n");
    let mut offsets =
        String::from("zone\tx_mm\ty_mm\tcenter_z_mm\tlead_direction\twindow_mm\tside_slot_mm\n");
    let mut best = f64::INFINITY;
    for (variant, extra) in [("foam_free", 0.), ("stock_foam", 0.3)] {
        let mut p = parts(motors);
        let fixed = p.len() - 10;
        let hh = H + T + 0.025 + extra / 2.;
        for (i, &[x, y, z]) in motors.iter().enumerate() {
            let right = i % 2 == 0;
            // Reserve a rectangular window covering the insulated shell and
            // the stepped wire exit. A true round pocket occupies less space.
            let low = x - if right { 4.5 } else { 6. };
            p[fixed + i] = Part(NAMES[i], [low, y - 4.5, z + 1.4 - hh], [10.5, 9., 2. * hh]);
            if extra == 0. {
                writeln!(
                    offsets,
                    "{}\t{x:.2}\t{y:.2}\t{:.2}\t{}X\t9.00\t3.00",
                    NAMES[i],
                    z + 1.4,
                    if right { "+" } else { "-" }
                )
                .unwrap();
            }
            for &Part(id, [a, b, _], [w, d, _]) in &p[..fixed + i] {
                assert!(
                    low + 10.5 <= a || low >= a + w || y + 4.5 <= b || y - 4.5 >= b + d,
                    "{} overlaps {id}",
                    NAMES[i]
                );
            }
        }
        let mut worst = f64::INFINITY;
        for (dy, dz) in [(0., 0.), (-0.5, -0.5), (0.5, -0.5), (-0.5, 0.5), (0.5, 0.5)] {
            let g = inspect(base, &p, dy, dz);
            for id in NAMES {
                let floor = g.0[&format!("base/{id}")].0;
                let above = g.0[&format!("above/{id}")].0;
                worst = worst.min(floor).min(above);
                writeln!(out, "{variant}\t{dy}\t{dz}\t{id}\t{floor:.3}\t{above:.3}").unwrap();
            }
        }
        println!("{variant}: {worst:.3} mm minimum");
        if extra == 0. {
            best = worst;
        }
    }
    fs::write("shield/clearance.tsv", out).unwrap();
    fs::write("shield/windows.tsv", offsets).unwrap();
    assert!(best > 0.);
}

fn window_map(motors: [P; 10]) {
    let mut svg = String::from(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="1250" height="580" viewBox="0 0 1250 580">
<rect width="1250" height="580" fill="#f7f6f0"/>
<g font-family="Arial" fill="#142f36">
<text x="43" y="49" font-size="30" font-weight="bold">Black printed backplate   /   Through openings</text>
<text x="43" y="82" font-size="18">Player view    ·    Rear at top    ·    Projected centers only    ·    Review drawing</text>
<rect x="42" y="109" width="1166" height="296" rx="10" fill="#1c2229"/>
"##,
    );
    let xy = |x: f64, y: f64| (625. + x * 2.55, 204. - 2.55 * y);
    for row in rows("seats.tsv")
        .into_iter()
        .filter(|s| s[0] != "controller")
    {
        let [x, y, _] = rotate([n(&row[4]), n(&row[6]), n(&row[7])]);
        let (x, y) = xy(x, y);
        writeln!(
            svg,
            r##"<circle cx="{x:.1}" cy="{y:.1}" r="5" fill="#8a96a1"/>"##
        )
        .unwrap();
    }
    for (i, [x, y, _]) in motors.into_iter().enumerate() {
        let (u, v) = xy(x, y);
        let d = if i % 2 == 0 { 1. } else { -1. };
        writeln!(svg,r##"<rect x="{:.1}" y="{:.1}" width="23" height="23" rx="3" fill="#88e1cf"/><rect x="{:.1}" y="{:.1}" width="8" height="8" fill="#88e1cf"/><text x="{:.1}" y="{:.1}" font-size="16" fill="white" text-anchor="middle">{}</text>"##,u-11.5,v-11.5,u+d*12.-4.,v-4.,u-d*26.,v+6.,NAMES[i]).unwrap();
    }
    svg.push_str(r##"<g font-size="18">
<circle cx="54" cy="425" r="6" fill="#8a96a1"/><text x="72" y="431">45 row seats</text><rect x="238" y="416" width="18" height="18" fill="#59c0ac"/><text x="271" y="431">9 mm windows with 3 mm inward lead slots</text>
<text x="43" y="482" font-weight="bold">Clip each shield to its own row support. Keep the window open above and below the actuator.</text>
<text x="43" y="515">The printed web must clear the wire termination. Neither face has room for an extra printed cover.</text>
<text x="43" y="548">The drawing omits the controller, cable channels, ribs and clip geometry. Check the assembly in three dimensions.</text></g></g></svg>"##);
    fs::write("shield/windows.svg", svg).unwrap();
}
