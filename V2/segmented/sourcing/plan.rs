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
const HALL: &str = "DRV5053RAQDBZR";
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
        if footprint == "MountingHole:MountingHole_2.2mm_M2" && board != "seed" {
            mounts += n;
        }
        if footprint.starts_with("MountingHole:")
            || footprint.starts_with("KK2:Guide_")
            || footprint == "KK2:Haptic_WirePair"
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
            assert_eq!(board, "seed");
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
            "seed"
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
        items.insert(("bare PCB", board, ""), 1);
    }
    items.insert(
        (
            "harness",
            "J31 keyed IDC breakout",
            "40 positions / 25 wired",
        ),
        1,
    );
    items.insert(
        ("hardware", "M2 screw and frame seat", "deck and rows only"),
        mounts,
    );
    for (part, spec, n) in [
        ("Interior spreader", "190 x 95 x 1 mm Al, isolated", 2),
        (
            "Exterior fin block",
            "190 x 95 x 14 mm black Al, 19 fins",
            2,
        ),
        (
            "Carrier bosses",
            "Al 2.2 mm thick, pair 16 x 14 and 8 x 30",
            1,
        ),
        ("Seed saddle", "1.5 mm Al, 8 mm strip, formed to sample", 1),
        ("U4 lid strip", "60 x 14 x 0.5 mm Al", 1),
        (
            "Dielectric interface kit",
            "TGP 3000 candidate, five pieces, thickness pending",
            1,
        ),
        (
            "Mounting set",
            "insulators, stops, bonding film, tray, feet and guards",
            1,
        ),
    ] {
        items.insert(("cooling HOLD", part, spec), n);
    }
    for (kind, part, spec) in [
        (
            "harness",
            "5 V pack to J32",
            "switched, fused to PH, 1 positive",
        ),
        ("harness", "J33 to J8", "PH to Micro-Fit 3.0, 1 positive"),
        ("harness", "J9 to speaker", "PH, 4 ohm floating load"),
        (
            "accessory",
            "protected battery",
            "V50 fixed 5 V USB-A, qualification pending",
        ),
        ("accessory", "OLED", "SSD1306 128x64 3.3 V I2C 0x3C"),
        (
            "accessory",
            "rear speaker",
            "4 ohm wired, magnetic test pending",
        ),
        (
            "option",
            "haptic driver",
            "DRV2605L 3.3 V I2C 0x5A, edge IN",
        ),
        ("option", "LRA", "VG1036001D trial, match driver profile"),
        (
            "option",
            "headphone stage",
            "active stereo line-input module at J2",
        ),
    ] {
        items.insert((kind, part, spec), 1);
    }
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

fn main() {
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
        let (qty, fit) = tables(PARTS, ROUTES);
        assert!(qty.contains("SOT-23-3\t100\t300\t10000\t500\t10500\t10800\n"));
        assert!(qty.contains("MX-1U\t95\t285\t9500\t475\t9975\t10260"));
        assert!(qty.contains("1u\tCapacitor_SMD"));
        assert_eq!(qty.matches("row cable HOLD").count(), 5);
        assert_eq!(qty.matches("cooling HOLD").count(), 7);
        assert!(qty.contains("19 fins\t2\t6\t200\t10\t210\t216"));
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
