//! Tests before a board leaves the house, for one small enough to know them.
use gruenspan::fault::Fault;
use gruenspan::prelude::*;
use gruenspan::proof::{Bench, Doing, Reads};
use gruenspan::sim::Corner;

pins! { pub struct TwoPins { a: Passive "" [1], b: Passive "" [2] } }

/// 5 %, and a quarter of a watt.
#[derive(Clone)]
struct Resistor(f64);

impl Part for Resistor {
    type Pins = TwoPins;
    fn prefix(&self) -> &str {
        "R"
    }
    fn footprint(&self) -> &str {
        "Resistor_SMD:R_0805_2012Metric"
    }
    fn limits(&self, _: &TwoPins) -> Vec<Limit> {
        vec![Limit::Heat(watts(0.25))]
    }
    fn spice(&self) -> Option<&dyn Spice<TwoPins>> {
        Some(self)
    }
}

impl Spice<TwoPins> for Resistor {
    fn spice(&self, p: &TwoPins, deck: &mut Deck) {
        deck.resistor(&deck.net(p.a), &deck.net(p.b), ohms(self.0).tol(0.05));
    }
}

/// Two points, and 1 k from each to ground.
fn board() -> (Circuit, [Node; 3]) {
    let mut c = Circuit::new();
    let [left, right] = [("left", 1e3), ("right", 1e3)].map(|(name, ohm)| c.part(name, Resistor(ohm)));
    let (one, two, gnd) = (c.node("one"), c.node("two"), c.node("gnd"));
    c.join((one, left.a));
    c.join((two, right.a));
    c.join((gnd, left.b, right.b));
    c.ground(gnd);
    (c, [one, two, gnd])
}

fn fault(c: &Circuit, name: &str) -> Fault {
    *c.faults("").iter().find(|f| f.name(c) == name).unwrap()
}

/// Without a wire it takes one test at each point. With the two joined one test shows either. And 20 V at 1 k are 0.4 W.
#[test]
fn a_wire_makes_one_test_of_two() {
    let (c, [one, two, gnd]) = board();
    let bench = |volts: &[f64], behind: f64| {
        Bench::new(&c, volts, &[behind], 1.0).reaches("one", one).reaches("ground", gnd).reaches("two", two)
    };
    let faults = [fault(&c, "left open"), fault(&c, "right open")];
    let found = bench(&[5.0, 60.0], 1e3).search(&faults, (20, 5)).unwrap();
    assert_eq!((found.tests.len(), found.hidden.len()), (1, 0), "{found}");
    assert_eq!((found.tests[0].doing.volts, found.tests[0].doing.joined), (5.0, Some((0, 2))));
    // what a good board does not stand is no test
    let rough = Doing { at: 0, volts: 20.0, behind: 1.0, joined: None };
    let hurts = bench(&[], 1.0).hurts(&[rough, Doing { volts: 5.0, ..rough }]).unwrap();
    assert!(
        hurts[0].as_ref().is_some_and(|w| w.starts_with("left turns into heat")) && hurts[1].is_none(),
        "{hurts:?}"
    );
    let none = bench(&[20.0], 1.0).search(&faults[..1], (20, 5)).unwrap();
    assert_eq!((none.tests.len(), none.hidden), (0, vec![0]));
}

/// A tenth more than a good board may have is beyond the limits, and still no proof.
#[test]
fn what_is_just_beyond_its_limits_is_not_clear() {
    let (c, [one, _, gnd]) = board();
    let bench = Bench::new(&c, &[], &[], 1.0).reaches("one", one).reaches("ground", gnd);
    let doing = Doing { at: 0, volts: 5.0, behind: 1.0, joined: None };
    let mut tests: Vec<_> = bench.limits(&[doing], &Corner::all(20)).unwrap().into_iter().flatten().collect();
    let read = |tests: &[_], fault| bench.reads(tests, &[(fault, Corner::Middle)]).unwrap()[0][0];
    assert_eq!(read(&tests, None), Some(Reads::Fits));
    assert_eq!(read(&tests, Some(fault(&c, "left open"))), Some(Reads::FarOff));
    // 5 mA, and somebody allows 4.5 at most
    tests[0].allowed[0] = (4e-3, 4.5e-3);
    assert_eq!(read(&tests, None), Some(Reads::Off));
}
