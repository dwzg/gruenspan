//! What a part needs around it, what happens without a part, and the game about which ones have to be there.
use gruenspan::Names;
use gruenspan::grow::{Grower, Growth};
use gruenspan::guest::{Event, Guest, Surroundings};
use gruenspan::prelude::*;
use gruenspan::sim::{Sim, Traces, Wave};

pins! { pub struct TwoPins { a: Passive "" [1], b: Passive "" [2] } }

/// A resistor, a capacitor, a coil or a diode.
#[derive(Clone, Copy)]
enum Small {
    R(f64),
    C(f64),
    L(f64),
    D,
}
use Small::*;

impl Part for Small {
    type Pins = TwoPins;
    fn prefix(&self) -> &str {
        "X"
    }
    fn footprint(&self) -> &str {
        "Resistor_SMD:R_0805_2012Metric"
    }
    fn roles(&self, p: &TwoPins) -> Vec<Role> {
        vec![match *self {
            R(x) => Role::Resists(p.a, p.b, ohms(x)),
            C(x) => Role::Decouples(p.a, p.b, farads(x)),
            L(x) => Role::Chokes(p.a, p.b, henries(x)),
            D => Role::Rectifies(p.a, p.b),
        }]
    }
    fn spice(&self) -> Option<&dyn Spice<TwoPins>> {
        Some(self)
    }
}

impl Spice<TwoPins> for Small {
    fn spice(&self, p: &TwoPins, deck: &mut Deck) {
        let (a, b) = (deck.net(p.a), deck.net(p.b));
        match *self {
            R(x) => deck.resistor(&a, &b, ohms(x)),
            C(x) => deck.capacitor(&a, &b, farads(x)),
            _ => unimplemented!("only for what a part needs"),
        };
    }
}

pins! { pub struct ChipPins { supply: Passive "" [1], out: Passive "" [2], mode: Passive "" [3], gnd: Passive "" [4] } }

struct Chip;

impl Part for Chip {
    type Pins = ChipPins;
    fn prefix(&self) -> &str {
        "U"
    }
    fn footprint(&self) -> &str {
        "Package_SO:SOIC-8"
    }
    fn needs(&self, p: &ChipPins) -> Vec<(Need, &'static str)> {
        vec![
            (Need::Decoupled(p.supply, p.gnd, farads(100e-9)), "its sheet"),
            (Need::Choke(p.out, henries(10e-6), p.gnd, farads(1e-6)), "its sheet"),
            (Need::Rectifier(p.gnd, p.out), "its sheet"),
            (Need::Tied(p.mode, p.gnd, ohms(10e3)), "its sheet"),
        ]
    }
}

/// What a chip misses that has these around it.
fn misses(small: f64, coil: f64, behind: f64, backwards: bool, mode: f64, chips: usize) -> Vec<String> {
    let mut c = Circuit::new();
    let (s, l, f) = (c.part("small", C(small)), c.part("coil", L(coil)), c.part("behind", C(behind)));
    let (d, r) = (c.part("diode", D), c.part("mode", R(mode)));
    c.ground(s.b);
    c.join((s.b, f.b, r.b, if backwards { d.b } else { d.a }));
    c.join((l.b, f.a));
    c.join((l.a, if backwards { d.a } else { d.b }));
    for n in 0..chips {
        let u = c.part(&format!("chip{n}"), Chip);
        c.join((u.supply, s.a));
        c.join((u.out, l.a));
        c.join((u.mode, r.a));
        c.join((u.gnd, s.b));
    }
    c.check().failed().map(|f| f.to_string()).filter(|f| f.contains("needs")).collect()
}

#[test]
fn a_part_says_what_it_needs_around_it() {
    assert!(misses(100e-9, 10e-6, 1e-6, false, 10e3, 1).is_empty());
    let one = |all: Vec<String>, what: &str| {
        assert!(all.len() == 1 && all[0].contains(what) && all[0].contains("its sheet"), "{what}: {all:?}")
    };
    one(misses(47e-9, 10e-6, 1e-6, false, 10e3, 1), "100 nF from supply to gnd for itself, and has 47 nF");
    one(misses(100e-9, 4.7e-6, 1e-6, false, 10e3, 1), "a coil of 10 uH");
    one(misses(100e-9, 10e-6, 0.1e-6, false, 10e3, 1), "1 uF behind it");
    one(misses(100e-9, 10e-6, 1e-6, true, 10e3, 1), "a diode from");
    one(misses(100e-9, 10e-6, 1e-6, false, 1e6, 1), "behind 10 kohm at the most");
}

#[test]
fn no_capacitor_counts_for_two() {
    let two = misses(100e-9, 10e-6, 1e-6, false, 10e3, 2);
    assert!(two.iter().any(|f| f.contains("chip1") && f.contains("100 nF")), "{two:?}");
}

