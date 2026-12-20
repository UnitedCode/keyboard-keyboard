//! Compare exported KiCad pins with the assembly schedule before starting the instrument.
use super::{pin, Graph, Result};

fn audio(rear: &Graph, deck: &Graph, conductors: [&str; 3]) -> Result<()> {
    let combined = rear.components.contains_key("J80");
    let sockets = if combined {
        [
            (80, 82, 1, ["LIN", "RIN", "IN_RET"]),
            (81, 83, 2, ["LOUT", "ROUT", "OUT_RET"]),
        ]
    } else {
        [
            (64, 66, 1, ["LIN", "RIN", "GND"]),
            (65, 67, 2, ["LOUT", "ROUT", "GND"]),
        ]
    };
    for (socket, tail, header, signals) in sockets {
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
        pin(rear, format!("J{socket}.R2"), signals[2])?;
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

fn usb(rear: &Graph, carrier: &Graph, tail: [usize; 3]) -> Result<()> {
    for (i, (net, seed)) in [("USB_DP", 37), ("USB_DM", 36), ("GND", 40)]
        .iter()
        .enumerate()
    {
        pin(rear, format!("J70.{}", i + 1), net)?;
        let landing = format!("J34.{}", tail[i]);
        pin(carrier, &landing, net)?;
        carrier.connected(&landing, &format!("A1.{seed}"))?;
    }
    Ok(())
}

fn feed(inlet: &Graph, rear: &Graph, order: [&str; 4]) -> Result<()> {
    for ((start, net), end) in [
        ("J72.1", "BUS"),
        ("J72.2", "GND"),
        ("J74.1", "CC1"),
        ("J74.2", "CC2"),
    ]
    .into_iter()
    .zip(order)
    {
        pin(inlet, start, net)?;
        pin(rear, end, net)?;
    }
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

pub fn verify(inlet: &Graph, rear: &Graph, deck: &Graph, carrier: &Graph) -> Result<String> {
    let combined = inlet.components.contains_key("J80");
    let jacks = if combined { inlet } else { rear };
    let inlet_parts = if combined {
        include_str!("../ports/parts.tsv")
    } else {
        include_str!("../inlet/parts.tsv")
    };
    let checked = audit(rear, include_str!("parts.tsv"))? + audit(inlet, inlet_parts)?;
    assert!(!rear.components.contains_key("J61") && !rear.components.contains_key("J60"));
    let leads = ["J73.1", "J73.2", "J75.1", "J75.2"];
    feed(inlet, rear, leads)?;
    for a in 0..4 {
        for b in 0..a {
            let mut bad = leads;
            bad.swap(a, b);
            assert!(feed(inlet, rear, bad).is_err());
        }
    }
    for (net, points) in [
        ("VBUS", "J60.A4 J60.B4 J60.A9 J60.B9 F60.1"),
        ("BUS", "F60.2 J72.1"),
        ("CC1", "J60.A5 D61.1 J74.1"),
        ("CC2", "J60.B5 D63.1 J74.2"),
        ("USB_DP", "J60.A6 J60.B6 J70.1 D65.2"),
        ("USB_DM", "J60.A7 J60.B7 J70.2 D65.1"),
        ("GND", "J60.S1 D65.3 J70.3 J72.2"),
    ] {
        for p in points.split_whitespace() {
            pin(inlet, p, net)?;
        }
    }
    assert_eq!(rear.components["R74"], "0R_default");
    for (net, points) in [
        ("BUS", "J73.1 U60.5 D60.1 J69.2 R74.2 U61.8"),
        ("CC1", "J75.1 R68.1 U61.2"),
        ("CC2", "J75.2 R69.1 U61.6"),
        ("INHIBIT", "U61.1 U61.7 Q60.1"),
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
            "J73.2 J62.2 U60.8 U61.4 Q60.2 R68.2 R69.2 Q61.2 J71.1",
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
    pin(carrier, "J32.1", "PACK_5V")?;
    pin(carrier, "J32.2", "GND")?;
    for p in [
        "U60.5", "J73.1", "J68.1", "U60.1", "J62.2", "J75.1", "J75.2",
    ] {
        assert!(rear.connected("J62.1", p).is_err());
    }
    usb(inlet, carrier, [1, 2, 3])?;
    for crossed in [[2, 1, 3], [3, 2, 1], [1, 3, 2]] {
        assert!(usb(inlet, carrier, crossed).is_err());
    }
    audio(jacks, deck, ["T", "R1", "S"])?;
    assert!(audio(jacks, deck, ["R1", "T", "S"]).is_err());
    assert!(audio(jacks, deck, ["S", "R1", "T"]).is_err());
    for jack in [4, 5] {
        midi(deck, jack, 2, 4)?;
        assert!(midi(deck, jack, 4, 2).is_err());
    }
    pin(deck, "J5.3", "GND")?;
    assert!(deck.net("J4.3")?.starts_with("unconnected-"));
    Ok(format!(
        "9-board assembly, {checked} rear and inlet pins checked. Crossed power, CC, USB, line tails and reversed DIN pairs rejected.\n"
    ))
}
