use gruenspan::prelude::*;
use gruenspan::sim::{Sim, Wave};
use gruenspan::{Names, State};

pins! { pub struct Two { a: Passive "" [1], b: Passive "" [2] } }

/// 1 kohm that stands 10 V.
struct R;
impl Part for R {
    type Pins = Two;
    fn prefix(&self) -> &str {
        "R"
    }
    fn footprint(&self) -> &str {
        "lib:R"
    }
    fn ratings(&self, p: &Two) -> Vec<Rating> {
        vec![Rating { from: p.a, to: p.b, volts: volts(-10.0).to(10.0) }]
    }
    fn spice(&self) -> Option<&dyn Spice<Two>> {
        Some(self)
    }
}
impl Spice<Two> for R {
    fn spice(&self, p: &Two, deck: &mut Deck) {
        deck.resistor(&deck.net(p.a), &deck.net(p.b), ohms(1e3));
    }
}

/// A capacitor of 1 uF of which nobody has said how it behaves.
struct Silent;
impl Part for Silent {
    type Pins = Two;
    fn prefix(&self) -> &str {
        "C"
    }
    fn footprint(&self) -> &str {
        "lib:C"
    }
}

fn states(c: &Circuit) -> Vec<(String, State)> {
    c.check().claims.iter().map(|x| (x.path.clone(), x.state())).collect()
}

/// A source of so many volts with a resistor to ground.
fn simple(v: f64) -> (Circuit, Node, Placed<R>) {
    let mut c = Circuit::new();
    let plus = c.source("plus", volts(v), amps(1.0));
    let r = c.part("r", R);
    c.join((plus, r.a));
    let gnd = c_ground(&mut c);
    c.join((gnd, r.b));
    (c, plus, r)
}

fn c_ground(c: &mut Circuit) -> Node {
    let n = c.node("gnd");
    c.ground(n);
    n
}

#[test]
fn a_part_is_held_against_the_voltages_it_sees() {
    // (a net with one pad is a loose end, so give each a second one)
    let loose = |mut c: Circuit, r: &Placed<R>| {
        let other = c.part("other", R);
        c.join((r.a, other.a));
        c.join((r.b, other.b));
        c
    };
    let (c, _, r) = simple(9.0);
    assert!(loose(c, &r).check().ok());
    let (c, _, r) = simple(12.0);
    assert_eq!(loose(c, &r).check().failed().count(), 2);
}

#[test]
fn a_voltage_nobody_knows_is_not_checked_and_not_met() {
    let mut c = Circuit::new();
    let (r, s) = (c.part("r", R), c.part("s", R));
    c.join((r.a, s.a));
    c.join((r.b, s.b));
    c.ground(r.b);
    assert_eq!(states(&c), [("r".into(), State::NotChecked), ("s".into(), State::NotChecked)]);
    c.volts(r.a, volts(5.0));
    assert_eq!(states(&c), [("r".into(), State::Met), ("s".into(), State::Met)]);
}

#[test]
fn two_nets_that_move_together_are_not_held_apart() {
    let mut c = Circuit::new();
    let (r, s) = (c.part("r", R), c.part("s", R));
    c.join((r.a, s.b));
    c.join((r.b, s.a));
    c.volts(r.a, volts(0.0).to(20.0));
    c.volts(r.b, volts(0.0).to(15.0));
    assert_eq!(c.check().failed().count(), 2); // -15 to 20 V, for all one knows
    c.volts_between(r.a, r.b, volts(4.0).to(6.0));
    assert!(c.check().ok(), "{}", c.check()); // r is asked in that direction, s in the other
}

#[test]
fn loose_ends_are_mistakes_unless_somebody_says_so() {
    let mut c = Circuit::new();
    let (r, s) = (c.part("r", R), c.part("s", R));
    c.join((r.a, s.a));
    c.volts(r.a, volts(1.0));
    let loose: Vec<_> = c.check().failed().map(|x| x.path.clone()).collect();
    assert_eq!(loose, ["r.b", "s.b"]);
    assert!(c.check().count(State::NotChecked) > 0); // nobody says what is on them
    c.open([r.b, s.b, r.a]);
    let wrong: Vec<_> = c.check().failed().map(|x| x.path.clone()).collect();
    assert_eq!(wrong, ["r.a"]); // to be left open, and joined
    assert_eq!(c.check().count(State::NotChecked), 0); // nothing is
}

