//! What is wrong with a design by itself, and the way from a design to geometry.
use gruenspan::design::{Area, Component, Design, Fill, Kind, Net, Pair, Requirement, Side, Spot, Text, rectangle};
use gruenspan_board::board::{Footprints, Routed, draw, problems};
use gruenspan_board::footprint::{Footprint, Pad};
use std::collections::BTreeMap;

fn names(all: &[&str]) -> Vec<String> {
    all.iter().map(|s| s.to_string()).collect()
}

fn prints() -> Footprints {
    let with = |n: usize| {
        let pads = (1..=n).map(|i| Pad::new(&i.to_string(), [i as f64 * 1.5, 0.0], [1.0, 1.0])).collect();
        Footprint { pads, ..Footprint::default() }
    };
    BTreeMap::from([("Lib:Two".into(), with(2)), ("Lib:Four".into(), with(4))])
}

/// A chip with a capacitor. Nothing is wrong with it.
fn small() -> Design {
    let mut d = Design::new("small");
    (d.edge.size, d.usual.clearance) = (Some([20.0, 10.0]), 0.15);
    let l = &mut d.limits;
    (l.clearance, l.track, l.via, l.ring, l.drill, l.edge, l.hole, l.hole_to_hole) =
        (0.1, 0.1, 0.5, 0.1, 0.2, 0.3, 0.2, 0.2);
    let pins = |all: &[(&str, &str, &str)]| all.iter().map(|p| (p.0.into(), (p.1.into(), p.2.into()))).collect();
    let chip = pins(&[
        ("1", "VDD", "power_in"),
        ("2", "~{RST}", "input"),
        ("3", "NC", "no_connect"),
        ("4", "GND", "power_in"),
    ]);
    d.kinds.insert("Chip".into(), Kind { pins: chip, ..Kind::default() });
    d.kinds.insert("C".into(), Kind { pins: pins(&[("1", "A", "passive"), ("2", "B", "passive")]), ..Kind::default() });
    let part =
        |print: &str, kind: &str| Component { footprint: print.into(), kind: kind.into(), ..Component::default() };
    d.parts.insert("U1".into(), part("Lib:Four", "Chip"));
    d.parts.insert("C1".into(), part("Lib:Two", "C"));
    d.nets.insert("3V3".into(), Net { pads: names(&["U1.1", "C1.1"]), ..Net::default() });
    d.nets.insert("GND".into(), Net { pads: names(&["U1.4", "C1.2"]), ..Net::default() });
    d.open = names(&["U1.2"]);
    d.fills.push(Fill { net: "GND".into(), ..Fill::default() });
    d.requirements.push(asks("near", &["C1.1"], &["U1.1"], Some(3.0)));
    d
}

fn asks(kind: &str, of: &[&str], to: &[&str], limit: Option<f64>) -> Requirement {
    Requirement {
        kind: kind.into(),
        why: "a test".into(),
        of: names(of),
        to: names(to),
        limit,
        ..Requirement::default()
    }
}

#[test]
fn nothing_is_wrong_with_a_right_design() {
    assert_eq!(problems(&small(), &prints()), [""; 0]);
}

