//! Electrically ideal keyboard-keyboard carrier fixture, not a thermal model.
//! Wiring follows the PCB netlist: PC0/PA3/PB1/PA7/PA6/PC1/PC4/PA5/PA4,
//! then PA1, PA0 and PA2 for the three inhibited mux pairs.
use std::{
    fs,
    io::{self, BufWriter, Write},
    path::Path,
};

pub struct Carrier {
    inputs: [[u32; 8]; 15],
    last_channel: Option<u32>,
    pub scans: u64,
    pub max_gap_ns: u64,
    pub last_scan_ns: Option<u64>,
    pub gaps_over_2ms: u64,
}
impl Default for Carrier {
    fn default() -> Self {
        Self {
            inputs: [[1_650_000; 8]; 15],
            last_channel: None,
            scans: 0,
            max_gap_ns: 0,
            last_scan_ns: None,
            gaps_over_2ms: 0,
        }
    }
}
impl Carrier {
    /// Clear host observations while retaining voltages and mux position.
    pub fn clear_observations(&mut self) {
        self.scans = 0;
        self.max_gap_ns = 0;
        self.gaps_over_2ms = 0;
        self.last_scan_ns = None;
    }

    /// Write scan metrics and completed MIDI bytes in the reference format.
    pub fn save_capture(&self, prefix: &Path, now: u64, midi: &[(u64, u8)]) -> io::Result<()> {
        let mut stats_path = prefix.as_os_str().to_owned();
        stats_path.push(".keyboard.txt");
        let mut midi_path = prefix.as_os_str().to_owned();
        midi_path.push(".midi.csv");
        let mut bytes = BufWriter::new(fs::File::create(midi_path)?);
        writeln!(bytes, "completed_ns,byte")?;
        for (time, byte) in midi {
            writeln!(bytes, "{time},{byte}")?;
        }
        bytes.flush()?;
        fs::write(stats_path, format!(
            "elapsed_ns={now}\nscans={}\nmax_scan_gap_ns={}\nscan_gaps_over_2ms={}\nmidi_bytes={}\ninstant_uart=false\nhardware_equivalence=UNVERIFIED\nthermal_and_power_behavior=UNMODELED\n",
            self.scans, self.max_gap_ns, self.gaps_over_2ms, midi.len()
        ))
    }

    pub fn set_input(
        &mut self,
        mux: usize,
        channel: usize,
        microvolts: u32,
    ) -> Result<(), &'static str> {
        if mux >= 15 || channel >= 8 || microvolts > 3_300_000 {
            return Err("invalid carrier input");
        }
        self.inputs[mux][channel] = microvolts;
        Ok(())
    }
    pub fn sample(
        &mut self,
        adc: u32,
        pb: u32,
        pc: u32,
        pg: u32,
        now: u64,
    ) -> Result<u32, &'static str> {
        let channel = ((pg >> 10) & 1) | (((pg >> 11) & 1) << 1) | (((pb >> 4) & 1) << 2);
        let decoder = ((pc >> 8) & 1) | (((pc >> 9) & 1) << 1) | (((pc >> 10) & 1) << 2);
        let mux = match adc {
            10 => 0,
            15 => 1,
            5 => 2,
            7 => 3,
            3 => 4,
            11 => 5,
            4 => 6,
            19 => 7,
            18 => 8,
            17 if decoder < 2 => 9 + decoder,
            16 if (2..4).contains(&decoder) => 9 + decoder,
            14 if (4..6).contains(&decoder) => 9 + decoder,
            _ => return Err("ADC pin has no actively enabled carrier mux"),
        };
        if adc == 10 {
            if channel == 0 && self.last_channel == Some(7) {
                if let Some(last) = self.last_scan_ns {
                    let gap = now.saturating_sub(last);
                    self.max_gap_ns = self.max_gap_ns.max(gap);
                    self.gaps_over_2ms += u64::from(gap > 2_000_000);
                }
                self.last_scan_ns = Some(now);
                self.scans += 1;
            }
            self.last_channel = Some(channel);
        }
        if mux == 14 && channel < 4 {
            return Ok(0);
        }
        Ok(self.inputs[mux as usize][channel as usize])
    }
}

#[cfg(test)]
mod tests {
    use super::Carrier;

    #[test]
    fn paired_muxes_select_the_requested_sensor_without_mixing_outputs() {
        let mut board = Carrier::default();
        board.set_input(9, 4, 2_200_000).unwrap(); // AM10 X4 = HE71.
        board.set_input(10, 4, 1_100_000).unwrap(); // AM11 X4 = HE74.
        assert_eq!(board.sample(17, 1 << 4, 0, 0, 0).unwrap(), 2_200_000);
        assert_eq!(board.sample(17, 1 << 4, 1 << 8, 0, 0).unwrap(), 1_100_000);
        assert!(board.sample(17, 1 << 4, 1 << 9, 0, 0).is_err());
    }

    #[test]
    fn scans_are_gpio_selected_sweeps_and_not_calibration_reads() {
        let mut board = Carrier::default();
        for t in 0..64 {
            board.sample(10, 0, 0, 0, t).unwrap();
        }
        assert_eq!(board.scans, 0);
        for t in [1_000_000, 2_000_000, 12_200_000] {
            board.sample(10, 1 << 4, 0, 3 << 10, t - 1).unwrap();
            board.sample(10, 0, 0, 0, t).unwrap();
        }
        assert_eq!(board.scans, 3);
        assert_eq!(board.max_gap_ns, 10_200_000);
        assert_eq!(board.gaps_over_2ms, 1);
        assert!(board.set_input(15, 0, 0).is_err());
        assert!(board.set_input(0, 8, 0).is_err());
        assert!(board.set_input(0, 0, 3_300_001).is_err());
        assert_eq!(board.sample(14, 0, 5 << 8, 0, 0).unwrap(), 0);
    }
}
