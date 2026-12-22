//! Compare exported KiCad pins with the assembly schedule before starting the instrument.
use super::{Graph, Result, pin};

fn audio(card: &Graph, deck: &Graph, pins: [usize; 4]) -> Result<()> {
    for (i, port) in ["J80.T", "J80.R1", "J81.T", "J81.R1"]
        .into_iter()
        .enumerate()
    {
        let seed = format!("A1.{}", pins[i]);
        card.connected(&seed, port)?;
        if i < 2 {
            assert_eq!(card.nets[card.net(port)?].len(), 2);
            assert!(
                card.net(&format!("J31.{}", 16 + i))?
                    .starts_with("unconnected-")
            );
            assert!(deck.net(&seed)?.starts_with("unconnected-"));
        } else {
            card.connected(port, &format!("J31.{}", pins[i]))?;
            deck.connected(&seed, &format!("R{}.1", 7 + i))?;
        }
    }
    for pad in ["J80.R2", "J80.S", "J81.R2", "J81.S"] {
        pin(card, pad, "GND")?;
    }
    Ok(())
}

// Panel DIN contacts 4 (source) and 5 (sink) land on former header pads.
fn midi(deck: &Graph, j: u8, source: u8, sink: u8) -> Result<()> {
    let (supply, ret) = match j {
        4 => ("R4.1", "U2.3"),
        5 => ("R7.2", "R8.2"),
        _ => unreachable!(),
    };
    deck.connected(&format!("J{j}.{source}"), supply)?;
    deck.connected(&format!("J{j}.{sink}"), ret)?;
    Ok(())
}

fn audit(rear: &Graph, table: &str) -> Result<usize> {
    let mut checked = 0;
    for row in table.lines().skip(1) {
        let cols: Vec<_> = row.split('\t').collect();
        let id = cols[0];
        if id.starts_with('H') {
            continue;
        }
        assert_eq!(rear.components[id], cols[1], "{id}");
        for (index, entry) in cols[6].split_whitespace().enumerate() {
            let ordinal = (index + 1).to_string();
            let (pad, signal) = entry.split_once('=').unwrap_or((&ordinal, entry));
            let pad = format!("{id}.{pad}");
            if signal == "-" {
                assert!(rear.net(&pad)?.starts_with("unconnected-"));
            } else {
                pin(rear, pad, signal)?;
            }
            checked += 1;
        }
    }
    Ok(checked)
}

