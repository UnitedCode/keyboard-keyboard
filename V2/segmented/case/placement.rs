// Search in case coordinates. Search a few lateral trims near the gaps between sensors.
use super::*;
type Layout = [P; 10];
const COUNTS: f64 = 0.2 * 0.02225 * 4095. / 3.3;
fn distance(p: P, [x, y, z]: P) -> f64 {
    (p[0] - x).hypot(p[1] - y).hypot(p[2] - z - 1.4)
}
pub(super) fn sensors() -> [P; 100] {
    let mut out = [[0.; 3]; 100];
    for i in 1..=5 {
        let rr = rows(&format!("row-{i}/channels.tsv"));
        let mid = rr.iter().map(|r| -n(&r[5])).sum::<f64>() / rr.len() as f64;
        let (s, c) = ((mid - MID) / 272.135).sin_cos();
        for r in rr {
            let off = -n(&r[7]) - mid;
            out[r[3].parse::<usize>().unwrap() - 1] = rotate([
                n(&r[6]),
                MID + 273.135 * s + off * c,
                272.135 - 273.135 * c + off * s,
            ]);
        }
    }
    assert!(out.iter().all(|p| *p != [0.; 3]));
    out
}

struct Choice {
    pair: [P; 2],
    field: [f64; 100],
    movement: f64,
}
fn choices(base: &Base, r: usize, locations: &[P; 100], trim: [f64; 2], limit: f64) -> Vec<Choice> {
    let [mut left, mut right] = [ORIGINAL[2 * r], ORIGINAL[2 * r + 1]];
    left[0] += trim[0];
    right[0] += trim[1];
    let fixed = parts(ORIGINAL);
    let mut ceiling = vec![];
    surfaces(|_, p| {
        if (p[1] - left[1]).abs() <= 13.125
            && [left, right].iter().any(|a| (p[0] - a[0]).abs() <= 4.625)
        {
            ceiling.push(p);
        }
    });
    let mut list = vec![];
    // Keep the motor center in its own nominal row lane, within half
    // a 19 mm pitch of the sensor centerline in the case plan view.
    let a = n(&rows("fit.tsv")[r + 1][5]).to_radians();
    let lane = rotate([CENTER, MID + 273.135 * a.sin(), 272.135 - 273.135 * a.cos()])[1];
    for tick in -32..=32 {
        let y = left[1] + tick as f64 * 0.25;
        if (y - lane).abs() > 9.5 {
            continue;
        }
        let mut floor = -100.0_f64;
        let mut top = 100.0_f64;
        let mut obstruction = false;
        for [x, _, _] in [left, right] {
            for i in -18..=18 {
                for j in -18..=18 {
                    floor = floor.max(base.z(x + i as f64 / 4., y + j as f64 / 4.));
                }
            }
            // Covers nominal, both Y offsets and worst Z at any intermediate Y.
            for &[u, v, h] in &ceiling {
                if (u - x).abs() <= 4.625 && (v - y).abs() <= 5.125 {
                    top = top.min(h - 0.5);
                }
            }
            for &Part(_, [u, v, _], [w, d, _]) in &fixed[..fixed.len() - 10] {
                if x + 5. > u && x - 5. < u + w && y + 5. > v && y - 5. < v + d {
                    obstruction = true;
                }
            }
        }
        if obstruction {
            continue;
        }
        // Retain at least the previous worst floor and stack tolerances.
        // At each Y try the lowest feasible Z to favor the nearby sensors.
        for dz in (-20..=50).rev() {
            let z = left[2] - dz as f64 * 0.05;
            if z - floor < 0.245 || top - z - 2.8 < 0.239 {
                continue;
            }
            let movement = (left[1] - y)
                .hypot(left[2] - z)
                .hypot(trim[0].abs().max(trim[1].abs()));
            if movement > limit {
                continue;
            }
            let pair = [[left[0], y, z], [right[0], y, z]];
            assert!(locations
                .iter()
                .all(|p| p[2] > z + 1.4 || (p[1] - y).abs() > 10.));
            let field = locations.map(|p| {
                pair.iter()
                    .map(|&q| COUNTS * (10. / distance(p, q)).powi(3))
                    .sum()
            });
            list.push(Choice {
                pair,
                field,
                movement,
            });
            break;
        }
    }
    list
}

#[derive(Default)]
struct Best {
    layout: Layout,
    peak: f64,
    rms: f64,
}
fn visit(options: &[Vec<Choice>], r: usize, layout: &mut Layout, sum: [f64; 100], best: &mut Best) {
    for q in &options[r] {
        if r > 0 && layout[2 * r - 2][1] - q.pair[0][1] < 10. {
            continue;
        }
        let mut next = [0.; 100];
        let mut high = 0.0_f64;
        for (i, x) in next.iter_mut().enumerate() {
            *x = sum[i] + q.field[i];
            high = high.max(*x);
        }
        if high > best.peak {
            continue;
        }
        layout[2 * r..2 * r + 2].copy_from_slice(&q.pair);
        if r < 4 {
            visit(options, r + 1, layout, next, best);
        } else {
            let rms = (next.iter().map(|v| v * v).sum::<f64>() / 100.).sqrt();
            if high < best.peak || rms < best.rms {
                best.peak = high;
                best.layout = *layout;
                best.rms = rms;
            }
        }
    }
}

