//! What a chip finds out by talking to whoever else is at the same wire.
use gruenspan::know::{Chip, Found, Insider, Says, Way};
use gruenspan::prelude::*;
use gruenspan::sim::{Corner, Sim, Wave};

pins! { pub struct TwoPins { a: Passive "" [1], b: Passive "" [2] } }

#[derive(Clone, Copy)]
struct Resistor(f64);

impl Part for Resistor {
    type Pins = TwoPins;
    fn prefix(&self) -> &str {
        "R"
    }
    fn footprint(&self) -> &str {
        "Resistor_SMD:R_0805_2012Metric"
    }
    fn spice(&self) -> Option<&dyn Spice<TwoPins>> {
        Some(self)
    }
}

impl Spice<TwoPins> for Resistor {
    fn spice(&self, p: &TwoPins, deck: &mut Deck) {
        let (a, b) = (deck.net(p.a), deck.net(p.b));
        deck.resistor(&a, &b, ohms(self.0).tol(0.05));
    }
}

pins! {
    pub struct ChipPins {
        supply: PowerIn "" [1], gnd: PowerIn "" [2], mouth: Bidirectional "" [3], ear: Bidirectional "" [4],
        key: Bidirectional "" [5],
    }
}

struct Controller;

impl Part for Controller {
    type Pins = ChipPins;
    fn prefix(&self) -> &str {
        "U"
    }
    fn footprint(&self) -> &str {
        "Package_SO:SOIC-8"
    }
    fn spice(&self) -> Option<&dyn Spice<ChipPins>> {
        Some(self)
    }
}

impl Spice<ChipPins> for Controller {
    fn spice(&self, p: &ChipPins, deck: &mut Deck) {
        let (supply, gnd) = (deck.net(p.supply), deck.net(p.gnd));
        deck.resistor(&supply, &gnd, ohms(1e3));
    }
}

/// It says a word by pulling a wire low, and hears by another pin what is on it. `out` leads to the others. And there is a key.
fn board() -> (Circuit, ChipPins, [Node; 3]) {
    let mut c = Circuit::new();
    let chip = c.part("chip", Controller);
    let [say, hear, up, out, turn, guard] =
        [("say", 1e3), ("hear", 1e3), ("up", 5e3), ("out", 100.0), ("turn", 1e3), ("guard", 1e6)]
            .map(|(name, r)| c.part(name, Resistor(r)));
    let [plug, wire, key] = ["plug", "wire", "key"].map(|n| c.node(n));
    c.join((plug, chip.supply, up.a));
    c.join((chip.mouth, say.a));
    c.join((say.b, hear.a, up.b, out.a));
    c.join((chip.ear, hear.b));
    c.join((out.b, wire));
    c.join((key, turn.a));
    c.join((chip.key, turn.b, guard.a));
    c.join((chip.gnd, guard.b));
    c.ground(chip.gnd);
    let pins = *chip;
    (c, pins, [plug, wire, key])
}

fn sim<'a>(c: &'a Circuit, [plug, wire, key]: [Node; 3], on: bool, end: f64) -> Sim<'a> {
    let rises = |to: f64| Wave::step(0.0, to, 0.0, 1e-6);
    // the end of the wire holds it up
    Sim::new(c).drive(plug, rises(3.3)).drive_behind(wire, rises(3.3), ohms(end)).drive_behind(
        key,
        rises(if on { 3.3 } else { 0.0 }),
        ohms(1.0),
    )
}

