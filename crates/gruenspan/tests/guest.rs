//! Guests, surroundings and versions, on a circuit small enough to know the answers.
use gruenspan::guest::{Asks, Event, Guest, Surroundings};
use gruenspan::harm::{Demand, Spares, Suffers};
use gruenspan::prelude::*;
use gruenspan::sim::{Sim, Traces, Wave, stands};
use gruenspan::version::{Record, Weight};

pins! { pub struct TwoPins { a: Passive "" [1], b: Passive "" [2] } }

/// 1 W for good, 5 A for 8 ms.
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
    fn limits(&self, p: &TwoPins) -> Vec<Limit> {
        vec![Limit::Heat(watts(1.0)), Limit::Surge(p.a, amps(5.0), seconds(8e-3))]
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

struct Half {
    top: f64,
}

struct HalfPorts {
    input: Node,
    half: Node,
    gnd: Node,
}

/// Two resistors, 100 ohm each: with 10 V each has a quarter of a watt, and with 20 V one.
impl Block for Half {
    type Ports = HalfPorts;
    fn build(&self, c: &mut Circuit) -> HalfPorts {
        let (top, bottom) = (c.part("top", Resistor(self.top)), c.part("bottom", Resistor(100.0)));
        c.join((top.b, bottom.a));
        c.ground(bottom.b);
        HalfPorts { input: top.a.into(), half: bottom.a.into(), gnd: bottom.b.into() }
    }
}

fn guest<'a>(c: &'a Circuit, p: &'a HalfPorts, most: f64) -> Guest<'a> {
    let half = p.half;
    let seen = move |t: &Traces, from: f64, till: f64| t.of(half).between(from, till).range();
    Guest::new(c, p.input, seconds(1e-3), seconds(1e-3)).signal(p.half).always("half", volts(3.0).to(most), seen)
}

/// At rest 10 V. It may rise to 15 V for good, and sink to nothing for 2 ms.
fn place() -> Surroundings {
    let sinks = Event::passing("sinks to", volts(0.0), |v, _| vec![(1e-4, v), (2e-3, v)]);
    let events = vec![
        Event::for_good("rises to", volts(15.0)).asks(Asks::ToRecover).from(volts(10.0), volts(30.0)),
        sinks.asks(Asks::ToRecover).from(volts(10.0), volts(0.0)),
    ];
    Surroundings {
        name: "here".into(),
        rest: volts(10.0),
        behind: ohms(0.1),
        events,
        demands: vec![],
        left_out: vec![],
    }
}

#[test]
fn a_place_finds_how_far_a_guest_goes() {
    let mut c = Circuit::new();
    let p = c.block("it", &Half { top: 100.0 });
    let stay = place().receive(&guest(&c, &p, 6.0)).unwrap();
    assert!(stay.lives(), "{stay}");
    let far: Vec<f64> = stay.met.iter().map(|m| m.reach.as_ref().unwrap().holds).collect();
    assert!((far[0] - 20.0).abs() < 0.2 && far[1] == 0.0, "1 W in each at 20 V: {stay}");
}

#[test]
fn whether_it_has_to_work_or_only_to_recover_makes_a_difference() {
    let mut c = Circuit::new();
    let p = c.block("it", &Half { top: 100.0 });
    let sinks = |asks| {
        let event = Event::passing("sinks to", volts(0.0), |v, _| vec![(1e-4, v), (2e-3, v)]);
        let events = vec![event.asks(asks).from(volts(10.0), volts(0.0))];
        Surroundings { events, ..place() }.stands(&guest(&c, &p, 6.0)).unwrap().remove(0)
    };
    assert_eq!(sinks(Asks::ToRecover), None);
    let wrong = sinks(Asks::ToWork).expect("half of nothing is not 3 V");
    assert!(wrong.contains("it.half") || wrong.starts_with("half: 0 to"), "{wrong}");
}

#[test]
fn a_chafed_line_with_a_signal_gets_what_touches_it() {
    let mut c = Circuit::new();
    let p = c.block("it", &Half { top: 100.0 });
    let touch = |v| {
        let event = Event::for_good("touches", volts(v)).to_signals().asks(Asks::ToRecover);
        Surroundings { events: vec![event], ..place() }.stands(&guest(&c, &p, 6.0)).unwrap().remove(0)
    };
    assert_eq!(touch(9.0), None);
    let wrong = touch(16.0).expect("16 V at 100 ohm are 2.6 W");
    assert!(wrong.contains("it.bottom turns into heat"), "{wrong}");
}

/// Three things can be reached: the supply, the middle and ground. Whoever joins two of them does it with each two. A finger of 100 k changes nothing. A coin from the supply to the middle
/// leaves 10 V at 100 ohm, a watt, which is just allowed with nothing before it, and too much of "half". And from the supply to ground it is the battery that suffers: the guest gets next to nothing.
#[test]
fn a_hand_joins_each_two_things_that_it_can_reach() {
    let mut c = Circuit::new();
    let p = c.block("it", &Half { top: 100.0 });
    let holds = |ohm: f64, asks, reached: bool| {
        let guest = guest(&c, &p, 6.0);
        let all = [("the plus", p.input), ("the middle", p.half), ("the minus", p.gnd)];
        let guest = if reached { all.iter().fold(guest, |g, (what, node)| g.reached(what, *node)) } else { guest };
        let event = Event::joins("something touches", ohms(ohm)).from(ohms(1e6), ohms(1e-2)).asks(asks);
        let place = Surroundings { events: vec![event], behind: ohms(1.0), ..place() };
        let stay = place.receive(&guest).unwrap();
        stay.met.into_iter().map(|m| (m.event, m.wrong)).collect::<Vec<_>>()
    };
    let finger = holds(100e3, Asks::ToWork, true);
    let names: Vec<&str> = finger.iter().map(|m| m.0.as_str()).collect();
    assert_eq!(
        names,
        [
            "something touches, the plus and the middle",
            "something touches, the plus and the minus",
            "something touches, the middle and the minus"
        ]
    );
    assert!(finger.iter().all(|m| m.1.is_none()), "{finger:?}");
    let coin = holds(0.01, Asks::ToWork, true);
    assert!(coin.iter().all(|m| m.1.as_ref().is_some_and(|w| w.starts_with("half: "))), "{coin:?}");
    // it is taken away again: 9.8 V at one resistor of 100 ohm are 0.96 W
    let coin = holds(0.01, Asks::ToRecover, true);
    assert!(coin.iter().all(|m| m.1.is_none()), "{coin:?}");
    assert!(holds(0.01, Asks::ToWork, false).is_empty(), "nothing can be reached");
}

/// 200 ohm at 10 V behind 1 ohm: 50 mA. Shorted at the top it is 99 mA, which is 9.8 mW in that ohm, and at both 10 A and 100 W. A coin over plus and minus does the same as both.
#[test]
fn a_place_says_what_it_bears() {
    let mut c = Circuit::new();
    let p = c.block("it", &Half { top: 100.0 });
    let guest = guest(&c, &p, 6.0).reached("the plus", p.input).reached("the minus", p.gnd);
    let suffers = |spares| {
        let demand =
            Demand { name: "the battery".into(), volts: volts(10.0), behind: ohms(1.0), spares, source: "".into() };
        let coin = Event::joins("a coin", ohms(1e-3)).from(ohms(1e6), ohms(1e-3)).asks(Asks::ToRecover);
        let place = Surroundings { events: vec![coin], demands: vec![demand], ..place() };
        place.suffers(&guest, &c.faults("")).unwrap()
    };
    let by = |s: &Suffers| s.by.iter().map(|b| b.1.join(", ")).collect::<Vec<_>>();
    assert_eq!(
        by(&suffers(Spares::Heat(watts(5e-3)))),
        ["it.top shorted", "it.bottom shorted", "a coin, the plus and the minus"]
    );
    let coin = suffers(Spares::Heat(watts(5.0)));
    assert_eq!(by(&coin), ["a coin, the plus and the minus"]);
    assert!((coin.whole[0].1.mid() - 10.0 / 201.0).abs() < 1e-4 && (coin.whole[0].2.mid() - 5f64.sqrt()).abs() < 1e-9);
    assert_eq!(by(&suffers(Spares::Drain(amps(0.04)))), ["nothing broken"]);
    assert_eq!(suffers(Spares::Drain(amps(0.06))).by.len(), 0);
}

/// A half sine of 5 A for 8 ms has 0.1 A2s. In 0.5 ms there may be a quarter of that, the root of a sixteenth: 10 A as a square have twice as
/// much, and 6 A less. For less than 0.1 ms it is no more than for that: 40 A for 1 us are nothing, for 20 us too much.
#[test]
fn a_short_surge_may_be_higher_than_a_long_one() {
    let surge = |volts: f64, long: f64| {
        let mut c = Circuit::new();
        let r = c.part("r", Resistor(1.0));
        c.ground(r.b);
        let sim = Sim::new(&c).metered().drive(r.a, Wave::pulse(0.0, volts, 1e-3, 1e-3 + long, 1e-8));
        let runs = [sim.run(seconds(20e-3), seconds(1e-5)).unwrap()];
        stands(&runs, (19e-3, 20e-3)).ok()
    };
    assert!(surge(6.0, 0.5e-3) && !surge(10.0, 0.5e-3));
    assert!(!surge(5.0, 8e-3), "5 A as a square for as long is more than a half sine");
    assert!(surge(40.0, 1e-6) && !surge(40.0, 20e-6));
}

#[test]
fn a_part_in_somebody_elses_block_can_be_another_one() {
    let mut c = Circuit::new();
    c.instead("it.top", Resistor(300.0));
    c.instead("it.tpo", Resistor(300.0));
    let p = c.block("it", &Half { top: 100.0 });
    let t = Sim::new(&c).drive(p.input, Wave::Steady(10.0)).run(seconds(1e-3), seconds(1e-5)).unwrap();
    assert!((t.of(p.half).max() - 2.5).abs() < 1e-3);
    let said: Vec<_> = c.check().failed().map(|f| f.to_string()).collect();
    assert!(said.iter().any(|s| s.contains("it.tpo") && s.contains("there is none")), "{said:?}");
    assert!(!said.iter().any(|s| s.contains("it.top:") && s.contains("instead")), "{said:?}");
    let _ = p.gnd;
}

fn record(top: f64, most: f64, version: &str) -> Record {
    let mut c = Circuit::new();
    let p = c.block("it", &Half { top });
    Record::of(&guest(&c, &p, most), version, &place()).unwrap()
}

#[test]
fn the_number_says_whether_something_may_break() {
    let old = record(100.0, 6.0, "1.4.2");
    assert_eq!(Record::read(&old.text()).unwrap(), old);
    assert!(old.to(&old).because.is_empty());
    let half = &old.shows["half"];
    assert_eq!(
        (half.on_a_day, half.broken),
        ((5.0, 5.0), (0.0, 9.99)),
        "any fault: nothing, or all of it but for the lead"
    );

    // 3.3 V and not 5 is within what was promised. And 1 W in the upper one, now 200 ohm, is 21.2 V and not 20
    let other = old.to(&record(200.0, 6.0, "1.4.3"));
    assert_eq!(other.weight(), Weight::Minor, "{other}");
    // it promises less
    let loose = record(100.0, 7.0, "1.5.0");
    assert_eq!(old.to(&loose).weight(), Weight::Major);
    let said = loose.follows(&old).unwrap_err();
    assert!(said.contains("2.0.0 at least"), "{said}");
    assert!(Record { version: "2.0.0".into(), ..loose }.follows(&old).is_ok());
    // one that burns with 15 V: 2.0 W in the lower one
    let mut weak = old.clone();
    weak.goes.get_mut("rises to").unwrap().stood = false;
    assert_eq!(old.to(&weak).weight(), Weight::Major);
    assert_eq!(weak.to(&old).weight(), Weight::Minor);
    // less than before, and still more than anybody asks for
    let mut less = old.clone();
    less.goes.get_mut("rises to").unwrap().to = 16.0;
    assert_eq!(old.to(&less).weight(), Weight::Patch);
}

#[test]
fn before_1_0_the_second_number_is_the_one_that_breaks() {
    let next = |w: Weight, v| w.after(v).unwrap();
    assert_eq!(next(Weight::Major, "0.1.4"), "0.2.0");
    assert_eq!(next(Weight::Minor, "0.1.4"), "0.1.5");
    assert_eq!(next(Weight::Major, "0.0.4"), "0.0.5");
    assert_eq!(next(Weight::Major, "1.1.4"), "2.0.0");
    assert_eq!(next(Weight::Minor, "1.1.4"), "1.2.0");
    assert_eq!(next(Weight::Patch, "1.1.4"), "1.1.5");
    assert!(Weight::Patch.after("1.1").is_err());
}

/// Once in a while it joins the middle to ground with 1 ohm for 50 us. That is 2 A at 10 V, and nothing for the resistor of 4 ohm above it. At 300 V it is 60 A, and too much. Without that it stands
/// 300 V for 4 ms. Once a guest that only had to recover did nothing until all was over, and nobody saw what it does to itself.
#[test]
fn it_goes_on_with_what_it_does_while_something_happens() {
    let mut c = Circuit::new();
    let p = c.block("it", &Half { top: 4.0 });
    let half = p.half;
    let lazy = || Guest::new(&c, p.input, seconds(1e-3), seconds(1e-3));
    let busy = lazy().busy(|sim, rounds| {
        let points = rounds
            .iter()
            .flat_map(|at| [(1e-4, 0.0), (1.01e-4, 1.0), (1.5e-4, 1.0), (1.51e-4, 0.0)].map(|x| (at + x.0, x.1)));
        sim.switch(half, p.gnd, ohms(1.0), Wave::Points([(0.0, 0.0)].into_iter().chain(points).collect()))
    });
    let rises = |guest: &Guest, to: f64| {
        let shape = |v, rest| vec![(5e-5, v), (4e-3, v), (4.1e-3, rest)];
        let event = Event::passing("rises to", volts(to), shape).asks(Asks::ToRecover).from(volts(10.0), volts(400.0));
        Surroundings { events: vec![event], ..place() }.stands(guest).unwrap().remove(0)
    };
    assert_eq!(rises(&lazy(), 300.0), None);
    assert_eq!(rises(&busy, 12.0), None);
    let wrong = rises(&busy, 300.0).expect("60 A for 50 us are as much as 6.7 A for 8 ms");
    assert!(wrong.starts_with("it.top takes at a in a surge"), "{wrong}");
}
