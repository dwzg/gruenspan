//! Requirements against geometry: each kind met, failed and not checked.
use gruenspan::design::{Design, Net, Requirement};
use gruenspan_board::layout::{Copper, CopperKind, Hole, Layout, PartArea, Unread};
use gruenspan_board::shape::{Point, Shape};
use gruenspan_board::verdict::{Answer, Outcome, State, answers, judge};

fn pad(name: &str, [x, y]: Point, net: &str, layer: usize) -> Copper {
    let shape = Shape::rect(x - 0.3, y - 0.3, x + 0.3, y + 0.3);
    let part = name.split('.').next().unwrap().to_string();
    Copper { part, ..Copper::new(CopperKind::Pad, net, layer, shape, name, name) }
}

fn yard(name: &str, front: Option<Shape>, back: Option<Shape>) -> PartArea {
    PartArea { name: name.into(), front, back }
}

/// U1 and C1 on the front, J1 on the back near the right edge; a net A of two tracks, a net B without any.
fn board() -> Layout {
    let mut l = Layout::new("b", &["F.Cu", "B.Cu"], Some(Shape::rect(0.0, 0.0, 20.0, 10.0)));
    l.copper = vec![
        pad("U1.1", [2.0, 2.0], "A", 0),
        pad("U1.2", [4.0, 2.0], "B", 0),
        pad("C1.1", [2.0, 5.0], "A", 0),
        pad("J1.1", [18.0, 8.0], "B", 1),
    ];
    l.track("A", 0, &[[2.0, 2.0], [2.0, 4.0]], 0.2, "t1");
    l.track("A", 0, &[[2.0, 4.0], [2.0, 5.0]], 0.15, "t2");
    l.parts = vec![
        yard("U1", Some(Shape::rect(1.0, 1.0, 5.0, 3.0)), None),
        yard("C1", Some(Shape::rect(1.0, 4.0, 3.0, 6.0)), None),
        yard("J1", None, Some(Shape::rect(17.0, 7.0, 19.5, 9.0))),
    ];
    l
}

fn asks(kind: &str, of: &[&str], to: &[&str], limit: Option<f64>) -> Requirement {
    let names = |all: &[&str]| all.iter().map(|n| n.to_string()).collect();
    Requirement {
        kind: kind.into(),
        why: "a test".into(),
        of: names(of),
        to: names(to),
        limit,
        ..Requirement::default()
    }
}

fn one(l: &Layout, r: Requirement) -> Answer {
    answers(l, &[r]).remove(0)
}

#[test]
fn each_kind_met_failed_and_not_checked() {
    use State::*;
    let b = board();
    let cases = [
        ("near", &["U1.1"][..], &["C1.1"][..], Some(3.0), Met, Some(3.0)),
        ("near", &["U1.1"], &["C1.1"], Some(2.9), Failed, Some(3.0)),
        ("near", &["U1.1"], &["C9.1"], Some(3.0), NotChecked, None),
        ("length", &["A"], &[], Some(3.0), Met, Some(3.0)),
        ("length", &["A"], &[], Some(2.9), Failed, Some(3.0)),
        ("length", &["B"], &[], Some(9.0), NotChecked, None),
        ("width", &["A"], &[], Some(0.15), Met, Some(0.15)),
        ("width", &["A"], &[], Some(0.2), Failed, Some(0.15)),
        ("width", &["B"], &[], Some(0.2), NotChecked, None),
        ("gap", &["A"], &["B"], Some(1.4), Met, Some(1.4)),
        ("gap", &["A"], &["B"], Some(1.5), Failed, Some(1.4)),
        ("gap", &["A"], &["X"], Some(1.0), NotChecked, None),
        ("side", &["J1"], &["back"], None, Met, None),
        ("side", &["J1", "U1"], &["back"], None, Failed, None),
        ("side", &["X1"], &["back"], None, NotChecked, None),
        ("edge", &["J1"], &[], Some(0.5), Met, Some(0.5)),
        ("edge", &["J1", "U1"], &[], Some(0.9), Failed, Some(1.0)),
        ("edge", &["X1"], &[], Some(1.0), NotChecked, None),
        ("path", &["U1.1"], &["C1.1"], Some(3.0), Met, Some(3.0)),
        ("path", &["U1.1"], &["C1.1"], Some(2.9), Failed, Some(3.0)),
        ("path", &["U1.2"], &["J1.1"], Some(99.0), Failed, None),
        ("path", &["U1.1"], &["C9.1"], Some(3.0), NotChecked, None),
        ("clear", &["U1.1", "C1.1"], &["A"], None, Met, None),
        ("clear", &["U1.1", "U1.2"], &["A"], None, Met, None),
        ("clear", &["U1.1"], &["B"], None, Failed, None),
        ("clear", &["X1.1"], &["A"], None, NotChecked, None),
        ("other", &[], &[], None, NotChecked, None),
        // what makes no sense is not checked either
        ("near", &["U1.1"], &["C1.1"], None, NotChecked, None),
        ("path", &["U1.1"], &[], Some(3.0), NotChecked, None),
        ("neer", &["U1.1"], &["C1.1"], Some(3.0), NotChecked, None),
    ];
    for (kind, of, to, limit, state, value) in cases {
        let a = one(&b, asks(kind, of, to, limit));
        assert_eq!(a.state, state, "{a}");
        assert_eq!(a.value.is_some(), value.is_some(), "{a}");
        assert!(a.value.is_none_or(|v| (v - value.unwrap()).abs() < 0.001), "{a}");
        assert!(state == Met || !a.text.is_empty(), "{a}: says nothing");
    }
}

