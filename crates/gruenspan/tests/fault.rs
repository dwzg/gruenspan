//! Sabotage and the edge, on circuits small enough to know the answers.
use gruenspan::edge::World;
use gruenspan::fault::{Fault, sabotage};
use gruenspan::pins;
use gruenspan::prelude::*;
use gruenspan::scene::Scene;
use gruenspan::sim::{Sim, Traces, Wave};

pins! { pub struct TwoPins { a: Passive "" [1], b: Passive "" [2] } }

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
        vec![Limit::Heat(watts(0.1))]
    }
    fn spice(&self) -> Option<&dyn Spice<TwoPins>> {
        Some(self)
    }
}

impl Spice<TwoPins> for Resistor {
    fn spice(&self, p: &TwoPins, deck: &mut Deck) {
        deck.resistor(&deck.net(p.a), &deck.net(p.b), ohms(self.0));
    }
}

/// A part whose model knows nothing.
struct Dumb;

impl Part for Dumb {
    type Pins = TwoPins;
    fn prefix(&self) -> &str {
        "U"
    }
    fn footprint(&self) -> &str {
        "Package_SO:SOIC-8"
    }
    fn spice(&self) -> Option<&dyn Spice<TwoPins>> {
        Some(self)
    }
}

impl Spice<TwoPins> for Dumb {
    fn spice(&self, _: &TwoPins, _: &mut Deck) {}
}

struct Divider {
    top: Placed<Resistor>,
    bottom: Placed<Resistor>,
}

/// 10 V through 1 k and 1 k, one more of 1 M beside the lower one, and something that nobody knows.
fn divider() -> (Circuit, Divider) {
    let mut c = Circuit::new();
    let (top, bottom) = (c.part("top", Resistor(1e3)), c.part("bottom", Resistor(1e3)));
    let (spare, dumb) = (c.part("spare", Resistor(1e6)), c.part("dumb", Dumb));
    c.join((top.b, bottom.a, spare.a));
    c.join((bottom.b, spare.b, dumb.b));
    c.join((top.a, dumb.a));
    c.ground(bottom.b);
    (c, Divider { top, bottom })
}

fn scene<'a>(c: &'a Circuit, d: &'a Divider, volts_: f64, half: Volts) -> Scene<'a> {
    let sim = Sim::new(c).drive_behind(d.top.a, Wave::Steady(volts_), ohms(1.0));
    let seen = |t: &Traces| t.of(d.bottom.a).between(5e-4, 1e-3).range();
    Scene::new("on", sim, seconds(1e-3), seconds(1e-5), (5e-4, 1e-3)).expect("half", half, seen).expect(
        "something",
        volts(-100.0).to(100.0),
        seen,
    )
}

#[test]
fn it_asks_after_what_nobody_misses() {
    let (c, d) = divider();
    let faults = c.faults("");
    // each of the four open or shorted; what is parallel is shorted once
    assert_eq!(faults.len(), 8);
    let s = sabotage(&c, &[scene(&c, &d, 10.0, volts(4.8).to(5.2))], &faults).unwrap();
    assert_eq!(s.cases.iter().map(|c| c.faults.len()).sum::<usize>(), 8);
    assert_eq!(s.cases.len(), 7);
    assert_eq!(s.questions(), ["spare open"]);
    assert_eq!(s.untold(), ["dumb open"]);
    assert_eq!(s.idle(), ["on: something"]);

    let s = s.because("spare open", "it is for luck").because("bottom", "somebody thinks so");
    assert!(s.questions().is_empty());
    assert_eq!(s.outdated(), ["bottom"], "that one is missed, and needs no reason");
    let text = s.to_string();
    assert!(text.starts_with("8 faults: 6 noticed, 1 by nobody, 1 nobody can tell of"), "{text}");
}

#[test]
fn a_part_and_not_another_that_begins_alike() {
    let (c, d) = divider();
    let s = sabotage(&c, &[scene(&c, &d, 10.0, volts(4.8).to(5.2))], &c.faults("")).unwrap();
    assert_eq!(s.because("spa", "half a name").questions(), ["spare open"]);
}

/// With 18 V, a short of one resistor gives the other 0.32 W.
#[test]
fn a_fault_takes_others_with_it() {
    let (c, d) = divider();
    let s = sabotage(&c, &[scene(&c, &d, 18.0, volts(8.5).to(9.5))], &c.faults("")).unwrap();
    let case = |name: &str| s.cases.iter().find(|c| c.faults.iter().any(|f| f == name)).unwrap();
    assert_eq!(case("top shorted").victims().into_iter().collect::<Vec<_>>(), ["bottom"]);
    assert_eq!(case("bottom shorted").victims().into_iter().collect::<Vec<_>>(), ["top"]);
    assert!(case("top open").victims().is_empty());
    assert!(s.effects().contains("| top shorted | half: 18 V | bottom |"), "{}", s.effects());
}

