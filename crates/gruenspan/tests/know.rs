//! What a chip finds out about its board by its own pins.
use gruenspan::know::{Act, Chip, Ears, Found, Insider, Knowledge};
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
        deck.resistor(&a, &b, ohms(0.97 * self.0).to(1.03 * self.0).tol(0.05));
    }
}

pins! { pub struct ChipPins { supply: PowerIn "" [1], gnd: PowerIn "" [2], volts: Bidirectional "" [3], key: Bidirectional "" [4] } }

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

/// A divider at one pin, and a pull-up at the other.
fn board() -> (Circuit, ChipPins, Node) {
    let mut c = Circuit::new();
    let chip = c.part("chip", Controller);
    let [high, low, up] = [("high", 10e3), ("low", 10e3), ("up", 330e3)].map(|(name, r)| c.part(name, Resistor(r)));
    let plug = c.node("plug");
    c.join((plug, chip.supply, high.a, up.a));
    c.join((chip.volts, high.b, low.a));
    c.join((chip.key, up.b));
    c.join((chip.gnd, low.b));
    c.ground(chip.gnd);
    let pins = *chip;
    (c, pins, plug)
}

fn insider<'a>(c: &'a Circuit, p: &ChipPins, plug: Node, measures: bool) -> Insider<'a> {
    let chip = Chip {
        supply: p.supply,
        pulls: ohms(31.5e3).to(58.5e3),
        drives: ohms(30.0),
        high: 0.75,
        low: 0.25,
        samples: 1e-6,
    };
    let (supply, gnd) = (p.supply, p.gnd);
    let it = Insider::new(c, chip, 1e-4, move |t, from, till| t.across(supply, gnd).between(from, till).min() > 3.0);
    let it = if measures { it.analog("volts", p.volts, volts(0.0).to(3.3), volts(-0.03).to(0.03), 1e-5) } else { it };
    let it = it.pin("key", p.key, 1e-5);
    it.situation("on", vec![Sim::new(c).drive(plug, Wave::step(0.0, 3.3, 0.0, 1e-6))])
}

fn learned(it: &Insider, c: &Circuit) -> Knowledge {
    it.learn(&c.faults(""), &[Corner::Lows, Corner::Highs, Corner::Mixed(1)], 10).unwrap()
}

/// What it finds with this broken, at values it has not learned from.
fn finds<'a>(it: &Insider<'a>, known: &Knowledge, c: &'a Circuit, plug: Node, broken: &str) -> Option<Found> {
    let sim = Sim::new(c).drive(plug, Wave::step(0.0, 3.3, 0.0, 1e-6));
    let fault = c.faults("").into_iter().find(|f| f.name(c) == broken);
    assert!(fault.is_some() || broken == "nothing", "nobody knows {broken}");
    let read = it.ask(known, &[(fault, sim, Corner::Mixed(500))], false).unwrap().remove(0)?;
    Some(known.found(&read, |_| true))
}

#[test]
fn it_tells_apart_what_its_pins_can_tell() {
    let (c, p, plug) = board();
    let it = insider(&c, &p, plug, true);
    let known = learned(&it, &c);
    let finds = |broken: &str| finds(&it, &known, &c, plug, broken);
    assert_eq!(finds("nothing"), Some(Found::Nothing));
    for broken in ["high open", "low open", "up open", "up shorted", "high shorted"] {
        let Some(Found::OneOf(all)) = finds(broken) else { panic!("{broken}: {:?}\n{known}", finds(broken)) };
        assert!(all.contains(&known.number(broken).unwrap()), "{broken}: {all:?}");
        assert!(all.len() <= 3, "{broken}: {all:?}");
    }
    // without its supply it says nothing at all
    assert_eq!(finds("chip.supply open"), None);
}

/// It has learned a broken board from five mixtures. In others the resistor inside is at one end of its range and the one on the board at the other, and what it reads lies further out than all that it has seen.
#[test]
fn a_broken_board_may_lie_beyond_what_it_has_seen() {
    let (c, p, plug) = board();
    let it = insider(&c, &p, plug, true);
    let five: Vec<_> = [Corner::Lows, Corner::Highs].into_iter().chain((1..4).map(Corner::Mixed)).collect();
    let known = it.learn(&c.faults(""), &five, 10).unwrap();
    for broken in ["high open", "low open"] {
        let fault = c.faults("").into_iter().find(|f| f.name(&c) == broken);
        let sim = || Sim::new(&c).drive(plug, Wave::step(0.0, 3.3, 0.0, 1e-6));
        let boards: Vec<_> = (0..150).map(|n| (fault, sim(), Corner::Mixed(1000 + n))).collect();
        for read in it.ask(&known, &boards, false).unwrap() {
            let found = known.found(&read.unwrap(), |_| true);
            let is = known.number(broken).unwrap();
            assert!(matches!(&found, Found::OneOf(all) if all.contains(&is)), "{broken}: {found:?}\n{known}");
        }
    }
}

