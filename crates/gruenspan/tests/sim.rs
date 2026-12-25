//! The simulation: ranges, currents, heat, and whether parts outlive it.
use gruenspan::prelude::*;
use gruenspan::sim::{Sim, Traces, Wave, stands};
use gruenspan::{Report, State};

pins! { pub struct Two { a: Passive "" [1], b: Passive "" [2] } }

/// A resistor that stands `volts` either way, `most` amps for good, twice that for a moment, and `heat`, five times that for 1 ms.
struct R {
    ohms: Ohms,
    volts: f64,
    most: f64,
    heat: f64,
}

const TOUGH: R = R { ohms: ohms(100.0).to(200.0), volts: 1e3, most: 1e3, heat: 1e6 };

impl Part for R {
    type Pins = Two;
    fn prefix(&self) -> &str {
        "R"
    }
    fn footprint(&self) -> &str {
        "lib:R"
    }
    fn ratings(&self, p: &Two) -> Vec<Rating> {
        vec![Rating { from: p.a, to: p.b, volts: volts(self.volts).either_way() }]
    }
    fn limits(&self, p: &Two) -> Vec<Limit> {
        vec![
            Limit::Steady(p.a, amps(self.most).either_way()),
            Limit::Peak(p.a, amps(2.0 * self.most).either_way()),
            Limit::Heat(watts(self.heat)),
            Limit::Pulse(watts(5.0 * self.heat), seconds(1e-3)),
        ]
    }
    fn spice(&self) -> Option<&dyn Spice<Two>> {
        Some(self)
    }
}
impl Spice<Two> for R {
    fn spice(&self, p: &Two, deck: &mut Deck) {
        deck.resistor(&deck.net(p.a), &deck.net(p.b), self.ohms);
    }
}

/// Does something, and nobody says what it stands.
struct Untold;
impl Part for Untold {
    type Pins = Two;
    fn prefix(&self) -> &str {
        "R"
    }
    fn footprint(&self) -> &str {
        "lib:R"
    }
    fn spice(&self) -> Option<&dyn Spice<Two>> {
        Some(self)
    }
}
impl Spice<Two> for Untold {
    fn spice(&self, p: &Two, deck: &mut Deck) {
        deck.resistor(&deck.net(p.a), &deck.net(p.b), ohms(1e3));
    }
}

fn divider(high: R, low: R) -> (Circuit, Placed<R>, Placed<R>) {
    let mut c = Circuit::new();
    let (high, low) = (c.part("high", high), c.part("low", low));
    c.join((high.b, low.a));
    c.ground(low.b);
    (c, high, low)
}

/// 10 V, and from 2 to 3 ms 30 V.
fn surge<'a>(c: &'a Circuit, high: &Placed<R>) -> Vec<Traces<'a>> {
    let sim = Sim::new(c).drive(high.a, Wave::pulse(10.0, 30.0, 2e-3, 3e-3, 1e-6));
    sim.corners(6, seconds(10e-3), seconds(2e-5)).unwrap()
}

fn failed(report: &Report) -> Vec<String> {
    report.failed().map(|c| c.to_string()).collect()
}

#[test]
fn a_run_takes_the_ends_it_is_told_to() {
    let (c, high, low) = divider(TOUGH, TOUGH);
    let share = |corner| {
        let t = Sim::new(&c).at(corner).metered().drive(high.a, Wave::Steady(10.0));
        let t = t.run(seconds(1e-3), seconds(1e-5)).unwrap();
        (t.of(low.a).mean(), t.current(high.a).mean())
    };
    let near = |(v, i): (f64, f64), volts: f64, amps: f64| (v - volts).abs() < 1e-3 && (i - amps).abs() < 1e-5;
    assert!(near(share(Corner::Middle), 5.0, 10.0 / 300.0));
    assert!(near(share(Corner::Lows), 5.0, 10.0 / 200.0));
    assert!(near(share(Corner::Highs), 5.0, 10.0 / 400.0));
    let mixed: Vec<_> = (0..16).map(|n| share(Corner::Mixed(n))).collect();
    // each resistor for itself: all four combinations are among them, and the same number gives the same again
    for volts in [10.0 / 3.0, 5.0, 20.0 / 3.0] {
        assert!(mixed.iter().any(|m| (m.0 - volts).abs() < 1e-3), "{volts} V is not among {mixed:?}");
    }
    assert_eq!(share(Corner::Mixed(3)), mixed[3]);
}

#[test]
fn currents_and_heat_are_what_ohm_says() {
    let (c, high, low) = divider(TOUGH, TOUGH);
    let t = Sim::new(&c).metered().drive(high.a, Wave::Steady(30.0)).run(seconds(1e-3), seconds(1e-5)).unwrap();
    assert!((t.current(high.a).mean() - 0.1).abs() < 1e-5 && (t.current(high.b).mean() + 0.1).abs() < 1e-5);
    assert!((t.current(low.b).mean() + 0.1).abs() < 1e-5, "into ground as well");
    assert!((t.heat(&high).mean() - 1.5).abs() < 1e-3);
    assert!((t.across(high.a, high.b).mean() - 15.0).abs() < 1e-3);
}

#[test]
fn a_source_behind_a_resistor_gives_way() {
    let (c, high, low) = divider(TOUGH, TOUGH);
    let sim = Sim::new(&c).at(Corner::Lows).drive_behind(high.a, Wave::Steady(10.0), ohms(50.0));
    let t = sim.run(seconds(1e-3), seconds(1e-5)).unwrap();
    assert!((t.of(high.a).mean() - 8.0).abs() < 1e-3 && (t.of(low.a).mean() - 4.0).abs() < 1e-3);
}