#[test]
fn a_net_that_a_pour_joins_has_no_length() {
    let mut b = board();
    b.copper.push(Copper::new(CopperKind::Pour, "A", 0, Shape::rect(6.0, 6.0, 8.0, 8.0), "a pour", "p"));
    let a = one(&b, asks("length", &["A"], &[], Some(99.0)));
    assert!(a.state == State::NotChecked && a.text.contains("pour"), "{a}");
}

#[test]
fn a_gap_is_measured_to_the_walls_of_holes_too() {
    // the ring is on the front only, the hole goes through; on the back the other net runs close by
    let mut b = Layout::new("b", &["F.Cu", "B.Cu"], Some(Shape::rect(0.0, 0.0, 10.0, 10.0)));
    b.copper.push(Copper::new(CopperKind::Pad, "HV", 0, Shape::disc([5.0, 5.0], 0.5), "J1.1", "p"));
    b.track("LV", 1, &[[0.0, 6.0], [10.0, 6.0]], 0.2, "t");
    b.holes.push(Hole {
        net: "HV".into(),
        shape: Shape::disc([5.0, 5.0], 0.4),
        size: 0.8,
        plated: true,
        name: "J1.1".into(),
        id: "p".into(),
        layers: vec![0, 1],
        via: false,
        slot: false,
        clearance: None,
    });
    let a = one(&b, asks("gap", &["HV"], &["LV"], Some(1.0)));
    assert!(a.state == State::Failed && (a.value.unwrap() - 0.5).abs() < 0.001, "{a}");
    b.holes.clear();
    let a = one(&b, asks("gap", &["HV"], &["LV"], Some(1.0)));
    assert!(a.state == State::Met && a.value.is_none() && a.text.contains("no layer in common"), "{a}");
}

/// A.1 at (2, 2) and B.1 at (12, 2), joined on the back between two vias.
fn by_the_back() -> Layout {
    let mut l = Layout::new("b", &["F.Cu", "B.Cu"], Some(Shape::rect(0.0, 0.0, 20.0, 10.0)));
    l.copper = vec![pad("A.1", [2.0, 2.0], "N", 0), pad("B.1", [12.0, 2.0], "N", 0)];
    l.track("N", 0, &[[2.0, 2.0], [4.0, 2.0]], 0.2, "a");
    l.track("N", 0, &[[10.0, 2.0], [12.0, 2.0]], 0.2, "b");
    l.track("N", 1, &[[4.0, 2.0], [10.0, 2.0]], 0.2, "c");
    l.via("N", [4.0, 2.0], 0.6, 0.3, "v1");
    l.via("N", [10.0, 2.0], 0.6, 0.3, "v2");
    l
}