fn metrics(pairs: Layout, loc: &[P; 100]) -> [f64; 100] {
    loc.map(|p| {
        pairs
            .iter()
            .map(|&q| COUNTS * (10. / distance(p, q)).powi(3))
            .sum()
    })
}

pub(super) fn search(base: &Base) -> Layout {
    let loc = sensors();
    let before = metrics(ORIGINAL, &loc);
    let mut reference = format!("sensor\t{}\n", NAMES.join("\t"));
    for (i, &p) in loc.iter().enumerate() {
        write!(reference, "HE{}", i + 1).unwrap();
        for q in ORIGINAL {
            write!(reference, "\t{:.6}", distance(p, q)).unwrap();
        }
        reference.push('\n');
    }
    fs::write("case/original-mm.tsv", reference).unwrap();
    let mut report=String::from("family\tmax_move_mm\trow_options\tpeak_counts\tRMS_counts\tlimiter\tY_centers_mm\tZ_bases_mm\n");
    let mut best = Best {
        peak: f64::INFINITY,
        ..Default::default()
    };
    // Fixed patterns keep the displacement along each beam small. The lower
    // rows are staggered to share pickup between adjacent sensor positions.
    let fixed = [[0.; 2]; 5];
    let fine = [[0., 0.], [0., 0.], [0.25, 0.], [-1.1, 0.75], [0.85, 0.15]];
    let aligned = [[0., 0.], [0., 0.], [0.25, 0.], [-0.25, 0.5], [0.25, 0.25]];
    for (label, trim, limit) in [
        ("original", fixed, 0.),
        ("fixed_x", fixed, 3.),
        ("fixed_x", fixed, 5.),
        ("fixed_x", fixed, 7.5),
        ("centered", aligned, 7.5),
        ("staggered", fine, 5.),
        ("staggered", fine, 6.5),
        ("staggered", fine, 7.5),
    ] {
        let opts: Vec<_> = (0..5)
            .map(|r| choices(base, r, &loc, trim[r], limit))
            .collect();
        let mut trial = Best {
            peak: f64::INFINITY,
            ..Default::default()
        };
        if limit == 0. {
            trial = Best {
                layout: ORIGINAL,
                peak: before.into_iter().fold(0., f64::max),
                rms: (before.iter().map(|v| v * v).sum::<f64>() / 100.).sqrt(),
            };
        } else {
            visit(&opts, 0, &mut ORIGINAL.clone(), [0.; 100], &mut trial);
        }
        assert!(trial.peak.is_finite(), "{label} {limit}");
        let fields = metrics(trial.layout, &loc);
        let (k, peak) = fields
            .iter()
            .enumerate()
            .max_by(|a, b| a.1.total_cmp(b.1))
            .unwrap();
        assert!((peak - trial.peak).abs() < 1e-10);
        let coords = |axis: usize| {
            trial
                .layout
                .iter()
                .step_by(2)
                .map(|q| format!("{:.2}", q[axis]))
                .collect::<Vec<_>>()
                .join(",")
        };
        let counts = if limit == 0. {
            String::from("reference")
        } else {
            opts.iter()
                .map(|v| v.len().to_string())
                .collect::<Vec<_>>()
                .join(",")
        };
        writeln!(
            report,
            "{label}\t{limit}\t{counts}\t{:.4}\t{:.4}\tHE{}\t{}\t{}",
            trial.peak,
            trial.rms,
            k + 1,
            coords(1),
            coords(2)
        )
        .unwrap();
        for (r, options) in opts.iter().enumerate() {
            assert!(
                limit == 0.
                    || options
                        .iter()
                        .any(|q| q.movement <= limit && q.pair == trial.layout[2 * r..2 * r + 2])
            );
        }
        if trial.peak < best.peak {
            best = trial;
        }
    }
    println!("{report}");
    fs::write("case/search.tsv", report).unwrap();
    let result = best.layout;
    let after = metrics(result, &loc);
    chart(result, before, after);
    assert!(best.peak < 0.7 * before.into_iter().fold(0., f64::max));
    // Same rigid translations as the stack clearance trials. Retain the
    // sum of all ten gains since the step test uses equal aligned fields.
    let mut corners = String::from("layout\tdy_mm\tdz_mm\tsensor\tsummed_gain\n");
    for (name, layout) in [("original", ORIGINAL), ("selected", result)] {
        for (dy, dz) in [(0., 0.), (-0.5, -0.5), (0.5, -0.5), (-0.5, 0.5), (0.5, 0.5)] {
            let pts = loc.map(|[x, y, z]| [x, y + dy, z + dz]);
            for (i, counts) in metrics(layout, &pts).into_iter().enumerate() {
                writeln!(
                    corners,
                    "{name}\t{dy}\t{dz}\tHE{}\t{:.9}",
                    i + 1,
                    counts / COUNTS
                )
                .unwrap();
            }
        }
    }
    fs::write("case/corners.tsv", corners).unwrap();
    let mut table = String::from("sensor\tbefore_counts\tafter_counts\tdifference_counts\n");
    for (i, (a, b)) in before.into_iter().zip(after).enumerate() {
        writeln!(table, "HE{}\t{a:.4}\t{b:.4}\t{:.4}", i + 1, b - a).unwrap();
    }
    fs::write("case/changes.tsv", table).unwrap();
    let mut table =
        String::from("zone\told_x\told_y\told_base_z\tx\ty\tbase_z\tdx\tdy\tdz\tmove_mm\n");
    for ((id, a), b) in NAMES.into_iter().zip(ORIGINAL).zip(result) {
        let mut len = 0.0_f64;
        write!(table, "{id}").unwrap();
        for v in a.into_iter().chain(b) {
            write!(table, "\t{v:.2}").unwrap();
        }
        for j in 0..3 {
            let d = b[j] - a[j];
            len = len.hypot(d);
            write!(table, "\t{d:.2}").unwrap();
        }
        assert!(len <= 7.5 && (b[0] - a[0]).abs() <= 1.101);
        writeln!(table, "\t{len:.3}").unwrap();
    }
    fs::write("case/mounts.tsv", table).unwrap();
    result
}