#[test]
fn it_learns_no_more_than_it_needs() {
    let (c, p, plug) = board();
    let known = learned(&insider(&c, &p, plug, true), &c);
    // at rest and in four acts at two pins: ten readings
    assert!(known.readings.len() <= 5, "{known}");
    assert!(
        known.steps.iter().any(|s| matches!(s.act, Some((1, Act::PullDown)))),
        "the key's pull-up shows only so: {known}"
    );
}

#[test]
fn it_says_where_one_more_pin_would_help() {
    let (c, p, plug) = board();
    let it = insider(&c, &p, plug, false);
    let known = learned(&it, &c);
    assert_eq!(finds(&it, &known, &c, plug, "low open"), Some(Found::Nothing), "the pin that sees it does not measure");
    let (net, shows) = &known.more[0];
    assert!(shows.iter().any(|f| f == "low open"), "{net}: {shows:?}");
    let whole = learned(&insider(&c, &p, plug, true), &c);
    assert!(whole.more.iter().all(|m| m.0 != *net), "it looks there itself: {:?}", whole.more);
}

#[test]
fn what_nobody_has_thought_of_is_unknown() {
    let (c, p, plug) = board();
    let known = learned(&insider(&c, &p, plug, true), &c);
    let read: Vec<i32> = known.readings.iter().map(|_| 777).collect();
    assert_eq!(known.found(&read, |_| true), Found::Unknown);
    // and who is told that it is in none of its situations finds nothing that fits either
    assert_eq!(known.found(&read, |_| false), Found::Unknown);
}

#[test]
fn another_circuit_has_another_mark() {
    let (c, p, plug) = board();
    let (mut other, q, to) = board();
    other.part("more", Resistor(1e6));
    let mark = |c: &Circuit, p: &ChipPins, plug| insider(c, p, plug, true).mark().unwrap();
    assert_eq!(mark(&c, &p, plug), mark(&c, &p, plug));
    assert_ne!(mark(&c, &p, plug), mark(&other, &q, to));
}

/// The table for the firmware, as the compiler and clippy want it.
#[test]
fn it_becomes_a_table_for_firmware() {
    let (c, p, plug) = board();
    let known = learned(&insider(&c, &p, plug, true), &c);
    let out = known.to_rust();
    assert!(out.contains("pub const HANDS: [&str; 2] = [\n    \"volts\",\n    \"key\",\n];"), "{out}");
    assert!(out.contains(&format!("pub static LOOKS: [Look; {}] = [", known.looks.len())), "{out}");
    assert!(out.contains("(u8::MAX, \"nothing\")") && out.contains("Act::PullDown"), "{out}");
}

const EAR: (Volts, Volts) = (volts(0.0).to(2.5), volts(-0.035).to(0.035));

/// Its other pin does not measure. A spare one would hear the most at the divider, if somebody says what voltage there may be.
#[test]
fn an_ear_goes_where_it_shows_the_most_and_only_where_the_voltage_is_known() {
    let (mut c, p, plug) = board();
    let ears = |c: &Circuit| {
        insider(c, &p, plug, false).ears(&c.faults(""), &[Corner::Lows, Corner::Highs], 4, 1, EAR).unwrap()
    };
    let hears = |c: &Circuit, all: &[Ears]| all.iter().flat_map(|e| &e.at).any(|a| c.joined(a.0, p.volts));
    assert!(!hears(&c, &ears(&c)), "nobody has said what it may have");
    c.volts(p.volts, volts(0.0).to(3.3));
    c.volts(p.supply, volts(3.3));
    let all = ears(&c);
    assert!(hears(&c, &all), "{all:?}");
    let best = &all[0];
    assert!(best.shows.iter().any(|f| f == "low open") && best.at[0].2 == 1.0, "{best}");
}

/// 12 V are more than the chip stands.
#[test]
fn beyond_its_supply_an_ear_takes_a_divider() {
    let (mut c, p, plug) = board();
    c.volts(p.volts, volts(0.0).to(12.0));
    let all = insider(&c, &p, plug, false).ears(&c.faults(""), &[Corner::Lows, Corner::Highs], 4, 1, EAR).unwrap();
    let ear = all.iter().flat_map(|e| &e.at).find(|a| c.joined(a.0, p.volts)).expect("it still shows something");
    assert!((ear.2 - 12.0 / 2.5).abs() < 1e-6, "{ear:?}");
}