/// One mistake at a time, and what is said of it. Nothing else may be said.
#[test]
fn each_mistake_is_found_and_named() {
    type Change = fn(&mut Design);
    let cases: &[(Change, &str)] = &[
        (|d| d.parts.get_mut("C1").unwrap().kind = "Chop".into(), "there is no kind Chop, did you mean Chip"),
        (|d| d.nets.get_mut("GND").unwrap().pads.push("C1.1".into()), "nets.GND: C1.1 is on 3V3 too"),
        (|d| d.nets.get_mut("GND").unwrap().pads.push("X1.1".into()), "there is no part X1"),
        (|d| d.nets.get_mut("GND").unwrap().pads.push("U1.GND".into()), "GND is the name of U1.4"),
        (|d| d.nets.get_mut("GND").unwrap().pads.push("C1.7".into()), "C1 has no pad 7; it has 1, 2"),
        (|d| d.open.clear(), "U1.2 (RST) is in no net"),
        (|d| d.open.push("C1.1".into()), "open: C1.1 is on 3V3"),
        (|d| d.nets.get_mut("GND").unwrap().track = Some(0.05), "its track of 0.05 is below the limit of 0.1"),
        (|d| d.limits.hole = 0.0, "limits.hole is 0: nothing would be checked"),
        (|d| d.usual.via = [0.5, 0.35], "via's ring of 0.075"),
        (|d| d.pairs.push(Pair { nets: ("GDN".into(), "3V3".into()), gap: 0.1 }), "no net GDN, did you mean GND"),
        (|d| d.fills[0].layers = names(&["top"]), "there is no layer top"),
        (|d| d.fills[0].net = "3V4".into(), "no net 3V4, did you mean 3V3"),
        (|d| d.fills[0].join = "spoks".into(), "spoks is not one of spokes"),
        (|d| d.areas.push(Area { area: vec![[0.0, 0.0], [1.0, 1.0]], ..Area::default() }), "do not make an area"),
        (|d| d.edge.size = None, "edge: a size, or lines that close"),
        (|d| d.texts.push(Text { text: "OUT".into(), ..Text::default() }), "needs either a place or a part"),
        (|d| d.assembly.turns.extend([("Lib:None".into(), 90.0)]), "no part has the footprint Lib:None"),
        (|d| d.requirements[0].why.clear(), "says no why"),
        (|d| d.requirements[0].limit = None, "needs a limit above 0"),
        (|d| d.requirements[0].to = names(&["U1.1", "U1.4"]), "between one pad and one other"),
        (|d| d.requirements[0].kind = "neer".into(), "nobody knows how to check neer"),
        (|d| d.requirements.push(asks("path", &["C1.1"], &["U1.4"], Some(3.0))), "C1.1 is on 3V3 and U1.4 on GND"),
        (|d| d.requirements.push(asks("width", &["NRST"], &[], Some(3.0))), "there is no net NRST"),
        (|d| d.requirements.push(asks("gap", &["GND"], &["GND"], Some(3.0))), "has GND on both sides"),
        (|d| d.requirements.push(asks("side", &["U1"], &["top"], None)), "needs front or back"),
        (|d| d.requirements.push(asks("edge", &["U2"], &[], Some(1.0))), "there is no part U2"),
    ];
    for (change, text) in cases {
        let mut d = small();
        change(&mut d);
        let found = problems(&d, &prints());
        assert!(found.len() == 1 && found[0].contains(text), "{text}: {found:#?}");
    }
    let mut d = small();
    d.parts.get_mut("U1").unwrap().footprint = "Lib:Two".into();
    let found = problems(&d, &prints()).join("\n");
    assert!(found.contains("its pin 4 (GND) has no pad in Lib:Two, which has 1, 2"), "{found}");
    assert!(!found.contains("pin 3"), "one that is not connected needs no pad: {found}");
}

#[test]
fn the_parts_come_together_on_their_nets() {
    let mut d = small();
    d.areas.push(Area { area: rectangle(0.0, 0.0, 2.0, 2.0), layers: names(&["front"]), ..Area::default() });
    let mut routed = Routed::new("small");
    routed.spots.insert("U1".into(), Spot { at: [5.0, 5.0], ..Spot::default() });
    let wrong = draw(&d, &prints(), &routed).unwrap_err();
    assert_eq!(wrong, ["C1 has no place"]);
    routed.spots.insert("C1".into(), Spot { at: [5.0, 2.0], side: Side::Back, ..Spot::default() });
    let l = draw(&d, &prints(), &routed).unwrap();
    let nets: BTreeMap<&str, &str> = l.copper.iter().map(|c| (c.name.as_str(), c.net.as_str())).collect();
    let want = [("U1.1", "3V3"), ("U1.2", ""), ("U1.3", ""), ("U1.4", "GND"), ("C1.1", "3V3"), ("C1.2", "GND")];
    assert_eq!(nets, BTreeMap::from(want));
    assert_eq!(l.outline.as_ref().unwrap().bounds(), [0.0, 0.0, 20.0, 10.0]);
    assert_eq!((l.rules.of("GND"), l.rules.edge, &l.keepouts[0].layers[..]), (0.15, 0.3, &[0][..]));
    let (fill, all) = (&l.pours[0], l.outline.as_ref().unwrap());
    assert_eq!((fill.net.as_str(), &fill.shape, &fill.layers[..], fill.least), ("GND", all, &[0, 1][..], 0.2));
    d.parts.get_mut("U1").unwrap().fixed = Some(Spot { at: [6.0, 5.0], ..Spot::default() });
    d.parts.get_mut("C1").unwrap().side = Some(Side::Front);
    let wrong = draw(&d, &prints(), &routed).unwrap_err();
    assert_eq!(wrong, ["C1 may only be on the front", "U1 is fixed and cannot be elsewhere"]);
}

#[test]
fn a_loose_line_of_the_edge_is_told() {
    let (mut d, mut routed) = (small(), Routed::new("small"));
    for (name, x) in [("U1", 5.0), ("C1", 13.0)] {
        routed.spots.insert(name.into(), Spot { at: [x, 5.0], ..Spot::default() });
    }
    d.fills.clear();
    assert!(draw(&d, &prints(), &routed).unwrap().unread.is_empty());
    d.edge.lines.push(vec![[2.0, 2.0], [3.0, 2.0]]);
    let l = draw(&d, &prints(), &routed).unwrap();
    assert!(l.outline.is_some() && l.unread.len() == 1 && l.unread[0].0.contains("closes nothing"));
}