// Same horizontal scale for every sensor, ordered by original exposure.
fn chart(result: Layout, before: [f64; 100], after: [f64; 100]) {
    let mut order: Vec<_> = (0..100).collect();
    order.sort_by(|&a, &b| before[b].total_cmp(&before[a]));
    let mut s = String::from(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="1120" height="570" viewBox="0 0 1120 570">
<rect width="1120" height="570" fill="#f7f6f0"/>
<g font-family="Arial" fill="#142f36">
<text x="40" y="52" font-size="30" font-weight="bold">Moving the ten row actuators</text>
<text x="40" y="84" font-size="17">Predicted Hall pickup in ADC counts   /   Ten aligned fields at 0.20 mT each at 10 mm</text>
<g font-size="16">
<text x="40" y="134" font-weight="bold">Ten highest original readings</text>
<circle cx="370" cy="129" r="6" fill="#be5727"/><text x="385" y="134">Original</text>
<circle cx="485" cy="129" r="6" fill="#006e65"/><text x="500" y="134">Moved</text>"##,
    );
    for i in 0..=7 {
        let x = 112 + 65 * i;
        writeln!(s,r##"<path d="M{x} 157 V485" stroke="#d7ded9"/><text x="{x}" y="508" text-anchor="middle">{i}</text>"##).unwrap();
    }
    for (row, &i) in order.iter().take(10).enumerate() {
        let y = 174 + row * 33;
        let a = 112. + 65. * before[i];
        let b = 112. + 65. * after[i];
        writeln!(s,r##"<text x="40" y="{}">HE{}</text><path d="M{a:.1} {y} H{b:.1}" stroke="#a4b3b2" stroke-width="3"/><circle cx="{a:.1}" cy="{y}" r="6" fill="#be5727"/><circle cx="{b:.1}" cy="{y}" r="6" fill="#006e65"/>"##,y+5,i+1).unwrap();
    }
    let peak = after.into_iter().fold(0., f64::max);
    writeln!(s,r##"<rect x="620" y="116" width="457" height="393" rx="12" fill="#14383e"/><g fill="#f7f6f0">
<text x="650" y="156" font-size="18">Peak across all 100 sensors</text>
<text x="650" y="208" font-size="40" fill="#a0ebd5" font-weight="bold">{:.2} to {peak:.2} counts</text>
<text x="650" y="245" font-size="18">{:.1}% lower peak at the same drive</text>
<path d="M650 277 H1040" stroke="#538080"/>
<text x="650" y="317" font-size="18" font-weight="bold">Tab shifts along the case</text>"##,before[order[0]],100.*(1.-peak/before[order[0]])).unwrap();
    for i in 0..5 {
        let dy = result[2 * i][1] - ORIGINAL[2 * i][1];
        let direction = if dy > 0. { "rear" } else { "front" };
        writeln!(s,r##"<text x="650" y="{}">Row {}</text><text x="770" y="{}">{:.2} mm toward the {direction}</text>"##,352+i*30,i+1,352+i*30,dy.abs()).unwrap();
    }
    s.push_str(r##"</g><text x="40" y="548" fill="#526569">Inverse-cube field model. The actuator leakage field still needs to be measured.</text></g></g></svg>"##);
    fs::write("case/placement.svg", s).unwrap();
}