#[test]
fn a_part_that_stands_it_all_is_met_and_each_one_that_does_not_is_found() {
    // at its worst each has 100 and the other 200 ohm or both have 100: 20 V, 0.15 A and 3 W in the surge, 0.05 A and
    // 0.25 W for good
    let enough = || R { ohms: ohms(100.0).to(200.0), volts: 21.0, most: 0.08, heat: 0.7 };
    let (c, high, _) = divider(enough(), TOUGH);
    let report = stands(&surge(&c, &high), (5e-3, 10e-3));
    assert!(report.ok() && report.count(State::NotChecked) == 0, "{report}");
    let cases = [
        (R { volts: 19.0, ..enough() }, "sees from a to b"),
        (R { most: 0.07, ..enough() }, "at any moment"),
        (R { heat: 0.4, ..enough() }, "within 1 ms"),
    ];
    for (weak, what) in cases {
        let (c, high, _) = divider(weak, TOUGH);
        let said = failed(&stands(&surge(&c, &high), (5e-3, 10e-3)));
        assert!(said.len() == 1 && said[0].contains(what) && said[0].contains("the worst with"), "{what}: {said:?}");
    }
    // what is true for good is asked of the stretch that goes on, not of the surge
    for (weak, what) in [(R { most: 0.04, ..enough() }, "for good"), (R { heat: 0.2, ..enough() }, "heat for good")] {
        let (c, high, _) = divider(weak, TOUGH);
        let said = failed(&stands(&surge(&c, &high), (5e-3, 10e-3)));
        assert!(said.iter().any(|s| s.contains(what)), "{what}: {said:?}");
    }
}

#[test]
fn what_nobody_says_or_meters_is_not_checked() {
    let mut c = Circuit::new();
    let (r, untold) = (c.part("r", TOUGH), c.part("untold", Untold));
    c.join((r.b, untold.a));
    c.ground(untold.b);
    let sim = Sim::new(&c).drive(r.a, Wave::Steady(1.0));
    let open = |t: Traces| {
        let report = stands(&[t], (0.0, 1e-3));
        assert!(report.ok());
        report.claims.iter().filter(|c| c.state() == State::NotChecked).map(|c| c.path.clone()).collect::<Vec<_>>()
    };
    assert_eq!(open(sim.clone().metered().run(seconds(1e-3), seconds(1e-5)).unwrap()), ["untold"]);
    assert_eq!(open(sim.run(seconds(1e-3), seconds(1e-5)).unwrap()), ["r"; 4]);
}

#[test]
fn a_complaint_of_ngspice_names_the_net() {
    /// A current into a net that leads nowhere.
    struct Lost;
    impl Part for Lost {
        type Pins = Two;
        fn prefix(&self) -> &str {
            "I"
        }
        fn footprint(&self) -> &str {
            "lib:I"
        }
        fn spice(&self) -> Option<&dyn Spice<Two>> {
            Some(self)
        }
    }
    impl Spice<Two> for Lost {
        fn spice(&self, p: &Two, deck: &mut Deck) {
            let (a, b) = (deck.net(p.a), deck.net(p.b));
            deck.element('V', format!("{a} {b} 1"));
            deck.element('V', format!("{a} {b} 2"));
        }
    }
    let mut c = Circuit::new();
    let lost = c.part("lost", Lost);
    c.ground(lost.b);
    let said = Sim::new(&c).run(seconds(1e-3), seconds(1e-5)).err().unwrap();
    assert!(said.contains("lost"), "{said}");
}

pins! { pub struct Pair { one: Passive "" [1], two: Passive "" [2], gnd: Passive "" [3] } }

/// Two resistors to one ground, and each stands so much by itself, for 1 ms.
struct TwoWays(f64);
impl Part for TwoWays {
    type Pins = Pair;
    fn prefix(&self) -> &str {
        "R"
    }
    fn footprint(&self) -> &str {
        "lib:R3"
    }
    fn limits(&self, p: &Pair) -> Vec<Limit> {
        [p.one, p.two].map(|way| Limit::PulseAt(way, p.gnd, watts(self.0), seconds(1e-3))).to_vec()
    }
    fn spice(&self) -> Option<&dyn Spice<Pair>> {
        Some(self)
    }
}
impl Spice<Pair> for TwoWays {
    fn spice(&self, p: &Pair, deck: &mut Deck) {
        let gnd = deck.net(p.gnd);
        deck.resistor(&deck.net(p.one), &gnd, ohms(100.0));
        deck.resistor(&deck.net(p.two), &gnd, ohms(100.0));
    }
}

#[test]
fn each_way_through_a_part_has_its_own_limit() {
    // 1 W in each, from either side of ground
    let report = |stands_so_much| {
        let mut c = Circuit::new();
        let x = c.part("x", TwoWays(stands_so_much));
        c.ground(x.gnd);
        let sim = Sim::new(&c).drive(x.one, Wave::Steady(10.0)).drive(x.two, Wave::Steady(-10.0)).metered();
        stands(&[sim.run(seconds(5e-3), seconds(1e-5)).unwrap()], (1e-3, 5e-3))
    };
    let (enough, weak) = (report(1.2), failed(&report(0.8)));
    assert!(enough.ok(), "{enough}"); // both together are 2 W, and nobody asks for that
    assert_eq!(weak.len(), 2, "{weak:?}");
    assert!(weak[0].contains("from one to gnd") && weak[1].contains("from two to gnd"), "{weak:?}");
}
