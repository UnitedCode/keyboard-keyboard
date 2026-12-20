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
    for (net, points) in [
        ("VBUS", "J60.A4 J60.B9 U64.3 U64.5 U60.13"),
        ("BAT", "F60.2 U60.2 U60.3 U64.6"),
        ("SYS", "U64.2 U64.7 U63.3 U63.4 SW60.3"),
        ("CHGOUT", "U60.10 U60.11 C62.1"),
        ("RUN", "U63.5 J62.1 J63.1"),
        ("NTC", "J61.2 U62.3 U62.6 U62.10 U62.13"),
        ("CHARGE_OK", "U64.8 U62.1 U62.7 Q60.1"),
        ("EN", "U62.8 U62.14 U63.2 R82.2 R83.1"),
        ("GND", "J61.3 J62.2 J63.2 U63.9 U60.17 U64.1"),
    ] {
        for p in points.split_whitespace() {
            pin(rear, p, net)?;
        }
    }
    pin(deck, "J40.1", "HAP_BAT")?;
    pin(deck, "J40.2", "GND")?;
    for i in 40..50 {
        deck.connected("J40.1", &format!("U{i}.10"))?;
    }
    pin(carrier, "J32.1", "PACK_5V")?;
    pin(carrier, "J32.2", "GND")?;
    for p in [
        "U60.10", "J60.A4", "J61.1", "J61.2", "J62.2", "U64.6", "U64.7",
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