pub fn verify(deck: &Graph, carrier: &Graph) -> Result<String> {
    // These lands are DNP in the speaker assembly. Audit the alternate fit
    // from the same KiCad export before replaying either population.
    for (part, value, pins) in [
        ("U90", "MAX6502UKP045+T", "GND GND VIN VIN FAN_HOT"),
        ("R490", "10k_1%", "FAN_EN FAN_HOT"),
        ("R491", "100k_1%", "GND FAN_EN"),
        ("U92", "TLV803EA43DBZR", "GND FAN_EN VIN"),
        ("U91", "MAX4785EXK+T", "FAN_5V GND NC FAN_EN VIN"),
        ("J90", "FAN_SH_5V", "FAN_5V GND"),
        ("C490", "100n_16V_X7R", "VIN GND"),
        ("C491", "2u2_16V_X7R", "VIN GND"),
        ("C492", "100n_16V_X7R", "FAN_5V GND"),
    ] {
        assert_eq!(deck.components[part], value);
        for (i, name) in pins.split_whitespace().enumerate() {
            let actual = deck.net(&format!("{part}.{}", i + 1))?;
            if name == "NC" {
                assert!(actual.starts_with("unconnected-") && deck.nets[actual].len() == 1);
            } else {
                assert_eq!(name, actual);
            }
        }
    }
    for (net, count) in [("FAN_HOT", 2), ("FAN_EN", 4), ("FAN_5V", 3)] {
        assert_eq!(deck.nets[net].len(), count);
    }
    let rear = carrier;
    let checked = audit(carrier, include_str!("../sidecar/ports.tsv"))?;
    for (g, removed) in [
        (deck, &["J1", "J2"][..]),
        (
            carrier,
            &["J34", "J70", "J82", "J83", "J72", "J73", "J74", "J75"][..],
        ),
        (rear, &["J64", "J65", "J66", "J67"][..]),
    ] {
        for r in removed {
            assert!(!g.components.contains_key(*r), "{r} still present");
        }
    }
    assert!(!carrier.components.contains_key("J61"));
    for (net, points) in [
        ("VBUS", "J60.A4 J60.B4 J60.A9 J60.B9 F60.1"),
        ("BUS", "F60.2 U60.5"),
        ("CC1", "J60.A5 D61.1 R68.1"),
        ("CC2", "J60.B5 D63.1 R69.1"),
        ("USB_DP", "J60.A6 J60.B6 A1.37 D65.2"),
        ("USB_DM", "J60.A7 J60.B7 A1.36 D65.1"),
        ("GND", "J60.S1 D65.3 U60.8"),
    ] {
        for p in points.split_whitespace() {
            pin(carrier, p, net)?;
        }
    }
    assert_eq!(rear.components["R74"], "0R_default");
    for (reference, value) in [
        ("J60", "USB-C_MIDI_5V_1A5_or_3A"),
        ("R60", "2k49_0.1%"),
        ("C61", "15n_50V"),
        ("R70", "86k6_0.1%"),
        ("R71", "100k_0.1%"),
    ] {
        assert_eq!(rear.components[reference], value, "{reference}");
    }
    for (net, points) in [
        ("BUS", "F60.2 U60.5 D60.1 J69.2 R74.2 U61.8"),
        ("CC1", "J60.A5 R68.1 U61.2"),
        ("CC2", "J60.B5 R69.1 U61.6"),
        ("REF", "R67.2 D62.1 R70.1"),
        ("SENSE", "R70.2 R71.1 U61.3 U61.5"),
        ("INHIBIT", "U61.1 U61.7 Q60.1 R65.2 R66.1"),
        ("EN", "Q60.3 R63.2 R64.1 U60.1"),
        ("OV", "R61.2 R62.1 U60.2"),
        ("ILM", "R60.1 U60.9"),
        ("SLEW", "C61.1 U60.7"),
        ("SWITCH", "J69.1 J68.1 R73.1 R74.1"),
        ("WARN", "R73.2 Q61.3 J71.2"),
        ("SAFE", "J68.2 R63.1"),
        ("RUN", "U60.6 J62.1 C62.1 C63.1 Q61.1"),
        (
            "GND",
            "J60.S1 J62.2 U60.8 U61.4 Q60.2 R68.2 R69.2 Q61.2 J71.1 R60.2 C61.2 R71.2 D62.2",
        ),
    ] {
        for p in points.split_whitespace() {
            pin(rear, p, net)?;
        }
    }
    pin(deck, "J40.1", "HAP_5V")?;
    pin(deck, "J40.2", "GND")?;
    for i in 40..50 {
        deck.connected("J40.1", &format!("U{i}.10"))?;
    }
    carrier.connected("J32.1", "J62.1")?;
    assert_eq!(carrier.nets["VIN"].len(), 2);
    carrier.connected("J32.2", "A1.39")?;
    assert!(carrier.connected("J32.1", "J32.2").is_err());
    for p in [
        "U60.5", "F60.2", "J68.1", "U60.1", "J62.2", "J60.A5", "J60.B5",
    ] {
        assert!(rear.connected("J62.1", p).is_err());
    }
    audio(carrier, deck, [16, 17, 18, 19])?;
    for swap in [[17, 16, 18, 19], [16, 17, 19, 18], [18, 19, 16, 17]] {
        assert!(audio(carrier, deck, swap).is_err());
    }
    assert!(carrier.connected("J60.A6", "A1.36").is_err());
    assert!(carrier.connected("J60.A7", "A1.37").is_err());
    for jack in [4, 5] {
        midi(deck, jack, 2, 4)?;
        assert!(midi(deck, jack, 4, 2).is_err());
    }
    pin(deck, "J5.3", "GND")?;
    assert!(deck.net("J4.3")?.starts_with("unconnected-"));
    Ok(format!(
        "7 boards, {checked} power and port pins checked. Direct stereo and USB verified. Power and CC pins verified on carrier. Crossed USB, audio and reversed DIN rejected.\n"
    ))
}
