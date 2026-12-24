//! Which parts are there to tell of others.
use gruenspan::know::{Chip, Insider};
use gruenspan::prelude::*;
use gruenspan::scene::Scene;
use gruenspan::sim::{Sim, Wave};
use gruenspan::witness::{Court, Verdict};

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

pins! { pub struct ChipPins { supply: PowerIn "" [1], gnd: PowerIn "" [2], asked: Bidirectional "" [3], other: Bidirectional "" [4] } }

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

struct Ports {
    chip: ChipPins,
    supply: Node,
    line: Node,
}

/// The chip asks one divider whether a line has its 12 V. With `twin` a second one hangs beside it. A resistor of 1 M across the line does nothing.
fn build(c: &mut Circuit, twin: bool) -> Ports {
    let chip = c.part("chip", Controller);
    let (supply, line) = (c.node("supply"), c.node("line"));
    c.join((supply, chip.supply));
    c.ground(chip.gnd);
    for (name, pin) in [("asked", Some(chip.asked)), ("twin", twin.then_some(chip.other))] {
        let Some(pin) = pin else { continue };
        let high = c.part(&format!("{name}_high"), Resistor(1e6));
        let low = c.part(&format!("{name}_low"), Resistor(100e3));
        c.join((line, high.a));
        c.join((pin, high.b, low.a));
        c.join((chip.gnd, low.b));
    }
    let idle = c.part("idle", Resistor(1e6));
    c.join((line, idle.a));
    c.join((chip.gnd, idle.b));
    if !twin {
        c.open([chip.other]);
    }
    Ports { chip: *chip, supply, line }
}

fn bench<'a>(c: &'a Circuit, p: &Ports, live: f64) -> Sim<'a> {
    Sim::new(c).drive(p.supply, Wave::Steady(3.3)).drive_behind(p.line, Wave::Steady(live), ohms(1e3))
}

fn scenes<'a>(c: &'a Circuit, p: &'a Ports) -> Vec<Scene<'a>> {
    let scene = |name: &str, live: f64, allowed: Volts| {
        Scene::new(name, bench(c, p, live), seconds(1e-3), seconds(1e-5), (5e-4, 1e-3)).expect(
            "it knows whether the line is live",
            allowed,
            |t| t.of(p.chip.asked).between(5e-4, 1e-3).range(),
        )
    };
    vec![scene("live", 12.0, volts(0.7).to(1.3)), scene("dead", 0.0, volts(-0.1).to(0.3))]
}

fn insider<'a>(c: &'a Circuit, p: &'a Ports) -> Insider<'a> {
    let chip =
        Chip { supply: p.chip.supply, pulls: ohms(45e3), drives: ohms(30.0), high: 0.75, low: 0.25, samples: 1e-6 };
    let (supply, gnd) = (p.chip.supply, p.chip.gnd);
    let (range, error) = (volts(0.0).to(3.3), volts(-0.03).to(0.03));
    Insider::new(c, chip, 1e-4, move |t, from, till| t.across(supply, gnd).between(from, till).min() > 3.0)
        .analog("asked", p.chip.asked, range, error, 1e-5)
        .analog("other", p.chip.other, range, error, 1e-5)
        .situation("live", vec![bench(c, p, 12.0)])
        .situation("dead", vec![bench(c, p, 0.0)])
}

/// Alone, a divider with a broken resistor looks like a line that is dead. Two have to agree.
#[test]
fn two_that_have_to_agree_are_witnesses_of_each_other() {
    let court = Court::new(|c| build(c, true), scenes, insider);
    let whole = court.whole().unwrap();
    // both of them say that it is dead: that is one more thing that two of a kind cannot tell
    assert_eq!(whole.harmful["idle shorted"], 1.0);
    // and while it is dead, nobody can tell that a divider has lost it
    assert_eq!(whole.harmful["asked_high open"], 0.5);
    assert_eq!(whole.harmful.len(), 2, "{whole:?}");
    let twin = court.hear(&whole, "twin_high").unwrap();
    assert_eq!(twin.verdict, Verdict::Witness, "{twin}");
    assert!(twin.shows.contains(&("asked_high open".into(), 0.5)), "{twin}");
    assert!(matches!(court.hear(&whole, "asked_high").unwrap().verdict, Verdict::Works(_)));
    assert!(court.hear(&whole, "nothing_like_it").is_err());
    // no scene misses the chip: they look at its pins only
    assert_eq!(court.hear(&whole, "chip").unwrap().verdict, Verdict::Works("nobody is left to look".into()));
}

/// With nobody to watch, a part that does nothing is one more that can break the others.
#[test]
fn a_part_that_only_brings_faults_is_a_burden() {
    let court = Court::new(|c| build(c, false), scenes, insider);
    let whole = court.whole().unwrap();
    assert!(whole.harmful["asked_high open"] == 1.0, "{whole:?}");
    let idle = court.hear(&whole, "idle").unwrap();
    // shorted it makes the line look dead, and no divider can tell
    assert_eq!(idle.verdict, Verdict::Burden, "{idle}");
    assert_eq!(idle.brings, [("idle shorted".into(), 1.0)]);
}
