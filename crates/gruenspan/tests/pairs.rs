//! Two faults at once, on a circuit small enough to know the answers.
use gruenspan::pairs::pairs;
use gruenspan::prelude::*;
use gruenspan::scene::Scene;
use gruenspan::sim::{Sim, Wave};

pins! { pub struct TwoPins { a: Passive "" [1], b: Passive "" [2] } }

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
    fn spice(&self) -> Option<&dyn Spice<TwoPins>> {
        Some(self)
    }
}

impl Spice<TwoPins> for Resistor {
    fn spice(&self, p: &TwoPins, deck: &mut Deck) {
        deck.resistor(&deck.net(p.a), &deck.net(p.b), ohms(self.0));
    }
}

/// 10 V come through two resistors side by side, 100 ohm each, and feed two others, 1 k each: 9.1 V. Allowed are 5 to 9.8.
/// Without one of the first there are 8.3 V, without both nothing. Without one of the others there are 9.5 V, and without both 10.
#[test]
fn two_that_stand_in_for_each_other_and_two_that_add_up() {
    let mut c = Circuit::new();
    let [one, two] = ["one", "two"].map(|name| c.part(name, Resistor(100.0)));
    let [left, right] = ["left", "right"].map(|name| c.part(name, Resistor(1e3)));
    let supply = c.node("supply");
    c.join((supply, one.a, two.a));
    let out = c.node("out");
    c.join((out, one.b, two.b, left.a, right.a));
    c.join((left.b, right.b));
    c.ground(left.b);
    let sim = Sim::new(&c).drive_behind(supply, Wave::Steady(10.0), ohms(1e-3));
    let scene = Scene::new("day", sim, seconds(1e-3), seconds(1e-5), (0.5e-3, 1e-3));
    let scene = scene.expect("out", volts(5.0).to(9.8), move |t| t.of(out).between(0.5e-3, 1e-3).range());
    let found = pairs(&c, &[scene], &c.faults("")).unwrap();
    assert_eq!((found.harmless.len(), found.all.len()), (4, 6), "who shorts one of them is noticed alone");
    let deadly: Vec<_> = found.deadly().map(|p| (p.faults.map(|f| f.name(&c)).join(", "), p.foretold)).collect();
    assert_eq!(deadly, [("one open, two open".into(), false), ("left open, right open".into(), true)]);
}