fn insider<'a>(c: &'a Circuit, p: &ChipPins, at: [Node; 3]) -> Insider<'a> {
    let chip = Chip { supply: p.supply, pulls: ohms(45e3), drives: ohms(30.0), high: 0.75, low: 0.25, samples: 1e-6 };
    let (supply, gnd, wire) = (p.supply, p.gnd, at[1]);
    let says = Says { bits: vec![true, true, false, true, false, false, true], bit: 2e-6, looks: 0.8 };
    let hear = move |t: &gruenspan::sim::Traces, when: f64| match t.of(wire).at(when) {
        v if v < 1.0 => Some(true),
        v if v > 2.0 => Some(false),
        _ => None,
    };
    Insider::new(c, chip, 1e-4, move |t, from, till| t.across(supply, gnd).between(from, till).min() > 3.0)
        .pin("mouth", p.mouth, 1e-5)
        .pin("ear", p.ear, 1e-5)
        .pin("key", p.key, 1e-5)
        .others(says, ("mouth", "ear"), move |sim, word| sim.pull(wire, 0.0, ohms(30.0), word), hear)
        .situation("on", vec![sim(c, at, true, 10e3)])
        .situation("off", vec![sim(c, at, false, 10e3)])
        .beyond("the wire is cut", 0, vec![sim(c, at, true, 1e6)], true)
}

const CORNERS: [Corner; 2] = [Corner::Lows, Corner::Highs];

fn asks(awake: &[usize]) -> Way {
    Way { asks: true, awake: awake.to_vec(), ..Way::default() }
}

/// With `out` gone it hears itself as well as ever, and nobody else does.
#[test]
fn who_is_not_heard_has_to_ask() {
    let (c, p, at) = board();
    let round = insider(&c, &p, at).round(&c.faults(""), &CORNERS, 4).unwrap();
    let blind = |way: &Way| round.blind(way).get("out open").copied();
    assert_eq!(blind(&Way::default()), Some(1.0));
    assert_eq!(blind(&Way { itself: true, ..Way::default() }), Some(1.0));
    // it does not hear them either. If they may be asleep, it can never tell
    assert_eq!(blind(&asks(&[])), Some(1.0));
    assert_eq!(blind(&asks(&[0])), Some(0.5));
    assert_eq!(blind(&asks(&[0, 1])), None);
    assert_eq!(round.often(&asks(&[0])).get("out open"), Some(&0.5), "and on each bench it is the same");
    // and that the wire is cut further on looks just the same
    assert!(round.or_beyond(&asks(&[0, 1]))["out open"].contains("the wire is cut"));
}

/// A key that is shorted to ground looks like one that is off, unless somebody says that it is on.
#[test]
fn the_others_know_better() {
    let (c, p, at) = board();
    let round = insider(&c, &p, at).round(&c.faults(""), &CORNERS, 4).unwrap();
    let blind = |way: &Way| round.blind(way).get("guard shorted").copied();
    let told = Way { told: Some(vec![1, 0]), ..asks(&[0, 1]) };
    assert_eq!((blind(&asks(&[0, 1])), blind(&told)), (Some(1.0), Some(0.5)));
}

#[test]
fn it_says_what_it_may_be_and_calls_nobody_broken_who_sleeps() {
    let (c, p, at) = board();
    let it = insider(&c, &p, at);
    let known = it.learn(&c.faults(""), &CORNERS, 4).unwrap();
    let out = c.faults("").into_iter().find(|f| f.name(&c) == "out open");
    let on = sim(&c, at, true, 10e3);
    let seen = it.talk_to(&known, &[(None, on.clone(), Corner::Mixed(5)), (out, on, Corner::Mixed(5))], false).unwrap();
    let [Some((whole, Some(talk))), Some((cut, Some(alone)))] = &seen[..] else { panic!("{seen:?}") };
    assert_eq!((*talk, *alone), ([1, 1, 1], [1, 0, 0]));
    let sure = asks(&[0, 1]);
    assert_eq!(known.found_by(whole, Some(*talk), &sure, 0), (Found::Nothing, vec![]));
    let (found, beyond) = known.found_by(cut, Some(*alone), &sure, 0);
    let Found::OneOf(all) = found else { panic!("{found:?}") };
    assert!(all.contains(&known.number("out open").unwrap()) && beyond == ["the wire is cut"], "{all:?} {beyond:?}");
    // asleep: a whole board hears just that
    assert_eq!(known.found_by(whole, Some([1, 0, 0]), &asks(&[]), 0).0, Found::Nothing);
}