#[test]
fn a_way_through_vias_is_one_only_where_they_are_allowed() {
    let path = |limit, vias| Requirement { vias, ..asks("path", &["A.1"], &["B.1"], Some(limit)) };
    let states = |l: &Layout| answers(l, &[path(11.0, 2), path(11.0, 0), path(19.0, 0)]);
    let a = states(&by_the_back());
    assert_eq!([a[0].state, a[1].state, a[2].state], [State::Met, State::Failed, State::Failed]);
    assert!(a[1].text.contains("2 vias"), "{}", a[1]);
    // with a longer way on the front that one counts where vias do not
    let mut l = by_the_back();
    l.track("N", 0, &[[2.0, 2.0], [2.0, 6.0], [12.0, 6.0], [12.0, 2.0]], 0.2, "d");
    let a = states(&l);
    assert_eq!([a[0].state, a[1].state, a[2].state], [State::Met, State::Failed, State::Met]);
    assert!((a[2].value.unwrap() - 17.7).abs() < 0.4, "within the tracks, corners cut: {}", a[2]);
}

/// J.1 on the left, U.1 on the right, G.1 between them and 2 mm below: a surge has to meet G first.
#[test]
fn a_guard_on_a_stub_guards_nothing() {
    let board = |tracks: &[&[[f64; 2]]]| {
        let mut l = Layout::new("b", &["F.Cu", "B.Cu"], Some(Shape::rect(0.0, 0.0, 20.0, 10.0)));
        l.copper =
            [("J.1", [2.0, 2.0]), ("G.1", [6.0, 4.0]), ("U.1", [12.0, 2.0])].map(|(n, p)| pad(n, p, "N", 0)).into();
        tracks.iter().enumerate().for_each(|(i, t)| l.track("N", 0, t, 0.2, &i.to_string()));
        l
    };
    let state = |l: &Layout, stub| one(l, asks("past", &["G.1"], &["J.1", "U.1"], Some(stub)));
    let half = pad("G.1", [6.0, 4.0], "N", 0).shape.bounds()[3] - 4.0;
    let through = board(&[&[[2.0, 2.0], [6.0, 4.0]], &[[6.0, 4.0], [12.0, 2.0]]]);
    assert_eq!(state(&through, 0.1).state, State::Met);
    // the straight way with a stub down to the guard, which is 2 mm less half the pad and half the track long
    let stub = board(&[&[[2.0, 2.0], [12.0, 2.0]], &[[6.0, 2.0], [6.0, 4.0]]]);
    let a = state(&stub, 1.8 - half);
    assert!(a.state == State::Failed && a.text.contains("does not touch G.1"), "{a}");
    assert_eq!(state(&stub, 2.2 - half).state, State::Met);
    // through the guard, but round it as well: on the back, between two vias
    let mut round = through.clone();
    round.track("N", 0, &[[2.0, 2.0], [2.0, 8.0]], 0.2, "a");
    round.track("N", 0, &[[12.0, 2.0], [12.0, 8.0]], 0.2, "b");
    assert_eq!(state(&round, 0.1).state, State::Met, "two dead ends");
    round.track("N", 1, &[[2.0, 8.0], [12.0, 8.0]], 0.2, "c");
    round.via("N", [2.0, 8.0], 0.6, 0.3, "v1");
    assert_eq!(state(&round, 0.1).state, State::Met, "one via is missing");
    round.via("N", [12.0, 8.0], 0.6, 0.3, "v2");
    assert_eq!(state(&round, 0.1).state, State::Failed);
    // several that are to be behind it: each is looked at
    let mut more = through.clone();
    more.copper.push(pad("V.1", [2.0, 6.0], "N", 0));
    more.track("N", 0, &[[2.0, 2.0], [2.0, 6.0]], 0.2, "v");
    let a = one(&more, asks("past", &["G.1"], &["J.1", "U.1", "V.1"], Some(0.1)));
    assert!(a.state == State::Failed && a.text.contains("a way to V.1"), "{a}");
    // on one net, but not joined: that is no way past the guard either
    let a = state(&board(&[&[[2.0, 2.0], [6.0, 4.0]]]), 0.1);
    assert!(a.state == State::Failed && a.text.contains("not joined"), "{a}");
    let a = one(&through, asks("past", &["G.1"], &["J.1"], Some(0.1)));
    assert_eq!(a.state, State::NotChecked, "{a}");
}