#[test]
fn a_supply_has_to_be_there_to_suit_and_to_suffice() {
    let mut c = Circuit::new();
    let hungry = c.load("hungry", volts(3.0).to(3.6), amps(0.3));
    let other = c.load("other", volts(4.5).to(5.5), amps(0.3));
    let failed = |c: &Circuit| c.check().failed().map(|x| x.to_string()).collect::<Vec<_>>();
    assert_eq!(failed(&c).len(), 2);
    let plus = c.source("plus", volts(3.3), amps(0.5));
    c.join((plus, hungry, other));
    let said = failed(&c);
    assert_eq!(said.len(), 2, "{said:?}");
    assert!(said[0].contains("other: on plus: 3.3 V, allowed 4.5 to 5.5 V"), "{said:?}");
    assert!(said[1].contains("plus: has to give: 600 mA, allowed 0 to 500 mA"), "{said:?}");
    let second = c.source("second", volts(3.3), amps(0.5));
    c.join((plus, second));
    assert!(failed(&c).iter().any(|t| t.contains("two sources")));
}

#[test]
fn what_leans_on_something_else_is_neither_met_nor_failed() {
    let mut c = Circuit::new();
    c.claim("a", volts(5.0), volts(0.0).to(3.0)).leans_on("a person");
    c.claim("b", volts(1.0).unchecked("a guess"), volts(0.0).to(3.0));
    c.claim("c", volts(1.0), volts(0.0).to(3.0).unchecked("another"));
    let report = c.check();
    let states: Vec<_> = report.claims.iter().map(|x| x.state()).collect();
    assert_eq!(states, [State::LeansOn, State::Unproven, State::Unproven]);
    assert_eq!(report.unchecked().into_keys().collect::<Vec<_>>(), ["a guess", "another"]);
}

#[test]
fn a_reference_stays_with_its_part() {
    let build = |order: &[&str]| {
        let mut c = Circuit::new();
        let all: Vec<_> = order.iter().map(|n| c.part(n, R)).collect();
        c.join(all.iter().map(|r| r.a).collect::<Vec<_>>());
        c.join(all.iter().map(|r| r.b).collect::<Vec<_>>());
        c
    };
    let mut names = Names::default();
    build(&["x", "y"]).design("d", &mut names).unwrap();
    assert_eq!((names.parts["x"].as_str(), names.parts["y"].as_str()), ("R1", "R2"));
    let d = build(&["new", "y", "x"]).design("d", &mut names).unwrap();
    assert_eq!((names.parts["x"].as_str(), names.parts["y"].as_str(), names.parts["new"].as_str()), ("R1", "R2", "R3"));
    assert_eq!(d.nets.values().next().unwrap().pads.len(), 3);
}

#[test]
fn a_design_with_a_mistake_is_none() {
    let mut c = Circuit::new();
    let (r, s) = (c.part("r", R), c.part("s", R));
    let nowhere = c.node("nowhere");
    c.join((r.a, s.a));
    c.join((r.b, s.b));
    c.lines(r.a).name("X");
    c.lines(s.a).name("Y");
    c.require(width(nowhere, 0.4), "a net without a pad");
    let wrong = c.design("d", &mut Names::default()).unwrap_err();
    assert_eq!(wrong.len(), 2, "{wrong:?}");
    assert!(wrong[0].contains("two names") && wrong[1].contains("nowhere is on no net"), "{wrong:?}");
}

#[test]
fn the_wider_of_two_wishes_for_a_net_holds() {
    let mut c = Circuit::new();
    let (r, s) = (c.part("r", R), c.part("s", R));
    c.join((r.a, s.a));
    c.join((r.b, s.b));
    c.lines(r.a).name("X").track(0.3);
    c.lines(s.a).track(0.6);
    let d = c.design("d", &mut Names::default()).unwrap();
    assert_eq!(d.nets["X"].track, Some(0.6));
}

