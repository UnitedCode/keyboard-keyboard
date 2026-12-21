//! Estimate distribution losses after U4 using the actual row populations and cable lanes.
use super::{Graph, Result};
use std::{fmt::Write, fs};

pub fn check(rows: &[Graph]) -> Result<()> {
    let cables = fs::read_to_string("segmented/ribbons.tsv")?;
    let drops = fs::read_to_string("segmented/distribution.tsv")?;
    let mut table = String::from(
        "row\tkeys\tlength_allowance_mm\trow_mA\tper_supply_contact_mA\tcable_loop_mohm\tfar_end_V\tground_lift_mV\n",
    );
    let mut total = 0;
    for (i, line) in cables.lines().skip(1).enumerate() {
        let g = &rows[i];
        let keys = g
            .components
            .values()
            .filter(|v| v.as_str() == "XL40L")
            .count();
        let mux = g
            .components
            .values()
            .filter(|v| v.as_str() == "SN74LV4051APWR")
            .count();
        assert_eq!(mux, 3);
        total += keys;
        let cols: Vec<_> = line.split('\t').collect();
        assert_eq!(cols[0].parse::<usize>()?, i + 1);
        // Measured path plus 20 mm for both insertions, slack and sample length.
        let length = cols[5].parse::<f64>()? + 20.;
        let current = keys as f64 * super::power::SENSOR_A + 0.001;
        // Screen at a hot 0.022 ohm mm²/m, 0.25 x 0.035 mm copper, 50 mΩ/end.
        let conductor = 0.022 * length / 1000. / (0.25 * 0.035) + 0.10;
        let feed = conductor / 2.;
        let ground = conductor / 4.;
        let d: Vec<f64> = drops
            .lines()
            .nth(i + 1)
            .unwrap()
            .split('\t')
            .map(str::parse)
            .collect::<std::result::Result<_, _>>()?;
        assert_eq!(d[0], (i + 1) as f64);
        let resistance = feed + ground;
        // Keep 25 mV deck allowance for loads other than the five row branches
        // and a separate 25 mV transient allowance.
        let worst =
            3.3 * 0.98 - 0.025 - 0.025 - current * resistance - d[1..].iter().sum::<f64>() / 1000.;
        let lift = current * ground + (d[2] + d[4]) / 1000.;
        assert!(worst > 3.10 && lift < 0.016);
        writeln!(
            table,
            "{}\t{keys}\t{length:.2}\t{:.1}\t{:.1}\t{:.1}\t{worst:.4}\t{:.2}",
            i + 1,
            current * 1000.,
            current * 500.,
            resistance * 1000.,
            lift * 1000.
        )?;
    }
    assert_eq!(total, 100);
    fs::write("segmented/row-power.tsv", table)?;
    Ok(())
}