#[test]
fn what_goes_wrong_by_itself_is_an_error() {
    let (c, d) = divider();
    let e = sabotage(&c, &[scene(&c, &d, 10.0, volts(1.0).to(2.0))], &c.faults("")).err().unwrap();
    assert!(e.contains("with nothing broken") && e.contains("half: 5 V"), "{e}");
}

#[test]
fn the_guide_leads_to_the_fault() {
    let (c, d) = divider();
    let s = sabotage(&c, &[scene(&c, &d, 10.0, volts(4.8).to(5.2))], &c.faults("")).unwrap();
    let guide = s.guide(&c, 0, &[("middle", d.bottom.a.into())]);
    let at = |half: f64, volts: f64| guide.follow(|point| if point == "middle" { volts } else { half });
    assert_eq!(at(0.0, 10.0), ["top shorted", "bottom open"]);
    let mut left = at(0.0, 0.0);
    left.sort_unstable();
    assert_eq!(left, ["bottom shorted or spare shorted", "dumb shorted", "top open"]);
    assert_eq!(at(1.0, 5.0), ["nothing that shows here"]);
    assert!(guide.to_string().contains("- **middle has 10.0 V**"), "{guide}");
    // at the input one would see the short of the whole
    let (left, _) = guide.more.clone().unwrap();
    assert!(left < guide.left);
}

/// The lower resistor's own pin, and not what the net has without it.
#[test]
fn a_loose_pin_has_a_voltage_of_its_own() {
    let (c, d) = divider();
    let sim = Sim::new(&c).drive(d.top.a, Wave::Steady(10.0)).broken(Fault::Open(d.bottom.a));
    let t = sim.run(seconds(1e-3), seconds(1e-5)).unwrap();
    assert!(t.of(d.bottom.a).max().abs() < 1e-3);
    assert!((t.of(d.top.b).at(5e-4) - 10.0).abs() < 0.02);
}

fn world<'a>(c: &'a Circuit, d: &'a Divider) -> World<'a> {
    // half of the source plus an offset: 1 V to 6.5 V are right
    let with = |k: &[f64]| {
        let sim = Sim::new(c).drive(d.top.a, Wave::Steady(k[0] + k[1]));
        let seen = |t: &Traces| t.of(d.bottom.a).between(5e-4, 1e-3).range();
        Scene::new("world", sim, seconds(1e-3), seconds(1e-5), (5e-4, 1e-3)).expect("half", volts(1.0).to(6.5), seen)
    };
    World::new(with).knob("source", volts(4.0), volts(20.0)).knob("offset", volts(0.0), volts(8.0)).knob(
        "moon",
        ohms(1.0),
        ohms(100.0),
    )
}

#[test]
fn it_finds_how_far_and_what_is_too_much_together() {
    let (c, d) = divider();
    let world = world(&c, &d);
    let reach = world.reach().unwrap();
    // 13 V at the source make 6.5 V, less a bit for the third resistor
    assert!((reach[0].holds - 13.0).abs() < 0.05, "{}", reach[0]);
    let (fails, what) = reach[0].fails.clone().unwrap();
    assert!(fails > reach[0].holds && fails - reach[0].holds < 0.05 && what.starts_with("half: 6.5"), "{what}");
    assert!(reach[1].fails.is_none() && reach[1].holds == 8.0, "4 V and 8 V are not too much");
    assert!(reach[2].fails.is_none(), "the moon has nothing to do with it");

    let search = world.trouble(&reach, 8).unwrap();
    let [trouble] = &search.troubles[..] else { panic!("{search}") };
    let volts: Vec<f64> = trouble.settings.iter().map(|s| s.1.trim_end_matches(" V").parse().unwrap()).collect();
    assert_eq!(trouble.settings.iter().map(|s| s.0.as_str()).collect::<Vec<_>>(), ["source", "offset"]);
    assert!((13.0..13.6).contains(&volts.iter().sum::<f64>()), "just over the edge, not far beyond it: {volts:?}");
}

#[test]
fn what_fails_when_calm_has_no_edge() {
    let (c, d) = divider();
    let world =
        World::new(|k: &[f64]| scene(&c, &d, k[0], volts(1.0).to(2.0))).knob("source", volts(10.0), volts(20.0));
    assert!(world.reach().err().unwrap().starts_with("with everything calm: half: 5 V"));
}
