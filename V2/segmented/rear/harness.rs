//! Compare exported KiCad pins with the assembly schedule before starting the instrument.
use super::{pin, Graph, Result};

fn audio(rear: &Graph, deck: &Graph, conductors: [&str; 3]) -> Result<()> {
    for (socket, tail, header, signals) in [
        (64, 66, 1, ["LIN", "RIN", "GND"]),
        (65, 67, 2, ["LOUT", "ROUT", "GND"]),
    ] {
        for (i, contact) in ["T", "R1", "S"].iter().enumerate() {
            let end = format!("J{tail}.{}", i + 1);
            pin(rear, &end, signals[i])?;
            rear.connected(&end, &format!("J{socket}.{contact}"))?;
            let target = format!("J{header}.{}", conductors[i]);
            let deck_signal = if i == 2 {
                "A1.40".into()
            } else {
                format!("A1.{}", 14 + header * 2 + i)
            };
            deck.connected(&target, &deck_signal)?;
        }
        pin(rear, format!("J{socket}.R2"), "GND")?;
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

pub fn verify(rear: &Graph, deck: &Graph, carrier: &Graph) -> Result<String> {
    let mut checked = 0;
    for row in include_str!("parts.tsv").lines().skip(1) {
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
    assert!(!rear.components.contains_key("J61"));
    for (net, points) in [
        ("VBUS", "J60.A4 J60.B4 J60.A9 J60.B9 F60.1"),
        ("BUS", "F60.2 U60.5 D60.1 J69.2 U61.8"),
        ("CC1", "J60.A5 R68.1 U61.2"),
        ("CC2", "J60.B5 R69.1 U61.6"),
        ("INHIBIT", "U61.1 U61.7 Q60.1"),
        ("EN", "Q60.3 R63.2 R64.1 U60.1"),
        ("OV", "R61.2 R62.1 U60.2"),
        ("ILM", "R60.1 U60.9"),
        ("SLEW", "C61.1 U60.7"),
        ("SWITCH", "J69.1 J68.1"),
        ("SAFE", "J68.2 R63.1"),
        ("RUN", "U60.6 J62.1 C62.1 C63.1"),
        ("GND", "J60.S1 J62.2 U60.8 U61.4 Q60.2 R68.2 R69.2"),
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
    pin(carrier, "J32.1", "PACK_5V")?;
    pin(carrier, "J32.2", "GND")?;
    for p in [
        "U60.5", "J60.A4", "J68.1", "U60.1", "J62.2", "J60.A5", "J60.B5",
    ] {
        assert!(rear.connected("J62.1", p).is_err());
    }
    audio(rear, deck, ["T", "R1", "S"])?;
    assert!(audio(rear, deck, ["R1", "T", "S"]).is_err());
    assert!(audio(rear, deck, ["S", "R1", "T"]).is_err());
    for jack in [4, 5] {
        midi(deck, jack, 2, 4)?;
        assert!(midi(deck, jack, 4, 2).is_err());
    }
    pin(deck, "J5.3", "GND")?;
    assert!(deck.net("J4.3")?.starts_with("unconnected-"));
    Ok(format!(
        "8-board assembly, {checked} rear pins checked. Crossed line tails and reversed DIN pairs rejected.\n"
    ))
}
