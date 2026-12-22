//! Run in V2/segmented. Recreate the remote Seed purchasing tables from the PCB audit.
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt::Write,
    fs,
};

const BUILD: usize = 100;
const PILOT: usize = 3;
const SPARE: usize = 5;
const FFC: &str = "FH12-12S-0.5SH";
const HALL: &str = "XL40L";
const SEED: &str = "Seed3";

fn tables(parts: &str, routes: &str) -> (String, String) {
    let mut items = BTreeMap::new();
    let mut boards = BTreeSet::new();
    let mut refs = BTreeSet::new();
    let mut key_sites = 0;
    let mut mounts = 0;
    let mut sockets = BTreeSet::new();
    for line in parts.lines().skip(1) {
        let [board, value, footprint, _, qty, names]: [&str; 6] =
            line.split('\t').collect::<Vec<_>>().try_into().unwrap();
        boards.insert(board);
        let n: usize = qty.parse().unwrap();
        assert_eq!(n, names.split(", ").count());
        for name in names.split(", ") {
            assert!(refs.insert((board, name)), "duplicate {board} {name}");
            if value == FFC {
                sockets.insert(format!("{board}/{name}"));
            }
        }
        if footprint == "MountingHole:MountingHole_2.2mm_M2" && board != "sidecar" {
            mounts += n;
        }
        if footprint.starts_with("MountingHole:")
            || footprint.starts_with("KK2:Guide_")
            || footprint == "KK2:Haptic_WirePair"
            || footprint.starts_with("Connector_Wire:SolderWire")
            || footprint == "Panel:M2_recess"
            || value.starts_with("DNP")
            || matches!(value, "5V WIRE" | "DIN WIRE" | "23 WIRE")
            || (value == "Electrosmith_Daisy_Seed_Rev4" && board == "controller")
        {
            continue;
        }
        let (kind, label) = if footprint.starts_with("HE60:") {
            key_sites += n;
            (
                "magnetic key site",
                footprint.strip_prefix("HE60:MX-").unwrap(),
            )
        } else if value == SEED {
            assert_eq!(board, "sidecar");
            ("Seed3 65MB", value)
        } else {
            ("PCB component", value)
        };
        *items.entry((kind, label, footprint)).or_insert(0usize) += n;
    }
    assert_eq!(
        boards,
        BTreeSet::from([
            "controller",
            "row-1",
            "row-2",
            "row-3",
            "row-4",
            "row-5",
            "sidecar"
        ])
    );
    assert_eq!(mounts, 62);
    assert_eq!(key_sites, 100);
    for (name, count) in [(SEED, 1), (HALL, 100), (FFC, 10), ("SN74LV4051APWR", 20)] {
        assert_eq!(
            items
                .iter()
                .filter(|((_, v, _), _)| *v == name)
                .map(|(_, q)| q)
                .sum::<usize>(),
            count,
            "review {name}"
        );
    }
    for board in boards {
        let stack = if board == "sidecar" {
            "2 layers, 1.2 mm FR4, 70 um nominal both faces, 60 um min finished, 20 um min hole plating"
        } else {
            "2 layers, 1.0 mm FR4, 35 um Cu"
        };
        items.insert(("bare PCB", board, stack), 1);
    }
    items.insert(
        (
            "harness",
            "J31 low profile wire loom",
            "40 positions / 23 wired",
        ),
        1,
    );
    items.insert(
        ("hardware", "M2 screw and frame seat", "deck and rows only"),
        mounts,
    );
    items.insert(("harness", "DIN wired tails", "J4 and J5, low profile"), 2);
    for (kind, part, spec) in [
        (
            "hardware",
            "Seed3 SWD header",
            "Samtec FTS-105-01-L-D, center 5 pairs, confirm fit",
        ),
        (
            "hardware",
            "Seed3 mounting",
            "3.10 mm board gap, solder in fixture",
        ),
        (
            "harness",
            "power harness",
            "J62 to S13 input, S13 output to J40 only, pin 1 positive",
        ),
        ("harness", "J33 to J8", "PH to soldered pair, 1 positive"),
        ("hardware", "J10 speaker shunt", "2.54 mm, fit to enable U3"),
        ("harness", "J9 to speaker", "PH, 8 ohm floating load"),
        (
            "accessory",
            "J68 thermal cutout",
            "normally closed with insulated leads, trip point HOLD",
        ),
        (
            "hardware",
            "J32 Seed shunt",
            "2.54 mm, >=1 A, <=20 mOhm hot incl contacts, fitted",
        ),
        (
            "thermal",
            "carrier pad",
            "TGP 1300 6.35 mm, shaped 112x35 blank, HOLD fit and K/W",
        ),
        (
            "thermal",
            "seam pad",
            "TGP 5000, one continuous strip, HOLD fit and K/W",
        ),
        (
            "accessory",
            "OLED",
            "ShillehTek 0.96 white SSD1306 128x64 3.3 V I2C 0x3C, <=40 mA all on, match J3 by function",
        ),
        (
            "accessory",
            "rear speaker",
            "SparkFun COM-09151 8 ohm 0.5 W, magnetic test pending",
        ),
        ("accessory", "converter", "Pololu S13V20F5 #4085"),
        (
            "accessory",
            "J71 warning LED",
            "amber, insulated leads, cathode to pin 1",
        ),
        (
            "option",
            "J69 power switch",
            "future latching dry contact only with R74 removed",
        ),
    ] {
        items.insert((kind, part, spec), 1);
    }
    items.insert(("option", "LRA", "VG0825001U wired, row mount HOLD"), 10);
    let mut fit = String::from(
        "row\tdeck\tpath_mm\tmodel_radius_mm\tsample_mm\tresidual_at_3mm\tresidual_at_3.5mm\tresidual_at_4mm\tstatus\n",
    );
    assert_eq!(
        routes.lines().next().unwrap().split('\t').nth(5),
        Some("mouth_path_mm")
    );
    let mut rows = 0;
    for (i, line) in routes.lines().skip(1).enumerate() {
        let fields: Vec<_> = line.split('\t').collect();
        let row = i + 1;
        assert_eq!(fields[0], row.to_string());
        let deck = fields[1];
        assert_eq!(deck, format!("J{}", 20 + row));
        assert!(sockets.remove(&format!("controller/{deck}")));
        assert!(sockets.remove(&format!("row-{row}/J1")));
        items.insert(("row cable HOLD", deck, "12 way same face 0.5 mm"), 1);
        let path: f64 = fields[5].parse().unwrap();
        let sample = [30, 30, 50, 76, 101][i];
        let residual = |depth: f64| sample as f64 - path - 2.0 * depth;
        let status = if row == 1 {
            "30 mm comparison only / RFQ flex"
        } else {
            "mock-up only"
        };
        writeln!(
            fit,
            "R{row}\t{deck}\t{path:.3}\t{}\t{sample}\t{:+.3}\t{:+.3}\t{:+.3}\t{status}",
            fields[6],
            residual(3.),
            residual(3.5),
            residual(4.)
        )
        .unwrap();
        rows += 1;
    }
    assert_eq!(rows, 5);
    assert!(sockets.is_empty());
    let mut out = String::from(
        "class\tvalue_or_site\tfootprint_or_spec\tper_instrument\tpilot_3\tbuild_100\tspares_5\tproduction_with_spares\tboth_lots\n",
    );
    for ((kind, label, fp), n) in items {
        writeln!(
            out,
            "{kind}\t{label}\t{fp}\t{n}\t{}\t{}\t{}\t{}\t{}",
            n * PILOT,
            n * BUILD,
            n * SPARE,
            n * (BUILD + SPARE),
            n * (BUILD + SPARE + PILOT)
        )
        .unwrap();
    }
    (out, fit)
}

