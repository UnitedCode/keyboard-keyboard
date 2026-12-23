//! Replay the reference keyboard scenario on the standalone Rust host.
#[path = "native/carrier.rs"]
mod carrier;
use carrier::Carrier as Keyboard;
use sha2::{Digest, Sha256};
use std::{
    cell::RefCell,
    env,
    ffi::OsString,
    fs,
    path::{Path, PathBuf},
    rc::Rc,
    time::{SystemTime, UNIX_EPOCH},
};
use virtual_daisy::{
    board::Board,
    machine::{AdcTiming, Carrier, Error, InstructionPacing, Machine},
    rtt::Rtt,
};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

const HELP: &str = "Usage: native-replay --elf keyboard.elf --board rev7 --scenario actions.csv --out results/keyboard\n       [--instruction-pacing one-cycle|modeled] [--adc-timing modeled|immediate]";

enum Action<'a> {
    Input(usize, usize, u32),
    Save(&'a str),
    Reset,
}

fn parse_scenario(csv: &str) -> Result<Vec<(u64, Action<'_>)>> {
    let mut actions = Vec::new();
    let mut previous = 0;
    for (index, line) in csv.lines().enumerate() {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let fields: Vec<_> = line.split(',').collect();
        let parse = || -> Result<(u64, Action<'_>)> {
            let (time, action) = match fields.as_slice() {
                [time, "input", mux, channel, uv] => (
                    time,
                    Action::Input(mux.parse()?, channel.parse()?, uv.parse()?),
                ),
                [time, "save", label]
                    if !label.is_empty()
                        && label
                            .chars()
                            .all(|c| c.is_alphanumeric() || matches!(c, '-' | '_')) =>
                {
                    (time, Action::Save(label))
                }
                [time, "reset"] => (time, Action::Reset),
                _ => return Err("expected input, save or reset action".into()),
            };
            let time = time.parse()?;
            if time < previous {
                return Err("timestamp is before the previous action".into());
            }
            Ok((time, action))
        };
        let (time, action) = parse().map_err(|e| format!("Scenario line {}: {e}", index + 1))?;
        actions.push((time, action));
        previous = time;
    }
    if actions.is_empty() {
        return Err("Scenario needs at least one timestamped action".into());
    }
    Ok(actions)
}

struct Fixture(Rc<RefCell<Keyboard>>);

impl Carrier for Fixture {
    fn i2c_ack(&mut self, bus: u8, address: u8, read: bool) -> bool {
        (bus, address, read) == (1, 0x3c, false)
    }

    fn i2c_write(&mut self, _: u8, _: u8, _: &[u8]) -> std::result::Result<(), Error> {
        // The OLED acknowledges firmware writes. This replay only records MIDI and scans.
        Ok(())
    }

    fn adc_input(
        &mut self,
        _: u8,
        channel: u8,
        outputs: &[u16; 11],
        now: u64,
    ) -> std::result::Result<u32, Error> {
        self.0
            .borrow_mut()
            .sample(
                channel.into(),
                outputs[1].into(),
                outputs[2].into(),
                outputs[6].into(),
                now,
            )
            .map_err(Error::from)
    }
}

fn replay(
    machine: &mut Machine,
    keyboard: &RefCell<Keyboard>,
    directory: &Path,
    actions: Vec<(u64, Action<'_>)>,
    midi: &mut Vec<(u64, u8)>,
    rtt: &mut Option<Rtt>,
) -> Result<()> {
    for (time, action) in actions {
        while machine.time_ns() < time {
            let end = time.min(machine.time_ns().saturating_add(100_000_000));
            let result = machine.run_until(end, 80_000_000);
            if let Some(log) = rtt {
                log.drain(machine)?;
            }
            result?;
            midi.extend(machine.take_serial());
        }
        match action {
            Action::Input(mux, channel, uv) => keyboard.borrow_mut().set_input(mux, channel, uv)?,
            Action::Save(label) => keyboard.borrow().save_capture(
                &directory.join(format!("keyboard.{label}")),
                machine.time_ns(),
                midi,
            )?,
            Action::Reset => {
                midi.clear();
                keyboard.borrow_mut().clear_observations();
            }
        }
    }
    Ok(())
}

fn main() {
    let args: Vec<_> = env::args_os().skip(1).collect();
    if let Err(error) = run(&args) {
        eprintln!("{error}");
        std::process::exit(1);
    }
}

fn capture_directory(root: &Path) -> Result<PathBuf> {
    fs::create_dir_all(root)?;
    let stamp = SystemTime::now().duration_since(UNIX_EPOCH)?.as_millis();
    for index in 0.. {
        let path = root.join(format!("{stamp}-{index:02}"));
        match fs::create_dir(&path) {
            Ok(()) => return Ok(path),
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error.into()),
        }
    }
    unreachable!()
}