/// 1 k and 1 k with a capacitor at the middle, and a resistor that nobody needs.
fn build(uf: f64) -> impl Fn(&mut Circuit) -> TwoPins {
    move |c| {
        let (top, bottom) = (c.part("top", R(1e3)), c.part("bottom", R(1e3)));
        let (bulk, idle) = (c.part("bulk", C(uf * 1e-6)), c.part("idle", R(1e6)));
        c.join((top.b, bottom.a, bulk.a, idle.a));
        c.join((bottom.b, bulk.b, idle.b));
        c.ground(bottom.b);
        TwoPins { a: top.a, b: bottom.a }
    }
}

#[test]
fn without_a_part_the_others_go_on() {
    let half = |change: fn(&mut Circuit)| {
        let mut c = Circuit::new();
        change(&mut c);
        let p = build(1.0)(&mut c);
        // (what lost its neighbour is not lonely, and the input is)
        assert!(c.check().failed().all(|f| f.to_string().contains("top.a")), "{}", c.check());
        let run = Sim::new(&c).drive(p.a, Wave::Steady(10.0)).run(seconds(20e-3), seconds(1e-5)).unwrap();
        run.of(p.b).between(19e-3, 20e-3).mean()
    };
    assert!((half(|_| ()) - 5.0).abs() < 0.01);
    assert!((half(|c| c.leave_out("bottom")) - 10.0).abs() < 0.02);
    assert!((half(|c| c.wire_instead("top")) - 10.0).abs() < 0.01);
}

#[test]
fn a_circuit_with_a_part_left_out_is_no_design() {
    let mut c = Circuit::new();
    c.leave_out("idle");
    build(1.0)(&mut c);
    let wrong = c.design("it", &mut Names::default()).expect_err("only for trial");
    assert!(wrong[0].contains("left out for trial only"), "{wrong:?}");
}

#[test]
fn leaving_out_what_is_not_there_is_a_mistake() {
    let mut c = Circuit::new();
    c.leave_out("bulky");
    build(1.0)(&mut c);
    assert!(c.check().failed().any(|f| f.to_string().contains("bulky")), "{}", c.check());
}

/// 10 V, that may sink to nothing for 2 ms.
fn place() -> Surroundings {
    let sinks = Event::passing("sinks to", volts(0.0), |v, _| vec![(1e-4, v), (2e-3, v)]).from(volts(10.0), volts(0.0));
    Surroundings {
        name: "here".into(),
        rest: volts(10.0),
        behind: ohms(0.1),
        events: vec![sinks],
        demands: vec![],
        left_out: vec![],
    }
}

/// The middle has 5 V and may not go below 3. Once down takes 10 uF to 3.3 V, and twice below 2.5; 22 uF only to 3.4.
fn guest<'a>(c: &'a Circuit, p: &'a TwoPins) -> Guest<'a> {
    let half = p.b;
    let seen = move |t: &Traces, from: f64, till: f64| t.of(half).between(from, till).range();
    Guest::new(c, p.a, seconds(60e-3), seconds(1e-3)).always("half", volts(3.0).to(6.0), seen)
}

fn gone(g: &Growth) -> Vec<String> {
    g.gone.iter().map(|(path, what)| format!("{path}: {what}")).collect()
}

#[test]
fn what_nobody_needs_goes_and_only_the_enemy_sees_what_two_things_in_a_row_do() {
    let world = place();
    let game = || Grower::new(&world, build(22.0), guest).offer("bulk", "10 uF", |c| c.instead("bulk", C(10e-6)));
    let alone = game().alone().grow(1).unwrap();
    assert_eq!(gone(&alone), ["bulk: 10 uF", "idle: nothing"], "{alone}");
    let lost = game().judge(&alone, 7, 60, false).unwrap().lost;
    assert!(lost.iter().any(|l| l.contains("later sinks to")), "{lost:?}");

    let grown = game().grow(4).unwrap();
    assert_eq!(gone(&grown), ["idle: nothing"], "{grown}");
    let why = |path: &str| grown.stays.iter().find(|s| s.0 == path).unwrap().1.clone();
    assert!(why("top").contains("half") && why("bulk").contains("half"), "{grown}");
    assert!(game().judge(&grown, 7, 60, false).unwrap().lost.is_empty());
    assert_eq!(gone(&game().keep("idle", "it is mine").alone().grow(1).unwrap()), ["bulk: 10 uF"]);
}

/// 10 uF are too few for two in a row. That is a question about this circuit, and nothing against a smaller one.
#[test]
fn what_the_first_one_does_not_stand_counts_against_nobody() {
    let world = place();
    let grown = Grower::new(&world, build(10.0), guest).grow(3).unwrap();
    assert_eq!(gone(&grown), ["idle: nothing"], "{grown}");
    assert!(grown.weak.iter().any(|w| w.contains("later sinks to")), "{:?}", grown.weak);
}