// Changes relative to the standard speaker build. Leave baseline orders alone.
fn fan_delta(parts: &str) -> String {
    let mut out = String::from(
        "action\tref\tpart\tpackage_or_note\tper_unit\tpilot_3\tbuild_100\twith_5_spare\n",
    );
    let mut count = 0;
    for line in parts.lines().skip(1) {
        let [board, value, package, _, n, r]: [&str; 6] =
            line.split('\t').collect::<Vec<_>>().try_into().unwrap();
        if let Some(part) = value
            .strip_prefix("DNP - fan only (")
            .and_then(|x| x.strip_suffix(')'))
        {
            assert_eq!((board, n), ("controller", "1"));
            let part = if r == "J90" { "BM02B-SRSS-TB" } else { part };
            writeln!(
                out,
                "fit\t{r}\t{part}\t{package}\t1\t{PILOT}\t{BUILD}\t{}",
                BUILD + SPARE
            )
            .unwrap();
            count += 1;
        }
    }
    assert_eq!(count, 9);
    for (action, r, part, note) in [
        ("omit", "J9", "EXT 8R BTL", "no speaker socket"),
        ("omit", "J10 speaker shunt", "2.54 mm", "leave RUN open"),
        ("omit", "J9 lead", "PH pair", "no speaker lead"),
        (
            "omit",
            "speaker",
            "COM-09151",
            "install fan at factory grille instead",
        ),
        (
            "fit",
            "fan",
            "MF25100V3-10000-A99",
            "HOLD for spin-up and fit",
        ),
        (
            "fit",
            "J90 lead",
            "SHR-02V-S assembly",
            "2 conductors, verify crimps, 1 positive",
        ),
        (
            "fit",
            "adapter",
            "fan-ring.stl",
            "prototype, verify retention",
        ),
    ] {
        writeln!(
            out,
            "{action}\t{r}\t{part}\t{note}\t1\t{PILOT}\t{BUILD}\t{}",
            BUILD + SPARE
        )
        .unwrap();
    }
    out
}
fn main() {
    fs::write(
        "sourcing/fan-delta.tsv",
        fan_delta(&fs::read_to_string("parts.tsv").unwrap()),
    )
    .unwrap();
    let (qty, fit) = tables(
        &fs::read_to_string("parts.tsv").unwrap(),
        &fs::read_to_string("ribbons.tsv").unwrap(),
    );
    fs::write("sourcing/quantities.tsv", qty).unwrap();
    fs::write("sourcing/cable-fit.tsv", fit).unwrap();
}