#[test]
fn a_way_goes_through_a_pour_and_round_its_gaps() {
    let with = |pour: Shape| {
        let mut l = by_the_back();
        l.copper.truncate(2);
        l.copper.push(Copper::new(CopperKind::Pour, "N", 0, pour, "pour", "p"));
        one(&l, asks("path", &["A.1"], &["B.1"], Some(10.1)))
    };
    let whole = Shape::rect(1.0, 1.0, 13.0, 9.0);
    let a = with(whole.clone());
    assert!(a.state == State::Met && (a.value.unwrap() - 10.0).abs() < 0.05, "{a}");
    // down to the slot's end at (6, 6) and (7, 6), and up again: 5.66 + 1 + 6.40
    let a = with(whole.difference(&Shape::rect(6.0, 0.0, 7.0, 6.0)));
    let true_way = 32f64.sqrt() + 1.0 + 41f64.sqrt();
    assert!(a.state == State::Failed && (true_way - 0.1..true_way + 0.3).contains(&a.value.unwrap()), "{a}");
}

fn design(requirements: Vec<Requirement>) -> Design {
    let mut d = Design { requirements, ..Design::new("b") };
    d.usual.clearance = 0.0;
    for part in ["U1", "C1", "J1"] {
        d.parts.insert(part.into(), Default::default());
    }
    let net = |pads: &[&str]| Net { pads: pads.iter().map(|p| p.to_string()).collect(), ..Net::default() };
    d.nets.insert("A".into(), net(&["U1.1", "C1.1"]));
    d
}

#[test]
fn what_was_not_checked_never_passes() {
    let mut b = board();
    b.copper.retain(|c| c.net == "A");
    let good = || asks("near", &["U1.1"], &["C1.1"], Some(3.0));
    let bad = asks("near", &["U1.1"], &["C1.1"], Some(1.0));
    let look = || Requirement { text: "look at it".into(), ..asks("other", &[], &[], None) };
    let state = |b: &Layout, asked: Vec<Requirement>| judge(b, Some(&design(asked))).state;
    assert_eq!(state(&b, vec![good()]), Outcome::Passed, "{}", judge(&b, Some(&design(vec![good()]))));
    assert_eq!(state(&b, vec![good(), look()]), Outcome::Open);
    assert_eq!(state(&b, vec![bad.clone(), look()]), Outcome::Failed);
    b.unread.push(Unread("text on copper".into(), 1.0, 1.0));
    assert_eq!(state(&b, vec![good()]), Outcome::Open);

    let v = judge(&b, Some(&design(vec![bad])));
    assert!(v.to_string().contains("failed: U1.1 within 1 mm of C1.1: 3.00 mm (a test)"), "{v}");
    let json = serde_json::to_value(&v).unwrap();
    assert_eq!((&json["state"], &json["answers"][0]["value"]), (&"failed".into(), &3.0.into()));
}

#[test]
fn a_board_that_is_not_the_design_is_found() {
    let mut b = board();
    b.copper.retain(|c| c.net == "A");
    let after = |b: &Layout, change: &dyn Fn(&mut Design)| {
        let mut d = design(vec![]);
        change(&mut d);
        judge(b, Some(&d)).differences.into_iter().map(|f| f.text).collect::<Vec<_>>().join(" / ")
    };
    assert_eq!(after(&b, &|_| {}), "");
    type Change<'a> = &'a dyn Fn(&mut Design);
    let cases: [(Change, &str); 6] = [
        (&|d| drop(d.parts.remove("C1")), "C1 is on the board but not in the design"),
        (&|d| drop(d.parts.insert("C2".into(), Default::default())), "the board has no C2"),
        (&|d| drop(d.nets.get_mut("A").unwrap().pads.pop()), "C1.1 is on A, the design has it on no net"),
        (&|d| d.nets.get_mut("A").unwrap().pads.push("U1.7".into()), "U1.7 has no copper on the board"),
        (&|d| d.limits.track = 0.2, "the rule track is 0 on the board, the design asks for 0.2"),
        (&|d| d.requirements.push(asks("gap", &["A"], &["B"], Some(1.0))), "the rule gap between A and B is 0"),
    ];
    for (change, text) in cases {
        let found = after(&b, change);
        assert!(found.contains(text), "{text}: {found}");
    }
    b.parts.push(b.parts[0].clone());
    b.track("Z", 0, &[[9.0, 9.0], [9.5, 9.0]], 0.2, "z");
    let found = after(&b, &|_| {});
    assert!(
        found.contains("U1 is on the board 2 times") && found.contains("track on Z, a net the design does not have")
    );
}
