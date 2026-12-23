//! The print: letters, what is cut, where texts go and which are missed.
use gruenspan::design::{Component, Design, Kind, Side, Spot, Text};
use gruenspan_board::board::{Footprints, Routed, finished, problems};
use gruenspan_board::check::check;
use gruenspan_board::footprint::{Drawing, Footprint, Pad};
use gruenspan_board::layout::Layout;
use gruenspan_board::shape::Shape;
use gruenspan_board::silk::{ink, lines, unknown};
use std::collections::BTreeMap;

/// Two pads, a line right across both, and a courtyard.
fn prints() -> Footprints {
    let pads = vec![Pad::new("1", [-1.0, 0.0], [1.0, 1.0]), Pad::new("2", [1.0, 0.0], [1.0, 1.0])];
    let line = Drawing {
        on: "silk front".into(),
        path: vec![[-2.0, 0.0], [2.0, 0.0]],
        width: 0.12,
        fill: false,
        margin: 0.0,
        id: String::new(),
    };
    let yard = vec![[-1.8, -0.8], [1.8, -0.8], [1.8, 0.8], [-1.8, 0.8], [-1.8, -0.8]];
    let two = Footprint {
        name: "Lib:Two".into(),
        pads,
        drawings: vec![line],
        courtyard: BTreeMap::from([("front".into(), vec![yard])]),
        ..Footprint::default()
    };
    let bare = Footprint { name: "Lib:Bare".into(), courtyard: BTreeMap::new(), drawings: vec![], ..two.clone() };
    BTreeMap::from([("Lib:Two".into(), two), ("Lib:Bare".into(), bare)])
}

fn start(parts: &[(&str, [f64; 2])]) -> Design {
    let mut d = Design::new("t");
    d.edge.size = Some([20.0, 10.0]);
    d.kinds.insert("Two".into(), Kind::default());
    for (name, at) in parts {
        let fixed = Some(Spot { at: *at, ..Spot::default() });
        let part = Component { footprint: "Lib:Two".into(), kind: "Two".into(), fixed, ..Component::default() };
        d.parts.insert(name.to_string(), part);
    }
    d
}

fn text(text: &str) -> Text {
    Text { text: text.into(), ..Text::default() }
}

fn printed(d: &Design) -> (Layout, Vec<String>) {
    finished(d, &prints(), &Routed::new("t")).unwrap()
}

fn found(layout: &Layout) -> Vec<String> {
    let mut all: Vec<String> =
        check(layout).findings.into_iter().filter(|f| f.kind == "silkscreen").map(|f| f.text).collect();
    all.sort();
    all
}

#[test]
fn letters_are_as_high_as_said_and_the_back_is_mirrored() {
    for c in ('!'..='~').chain("°µΩ±Ø".chars()).filter(|c| *c != '`') {
        assert!(unknown(&c.to_string()).is_empty(), "{c}");
        let [x0, y0, x1, y1] = ink(&lines(&c.to_string(), 1.2, 0.0, "center", false), 0.15).bounds();
        assert!(x1 - x0 <= 0.951 && y1 - y0 <= 1.2 * 8.0 / 6.0 + 0.16, "{c}");
        assert!(!"ABCXYZ0189".contains(c) || (y1 - y0 - 1.35).abs() < 0.01, "{c}");
    }
    assert_eq!(unknown("Größe 漢").into_iter().collect::<String>(), "ßö漢");
    let [front, back] = [false, true].map(|m| lines("Lp", 1.0, 0.0, "center", m));
    let seen: Vec<Vec<_>> = back.iter().map(|l| l.iter().map(|p| [-p[0], p[1]]).collect()).collect();
    assert_eq!(seen, front);
    let ends = ["left", "center", "right"].map(|a| ink(&lines("HH", 1.0, 0.0, a, false), 0.1).bounds());
    assert!(ends[0][0].abs() < 0.051 && (ends[1][0] + ends[1][2]).abs() < 1e-6 && ends[2][2].abs() < 0.051);
}

#[test]
fn what_a_footprint_prints_is_cut_at_the_openings() {
    let d = start(&[("A", [10.0, 5.0])]);
    let (layout, unnamed) = printed(&d);
    assert!(unnamed.is_empty() && found(&layout).is_empty());
    assert!(!check(&layout).unchecked.iter().any(|u| u == "silkscreen"));
    let silk = layout.silk.as_ref().unwrap();
    let between: Vec<_> = silk[0].iter().filter(|s| s.contains([10.0, 5.0])).collect();
    assert_eq!(between.len(), 1);
    for s in &silk[0] {
        assert!(layout.mask[0].iter().all(|m| s.distance(m) >= d.silk.gap - 0.001));
    }
    // of the ends beyond the pads 0.29 mm are left, which is not worth a line
    assert!(!silk[0].iter().any(|s| s.contains([8.1, 5.0]) || s.contains([11.9, 5.0])));
    // and at the board's edge
    let (layout, _) = printed(&start(&[("A", [0.1, 5.0])]));
    assert!(found(&layout).is_empty());
}

