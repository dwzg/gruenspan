//! What happens anyway as a test, on a circuit small enough to know the answers: a diode and a capacitor that carry a load through a gap.
use gruenspan::guest::{Event, Guest, Surroundings};
use gruenspan::lesson::{Ear, Lesson};
use gruenspan::prelude::*;
use gruenspan::sim::Traces;

pins! { pub struct TwoPins { a: Passive "" [1], b: Passive "" [2] } }

macro_rules! part {
    ($name:ident, $prefix:literal, |$deck:ident, $a:ident, $b:ident| $model:expr) => {
        #[derive(Clone)]
        struct $name;
        impl Part for $name {
            type Pins = TwoPins;
            fn prefix(&self) -> &str {
                $prefix
            }
            fn footprint(&self) -> &str {
                "Resistor_SMD:R_0805_2012Metric"
            }
            fn spice(&self) -> Option<&dyn Spice<TwoPins>> {
                Some(self)
            }
        }
        impl Spice<TwoPins> for $name {
            fn spice(&self, p: &TwoPins, $deck: &mut Deck) {
                let ($a, $b) = ($deck.net(p.a), $deck.net(p.b));
                $model
            }
        }
    };
}
part!(Diode, "D", |deck, a, b| {
    let model = deck.model("D(is=1n n=1.8)");
    deck.element('D', format!("{a} {b} {model}"));
});
part!(Store, "C", |deck, a, b| deck.capacitor(&a, &b, farads(100e-6)));
part!(Load, "R", |deck, a, b| deck.resistor(&a, &b, ohms(1e3)));

/// It works from 3 V on. A gap of 10 ms takes a tenth of what the capacitor has.
fn lessons(event: Event, takes: Volts) -> Vec<Lesson> {
    heard(event, takes, false)
}

/// With a second pin at the supply itself, or without.
fn heard(event: Event, takes: Volts, both: bool) -> Vec<Lesson> {
    let mut c = Circuit::new();
    let (diode, store, load) = (c.part("diode", Diode), c.part("store", Store), c.part("load", Load));
    c.join((diode.b, store.a, load.a));
    c.join((store.b, load.b));
    c.ground(load.b);
    let out: Node = load.a.into();
    let seen = move |t: &Traces, from: f64, till: f64| t.of(out).between(from, till).range();
    let guest = Guest::new(&c, diode.a, seconds(5e-3), seconds(5e-3)).always("out", volts(3.0).to(20.0), seen);
    let place = Surroundings {
        name: "a bench".into(),
        rest: volts(10.0),
        behind: ohms(0.1),
        events: vec![event],
        demands: vec![],
        left_out: vec!["all"],
    };
    let of = |name: &str| c.faults("").into_iter().find(|f| f.name(&c) == name).expect("a fault");
    let ears = [Ear { node: out, takes, off: 0.05 }, Ear { node: diode.a.into(), takes, off: 0.05 }];
    let ears = &ears[..if both { 2 } else { 1 }];
    let faults = [of("store open"), of("diode shorted")];
    place.teaches(&guest, &faults, ears, volts(9.3).to(10.7), 5, seconds(1e-3)).unwrap()
}

/// The supply sinks to so many volts for 10 ms.
fn gap() -> Event {
    let wave = |v: f64, _: f64| vec![(1e-4, v), (10e-3, v)];
    Event::passing("a gap", volts(0.0), wave).from(volts(10.0), volts(0.0))
}

#[test]
fn a_small_gap_shows_what_a_large_one_would_kill() {
    for lesson in lessons(gap(), volts(0.0).to(20.0)) {
        assert_eq!((lesson.in_time(), lesson.harms()), (Some("8 V"), Some("2 V")), "{lesson}");
    }
}

/// A pin that takes 1 V sees the same all the time.
#[test]
fn who_cannot_see_it_learns_nothing_until_it_is_too_late() {
    for lesson in lessons(gap(), volts(0.0).to(1.0)) {
        assert_eq!((lesson.in_time(), lesson.harms()), (None, Some("2 V")), "{lesson}");
    }
}

/// A supply that rises and stays there: without its diode the circuit has 0.6 V more, as with a battery that has 0.6 V more. How much it has nobody has said.
#[test]
fn what_looks_like_less_of_the_same_does_not_count() {
    let full = Event::for_good("a full battery", volts(15.0)).from(volts(10.0), volts(15.0));
    let lessons = lessons(full, volts(0.0).to(20.0));
    let at = |fault: &str| &lessons.iter().find(|l| l.fault == fault).expect("asked for").at;
    let shows: Vec<_> = at("diode shorted").iter().filter(|a| a.shows != Some(false) || a.harms).collect();
    assert!(shows.is_empty(), "{shows:?}");
    assert!(at("store open").iter().all(|a| a.shows == Some(false) && !a.harms), "nothing moves, so nobody needs it");
}

/// Neither pin alone reads anything that it does not read on a whole board, but never both at once.
#[test]
fn two_pins_at_once_know_more_than_each_of_them() {
    let full = || Event::for_good("a full battery", volts(15.0)).from(volts(10.0), volts(15.0));
    let shows = |both: bool| {
        let lessons = heard(full(), volts(0.0).to(20.0), both);
        let of = |fault: &str| {
            lessons.iter().find(|l| l.fault == fault).expect("asked for").at.iter().all(|a| a.shows == Some(true))
        };
        (of("diode shorted"), of("store open"))
    };
    assert_eq!((shows(false), shows(true)), ((false, false), (true, false)));
}