#[test]
fn a_part_without_a_model_stops_the_simulation_unless_it_is_left_out() {
    let (mut c, plus, r) = simple(1.0);
    let silent = c.part("silent", Silent);
    c.join((r.a, silent.a));
    c.join((r.b, silent.b));
    let run =
        |sim: Sim| sim.drive(plus, Wave::Steady(1.0)).run(seconds(1e-3), seconds(1e-5)).map(|t| t.of(plus).mean());
    assert!(run(Sim::new(&c)).unwrap_err().contains("silent"));
    assert!((run(Sim::new(&c).without("silent")).unwrap() - 1.0).abs() < 1e-3);
}

#[test]
fn a_divider_divides() {
    let mut c = Circuit::new();
    let (r, s) = (c.part("r", R), c.part("s", R));
    c.join((r.b, s.a));
    c.ground(s.b);
    let traces = Sim::new(&c).drive(r.a, Wave::step(0.0, 5.0, 1e-3, 1e-6)).run(seconds(2e-3), seconds(1e-5)).unwrap();
    let middle = traces.of(s.a);
    assert!(middle.between(0.0, 0.99e-3).max().abs() < 1e-3);
    assert!((middle.between(1.01e-3, 2e-3).mean() - 2.5).abs() < 1e-3);
}

/// A guard across an input that somebody else joins.
struct Guarded;

impl Block for Guarded {
    type Ports = Node;
    fn build(&self, c: &mut Circuit) -> Node {
        let (guard, inside) = (c.part("guard", R), c.part("inside", R));
        c.join((guard.a, inside.a));
        c.join((guard.b, inside.b));
        c.require(behind(guard.a, inside.a, 0.5), "whatever comes in meets the guard first");
        guard.a.into()
    }
}

#[test]
fn a_block_can_put_a_pin_behind_its_guard_without_knowing_who_joins() {
    let mut c = Circuit::new();
    let input = c.block("x", &Guarded);
    let (plug, more, other) = (c.part("plug", R), c.part("more", R), c.part("other", R));
    c.join((input, plug.a, more.b));
    c.join((plug.b, more.a, other.a, other.b));
    let mut names = Names::default();
    let d = c.design("d", &mut names).unwrap();
    let pad = |part: &str, n: u8| format!("{}.{n}", names.parts[part]);
    let r = &d.requirements[0];
    assert_eq!((r.kind.as_str(), &r.of, r.limit), ("past", &vec![pad("x.guard", 1)], Some(0.5)));
    assert_eq!(r.to, [pad("x.inside", 1), pad("plug", 1), pad("more", 2)]);
}

#[test]
fn a_guard_that_nobody_joins_is_a_mistake() {
    let mut c = Circuit::new();
    c.block("x", &Guarded);
    let wrong = c.design("d", &mut Names::default()).unwrap_err();
    assert!(wrong.iter().any(|w| w.contains("nothing joins x.guard.a from outside")), "{wrong:?}");
}

/// By itself ngspice sees about every fifth of these edges late: see `Sim::watch`.
#[test]
fn no_edge_is_seen_late() {
    let mut c = Circuit::new();
    let (r, s) = (c.part("r", R), c.part("s", R));
    c.join((r.b, s.a));
    c.ground(s.b);
    let (mut points, mut high) = (vec![(0.0, 0.0)], false);
    let edges: Vec<f64> = (1..200).map(|i| f64::from(i) * 1.0137e-3 + f64::from(i * i % 97) * 1e-7).collect();
    for at in &edges {
        points.extend([(*at, f64::from(high)), (at + 1e-8, f64::from(!high))]);
        high = !high;
    }
    let traces = Sim::new(&c).drive(r.a, Wave::Points(points)).run(seconds(0.21), seconds(2e-5)).unwrap();
    let volts = traces.of(r.a);
    let late = edges.iter().enumerate().filter(|(i, at)| (volts.at(*at + 1.1e-8) - f64::from(i % 2 == 0)).abs() > 0.01);
    assert_eq!(late.count(), 0);
}

#[test]
fn a_pin_is_found_by_its_name_in_the_program() {
    let mut c = Circuit::new();
    let (outside, r) = (c.block("input", &Guarded), c.part("r", R));
    assert_eq!(c.pin("input.guard.a").map(Node::from), Some(outside));
    assert_eq!(c.pin("r.b"), Some(r.b));
    for wrong in ["input.guard.c", "input.gone.b", "input", ""] {
        assert_eq!(c.pin(wrong), None, "{wrong}");
    }
}