#[test]
fn texts_stand_where_asked_or_beside_what_is_named_or_are_missed_aloud() {
    let mut d = start(&[("A", [10.0, 5.0])]);
    d.texts =
        vec![Text { by: "A.1".into(), ..text("IN") }, Text { at: Some([10.0, 5.0]), side: Side::Back, ..text("BACK") }];
    let (layout, _) = printed(&d);
    assert!(layout.unprinted.is_empty() && found(&layout).is_empty());
    let silk = layout.silk.as_ref().unwrap();
    let pad = Shape::rect(8.5, 4.5, 9.5, 5.5);
    assert!(silk[0].iter().any(|s| s.area() > 0.3 && s.distance(&pad) < 0.5));
    let [x0, y0, x1, y1] = silk[1][0].bounds();
    assert!((x0 + x1 - 20.0).abs() < 0.3 && (y0 + y1 - 10.0).abs() < 0.3);

    // a tall text by the second pad would be nearest between the two, but too near to the first
    d.texts = vec![Text { by: "A.2".into(), size: Some(2.0), ..text("I") }];
    let layout = printed(&d).0;
    let tall = layout.silk.as_ref().unwrap()[0].iter().find(|s| s.bounds()[3] - s.bounds()[1] > 2.0).unwrap();
    let [x0, y0, x1, y1] = tall.bounds();
    let tall = Shape::rect(x0, y0, x1, y1);
    assert!(layout.mask[0].iter().all(|m| tall.distance(m) >= d.silk.gap - 0.001), "{tall:?}");

    // no room on the board, on a part, on another text
    d.texts = vec![Text { at: Some([10.0, 5.0]), side: Side::Back, ..text("BACK") }];
    d.texts.push(Text { at: Some([10.0, 8.0]), ..text("much too long for a board of 20 mm") });
    d.texts.push(Text { at: Some([10.0, 5.0]), ..text("I") });
    d.texts.push(Text { at: Some([10.2, 5.2]), side: Side::Back, ..text("I") });
    let (layout, _) = printed(&d);
    let missed = found(&layout);
    assert!(missed.len() == 3 && missed.iter().any(|t| t.contains("much too long")), "{missed:?}");
}

/// A part without a courtyard is where all its pads are, not only its first.
#[test]
fn no_text_lies_on_a_part_without_a_courtyard() {
    let mut d = start(&[("A", [10.0, 5.0])]);
    d.parts.get_mut("A").unwrap().footprint = "Lib:Bare".into();
    for by in ["A", "A.2"] {
        d.texts = vec![Text { by: by.into(), ..text("IN") }];
        let (layout, _) = printed(&d);
        assert!(found(&layout).is_empty() && layout.unprinted.is_empty());
    }
    let silk = printed(&d).0.silk.unwrap();
    assert!(silk[0][0].distance(&Shape::rect(10.5, 4.5, 11.5, 5.5)) < 0.5);
    // its name stands over all of it
    d.texts.clear();
    let [x0, _, x1, _] = printed(&d).0.silk.unwrap()[0][0].bounds();
    assert!((x0 + x1 - 20.0).abs() < 0.01);
}

#[test]
fn a_name_that_could_be_that_of_another_part_is_not_printed() {
    let (layout, unnamed) = printed(&start(&[("A1", [4.0, 5.0]), ("B1", [14.0, 5.0])]));
    assert!(unnamed.is_empty());
    assert_eq!(layout.silk.unwrap()[0].len(), 2 + 2); // a line and a name each
    let names: Vec<String> = (0..25).map(|i| format!("P{}{}", i / 5, i % 5)).collect();
    let at = |i: usize| [2.1 + 3.7 * (i / 5) as f64, 1.7 + 1.7 * (i % 5) as f64];
    let tight: Vec<(&str, [f64; 2])> = names.iter().enumerate().map(|(i, n)| (n.as_str(), at(i))).collect();
    let mut d = start(&tight);
    assert!(printed(&d).1.contains(&"P22".to_string()));
    // the only room for A1 is between the two, nearer to B1
    let mut two = start(&[("A1", [2.2, 1.2]), ("B1", [7.2, 1.2])]);
    two.edge.size = Some([20.0, 2.4]);
    assert_eq!(printed(&two).1, ["A1"]);
    two.parts.get_mut("B1").unwrap().fixed.as_mut().unwrap().at[0] = 7.4;
    assert_eq!(printed(&two).1, [""; 0]);
    d.silk.references = false;
    assert!(printed(&d).1.is_empty());
}

#[test]
fn print_on_the_back_goes_with_its_part() {
    let mut d = start(&[("A", [10.0, 5.0])]);
    d.parts.get_mut("A").unwrap().fixed.as_mut().unwrap().side = Side::Back;
    let silk = printed(&d).0.silk.unwrap();
    assert!(silk[0].is_empty() && silk[1].len() == 2);
}

#[test]
fn the_checker_finds_print_on_a_pad_and_beyond_the_edge() {
    let (mut layout, _) = printed(&start(&[("A", [10.0, 5.0])]));
    let wrong = [Shape::rect(8.8, 4.8, 9.2, 5.2), Shape::rect(19.5, 1.0, 20.5, 2.0)];
    layout.silk.as_mut().unwrap()[0].extend(wrong);
    assert_eq!(found(&layout), ["print beyond the board's edge", "print on an opening of the solder mask"]);
    layout.silk = None;
    assert!(check(&layout).unchecked.iter().any(|u| u == "silkscreen"));
}

#[test]
fn letters_there_are_not_are_told_before_anything_is_built() {
    let mut d = start(&[("A", [10.0, 5.0])]);
    let said = |d: &Design| problems(d, &prints()).into_iter().filter(|p| p.contains("no letters")).collect::<Vec<_>>();
    d.texts = vec![Text { by: "A".into(), ..text("OK") }];
    assert_eq!(said(&d), [""; 0]);
    d.texts[0].text = "A漢".into();
    assert!(said(&d).len() == 1 && said(&d)[0].contains('漢'));
    // and if nobody asked: not half a text
    assert_eq!(printed(&d).0.unprinted, ["A漢, front, by A"]);
    d.texts.clear();
    d.parts = d.parts.into_values().map(|p| ("Ä1".to_string(), p)).collect();
    assert!(said(&d).len() == 1 && printed(&d).1 == ["Ä1"]);
}