pub fn run(args: &[OsString]) -> Result<()> {
    if args.is_empty() || args.iter().any(|arg| arg == "-h" || arg == "--help") {
        println!("{HELP}");
        return Ok(());
    }
    if !args.len().is_multiple_of(2) {
        return Err(format!("A native-replay option is missing its value\n{HELP}").into());
    }
    let mut elf = None;
    let mut board = None;
    let mut scenario = None;
    let mut out = None;
    let mut pacing = InstructionPacing::OneCycle;
    let mut adc_timing = AdcTiming::Modeled;
    for [option, value] in args.as_chunks::<2>().0 {
        match option.to_str() {
            Some("--elf") => elf = Some(PathBuf::from(value)),
            Some("--board") => {
                board = Some(
                    value
                        .to_str()
                        .ok_or("Board must be UTF-8")?
                        .parse::<Board>()?,
                )
            }
            Some("--scenario") => scenario = Some(PathBuf::from(value)),
            Some("--out") => out = Some(PathBuf::from(value)),
            Some("--instruction-pacing") => {
                pacing = match value.to_str() {
                    Some("modeled") => InstructionPacing::Modeled,
                    Some("one-cycle") => InstructionPacing::OneCycle,
                    _ => return Err("instruction pacing must be modeled or one-cycle".into()),
                }
            }
            Some("--adc-timing") => {
                adc_timing = match value.to_str() {
                    Some("modeled") => AdcTiming::Modeled,
                    Some("immediate") => AdcTiming::Immediate,
                    _ => return Err("ADC timing must be modeled or immediate".into()),
                };
            }
            _ => return Err(format!("Unknown option {}\n{HELP}", option.to_string_lossy()).into()),
        }
    }
    let board = board.ok_or("Select the firmware's physical revision with --board")?;
    let firmware = fs::read(elf.ok_or("Supply --elf keyboard.elf")?)?;
    let csv = fs::read_to_string(scenario.ok_or("Supply --scenario actions.csv")?)?;
    let actions = parse_scenario(&csv)?;
    let mut machine = Machine::from_elf(board, &firmware)?;
    machine.set_instruction_pacing(pacing)?;
    machine.set_adc_timing(adc_timing)?;
    let keyboard = Rc::new(RefCell::new(Keyboard::default()));
    machine.attach(Box::new(Fixture(keyboard.clone())));
    let directory = capture_directory(&out.ok_or("Supply --out DIRECTORY")?)?;
    let hash = format!("{:x}", Sha256::digest(&firmware));
    fs::write(directory.join("firmware.elf"), &firmware)?;
    fs::write(directory.join("scenario.csv"), csv.as_bytes())?;
    let mut midi = Vec::new();
    let mut rtt = Rtt::open(&firmware, &directory.join("keyboard.rtt"))?;
    let mut failure = replay(
        &mut machine,
        &keyboard,
        &directory,
        actions,
        &mut midi,
        &mut rtt,
    )
    .err()
    .map(|error| error.to_string());
    midi.extend(machine.take_serial());
    keyboard
        .borrow()
        .save_capture(&directory.join("keyboard"), machine.time_ns(), &midi)?;
    let cfsr = machine.read32(0xe000_ed28)?;
    let hfsr = machine.read32(0xe000_ed2c)?;
    if (cfsr != 0 || hfsr != 0) && failure.is_none() {
        failure = Some("Firmware recorded a CPU fault".into());
    }
    let status = if failure.is_none() {
        "completed"
    } else {
        "failed"
    };
    let adc_timing = match adc_timing {
        AdcTiming::Modeled => "modeled",
        AdcTiming::Immediate => "immediate",
    };
    fs::write(directory.join("report.txt"),format!(
        "backend=rust\nrunner_version={}\nboard={}\nfirmware_sha256={hash}\ninstruction_pacing={pacing}\nadc_timing={adc_timing}\nstatus={status}\nelapsed_ns={}\nfinal_pc=0x{:08x}\ncfsr=0x{cfsr:08x}\nhfsr=0x{hfsr:08x}\nerror={}\n",
        env!("CARGO_PKG_VERSION"),board.id(),machine.time_ns(),machine.registers()[15],failure.as_deref().unwrap_or("none")
    ))?;
    println!("Saved {}", directory.display());
    if let Some(error) = failure {
        return Err(format!("{error}; capture saved at {}", directory.display()).into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{parse_scenario, Action};

    #[test]
    fn same_timestamp_actions_keep_their_script_order() {
        let actions = parse_scenario(
            "# keyboard replay\r\n10,save,first\r\n10,reset\r\n10,input,0,4,2200000\r\n",
        )
        .unwrap();
        assert!(matches!(
            actions.as_slice(),
            [
                (10, Action::Save("first")),
                (10, Action::Reset),
                (10, Action::Input(0, 4, 2_200_000))
            ]
        ));
    }

    #[test]
    fn timestamps_and_capture_labels_are_checked_before_running() {
        assert!(parse_scenario("10,reset\n9,save,earlier").is_err());
        assert!(parse_scenario("10,save,../outside").is_err());
        assert!(parse_scenario("10,input,0,4,invalid").is_err());
    }
}
