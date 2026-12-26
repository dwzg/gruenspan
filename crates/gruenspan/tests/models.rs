//! Models that somebody else has written.
use gruenspan::models::Models;
use gruenspan::prelude::*;
use gruenspan::sim::{Sim, Wave, stands};

pins! { pub struct Two { a: Passive "" [1], b: Passive "" [2], nc: Passive "" [3] } }

/// 100 ohm that stand anything, by our own word.
struct Hundred;
impl Part for Hundred {
    type Pins = Two;
    fn prefix(&self) -> &str {
        "R"
    }
    fn footprint(&self) -> &str {
        "lib:R"
    }
    fn value(&self) -> String {
        "100".into()
    }
    fn limits(&self, _: &Two) -> Vec<Limit> {
        vec![Limit::Heat(watts(1e6))]
    }
    fn spice(&self) -> Option<&dyn Spice<Two>> {
        Some(self)
    }
}
impl Spice<Two> for Hundred {
    fn spice(&self, p: &Two, deck: &mut Deck) {
        deck.resistor(&deck.net(p.a), &deck.net(p.b), ohms(100.0));
    }
}

const OTHER: &str = "* by somebody else
*! plays Hundred 100
*! pick r 200 400 | page 1
*! heat 0.2 | page 2
*! rating a b -5 5
*! peak a - 0.02
.subckt hundred a b nc
.param half={r/2}
R1 a middle
+ {half}
R2 middle b {half} ; the other half
.ends
";

/// 10 V over it: what flows, and what is too much.
fn play(models: &Models, corner: Corner) -> (f64, Vec<String>, usize) {
    let mut c = Circuit::new();
    let x = c.block("in_a_block", &InABlock);
    c.ground(x.b);
    let who = c.play_with(models).unwrap();
    let t = Sim::new(&c).at(corner).metered().drive(x.a, Wave::Steady(10.0));
    let t = t.run(seconds(1e-3), seconds(1e-5)).unwrap();
    let report = stands(std::slice::from_ref(&t), (0.0, 1e-3));
    (t.current(x.a).mean(), report.failed().map(|c| c.text.clone()).collect(), who.len())
}

struct InABlock;
impl Block for InABlock {
    type Ports = Placed<Hundred>;
    fn build(&self, c: &mut Circuit) -> Placed<Hundred> {
        c.part("x", Hundred)
    }
}

#[test]
fn another_model_plays_the_part_and_says_what_it_stands() {
    let (own, wrong, who) = play(&Models::default(), Corner::Middle);
    assert!((own - 0.1).abs() < 1e-6 && wrong.is_empty() && who == 0, "{own} {wrong:?}");
    let other = Models::default().with("other", OTHER).unwrap();
    for (corner, ohms) in [(Corner::Middle, 300.0), (Corner::Lows, 200.0), (Corner::Highs, 400.0)] {
        let (flows, wrong, who) = play(&other, corner);
        assert!((flows - 10.0 / ohms).abs() < 1e-6 && who == 1, "{flows}");
        // 10 V, and 33 mA in the middle
        assert!(wrong.iter().any(|w| w.starts_with("sees from a to b: ")), "{wrong:?}");
        assert!(wrong.iter().any(|w| w.starts_with("takes at a at any moment: ")), "{wrong:?}");
        assert_eq!(wrong.iter().any(|w| w.contains("heat")), ohms < 500.0 && 100.0 / ohms > 0.2, "{wrong:?}");
    }
    assert_eq!(play(&other.only(&[]), Corner::Middle).2, 0);
}

#[test]
fn what_nobody_understands_is_no_model() {
    let wrong = |from: &str, to: &str| {
        let models = Models::default().with("other", &OTHER.replace(from, to))?;
        let mut c = Circuit::new();
        c.part("x", Hundred);
        c.play_with(&models)
    };
    assert_eq!(wrong("x", "x").unwrap(), ["x"]);
    for (from, to) in [
        ("*! plays Hundred 100", "* nobody"),
        ("pick r 200 400", "pick r 400 200"),
        ("pick r 200 400", "pick r 200 4k"),
        ("rating a b", "rating a c"),
        ("heat 0.2", "heat 0.2 3"),
        ("heat 0.2", "warmth 0.2"),
        (".subckt hundred a b nc", ".subckt hundred a b c"),
        (".ends", ""),
    ] {
        assert!(wrong(from, to).is_err(), "{to}");
    }
}

/// A pin that it does not use is none that has been tried.
#[test]
fn a_break_at_a_pin_that_the_model_does_not_know_is_told() {
    let mut c = Circuit::new();
    let x = c.part("x", Hundred);
    c.ground(x.b);
    c.play_with(&Models::default().with("other", OTHER).unwrap()).unwrap();
    let scene = gruenspan::scene::Scene::new(
        "on",
        Sim::new(&c).drive(x.a, Wave::Steady(1.0)),
        seconds(1e-3),
        seconds(1e-5),
        (0.0, 1e-3),
    );
    let told = gruenspan::fault::sabotage(&c, &[scene], &c.faults("")).unwrap();
    let of = |name: &str| told.cases.iter().find(|c| c.faults[0] == name).unwrap().noticed();
    assert_eq!((of("x.nc open"), of("x.b open")), (None, Some(false)));
}

pins! { pub struct Three { a: Passive "" [1], gnd: Passive "" [2] } }
struct Grounded;
impl Part for Grounded {
    type Pins = Three;
    fn prefix(&self) -> &str {
        "R"
    }
    fn footprint(&self) -> &str {
        "lib:R"
    }
}

/// To ngspice a node of that name is node 0, wherever it stands.
#[test]
fn a_ground_pin_that_is_cut_off_is_no_ground() {
    let text = "*! plays Grounded\n.subckt x a gnd\nR1 a gnd 1k\n.param three=3m two=2m\nB1 a GND I=v(a,gnd)*{three-two}\n.ends";
    let mut c = Circuit::new();
    let x = c.part("x", Grounded);
    let y = c.part("y", Hundred);
    c.join([x.gnd, y.a]);
    c.ground(y.b);
    c.play_with(&Models::default().with("x", text).unwrap()).unwrap();
    let t = Sim::new(&c).drive(x.a, Wave::Steady(6.0)).run(seconds(1e-3), seconds(1e-5)).unwrap();
    // 500 ohm in it, and 100 ohm below its ground
    assert!((t.of(x.gnd).mean() - 1.0).abs() < 1e-3, "{}", t.of(x.gnd).mean());
}

/// A node inside a model may have any name, also one that the simulation gives to a net.
#[test]
fn an_inner_node_is_no_net() {
    let text = "*! plays Hundred 100\n.subckt x a b nc\nR1 a n7 40\nR2 n7 b 60\n.ends";
    let mut c = Circuit::new();
    let x = c.part("x", Hundred);
    c.ground(x.b);
    c.play_with(&Models::default().with("x", text).unwrap()).unwrap();
    let sim = Sim::new(&c).drive_behind(x.a, Wave::Steady(2.0), ohms(100.0));
    let t = sim.run(seconds(1e-3), seconds(1e-5)).unwrap();
    assert!((t.of(x.a).mean() - 1.0).abs() < 1e-3, "{}", t.of(x.a).mean());
}