#[cfg(test)]
mod tests {
    use super::*;
    const PARTS: &str = include_str!("../parts.tsv");
    const ROUTES: &str = include_str!("../ribbons.tsv");
    #[test]
    fn production_and_pilot() {
        let delta = fan_delta(PARTS);
        assert_eq!(delta.lines().count(), 17);
        assert!(delta.contains("omit\tJ10 speaker shunt"));
        assert!(
            delta.contains("MAX4785EXK+T")
                && delta.contains("TLV803EA43DBZR")
                && delta.contains("MAX6502UKP045+T")
        );
        let (qty, fit) = tables(PARTS, ROUTES);
        assert!(qty.contains("SOT-23-3\t100\t300\t10000\t500\t10500\t10800\n"));
        assert!(qty.contains("MX-1U\t95\t285\t9500\t475\t9975\t10260"));
        assert!(qty.contains("1u\tCapacitor_SMD"));
        assert!(qty.contains("J10 speaker shunt"));
        assert!(!qty.contains("MAX4785") && !qty.contains("FAN_SH") && qty.contains("COM-09151"));
        assert_eq!(qty.matches("row cable HOLD").count(), 5);
        assert!(qty.contains("VG0825001U wired, row mount HOLD\t10\t30\t1000\t50\t1050\t1080"));
        assert_eq!(qty.matches("DRV2605L").count(), 1);
        assert_eq!(qty.matches("bare PCB").count(), 7);
        assert_eq!(qty.matches("60 um min finished").count(), 1);
        assert!(qty.contains("<=40 mA all on"));
        assert!(!qty.contains("AlN") && !qty.contains("LM66100") && !qty.contains("PACK_5V"));
        assert_eq!(qty.matches("thermal\t").count(), 2);
        assert!(qty.contains("SEED_ISOLATE") && qty.contains("J32 Seed shunt"));
        assert_eq!(qty.matches("FTS-105-01-L-D").count(), 1);
        assert!(qty.contains("TPS259470LRPW") && qty.contains("S13V20F5"));
        for value in [
            "LM4041A12IDBZR",
            "2k49_0.1%",
            "86k6_0.1%",
            "15n_50V",
            "USB-C_MIDI_5V_1A5_or_3A",
        ] {
            assert!(qty.contains(value), "missing {value}");
        }
        assert!(!qty.contains("battery") && !qty.contains("SolderWire") && !qty.contains("DNP"));
        assert!(qty.contains("VSSOP-10_3x3mm_P0.5mm\t10\t30\t1000\t50\t1050\t1080"));
        assert!(qty.contains("TCA9548APWR"));
        assert!(fit.contains("30\t+12.464\t+11.464\t+10.464"));
        assert!(fit.contains("50\t-0.304\t-1.304\t-2.304"));
    }
    #[test]
    #[should_panic]
    fn wrong_deck_socket() {
        tables(PARTS, &ROUTES.replace("J24", "J25"));
    }
    #[test]
    #[should_panic]
    fn missing_row() {
        tables(PARTS, ROUTES.split("5\tJ25").next().unwrap());
    }
    #[test]
    #[should_panic]
    fn missing_sensor() {
        tables(&PARTS.replacen(HALL, "other", 1), ROUTES);
    }
}
