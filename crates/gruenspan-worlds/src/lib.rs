//! Places a device may live in, that know of no device.
//!
//! The levels are those that ISO 16750-2 and ISO 7637-2 name. We have not read the standards themselves, which cost money, but what others say
//! of them: each event names where. How well a device has to come through is for the maker of the car and the maker of the device to
//! agree on. What stands here is our choice: it goes on working wherever a driver would notice, and else it recovers.
//!
//! What goes on for a minute or an hour is played until nothing moves any more, and counts as going on for good.
use gruenspan::guest::Asks::ToRecover;
use gruenspan::guest::{Event, Surroundings};
use gruenspan::{ohms, seconds, volts};

/// T. Hegarty (Texas Instruments), "The Engineer's Guide To EMI In DC-DC Converters (Part 19)", How2Power Today, May 2022.
macro_rules! h2p {
    ($at:literal) => {
        concat!("TI in How2Power Today, May 2022, ", $at)
    };
}

/// What differs from one voltage to another.
struct Levels {
    name: &'static str,
    rest: f64,
    lowest: f64,
    highest: f64,
    /// The alternator's regulator is broken.
    fault: f64,
    dip: f64,
    /// The lowest while the engine is started, and what it comes back to while the starter turns.
    warm: (f64, f64),
    cold: (f64, f64),
    /// (volts, ohm, seconds)
    dump: (f64, f64, f64),
    reversed: f64,
    /// (volts, ohm, seconds)
    cut: (f64, f64, f64),
}

/// A car with 12 V.
pub fn car_12v() -> Surroundings {
    let car = on_wheels(Levels {
        name: "a car with 12 V",
        rest: 14.0,
        lowest: 6.0,
        highest: 16.0,
        fault: 18.0,
        dip: 4.5,
        warm: (8.0, 9.5),
        cold: (3.0, 5.0),
        dump: (35.0, 0.5, 0.4),
        reversed: -14.0,
        cut: (-150.0, 10.0, 2e-3),
    });
    let help = Event::for_good("somebody helps with a truck's battery", volts(24.0)).asks(ToRecover);
    car.with(help.from(volts(14.0), volts(48.0)).source(h2p!("table 2: ISO 16750-2, 4.3.1.2")))
}

/// A truck with 24 V.
pub fn truck_24v() -> Surroundings {
    on_wheels(Levels {
        name: "a truck with 24 V",
        rest: 28.0,
        lowest: 10.0,
        highest: 32.0,
        fault: 36.0,
        dip: 9.0,
        warm: (10.0, 20.0),
        cold: (6.0, 10.0),
        dump: (58.0, 1.5, 0.35),
        reversed: -28.0,
        cut: (-600.0, 50.0, 1e-3),
    })
}

fn on_wheels(l: Levels) -> Surroundings {
    let (rest, zero) = (volts(l.rest), volts(0.0));
    let up = volts(2.0 * l.fault);
    let start = |name: &str, (deep, then): (f64, f64)| {
        // it falls within 5 ms, stays for 15, and comes back to what the starter leaves. That lasts a second and more: here 0.3 s
        Event::passing(name, volts(deep), move |v, rest| {
            let then = (v + then - deep).min(rest);
            vec![(5e-3, v), (20e-3, v), (70e-3, then), (0.37, then), (0.47, rest)]
        })
        .from(rest, zero)
        .source(h2p!("table 3: ISO 16750-2, 4.6.3"))
    };
    let (dump, through, long) = l.dump;
    let (cut, cut_ohms, cut_long) = l.cut;
    let events = vec![
        Event::for_good("an ordinary day", rest).from(rest, rest),
        Event::for_good("the battery is low", volts(l.lowest))
            .from(rest, zero)
            .source(h2p!("table 2: ISO 16750-2, 4.2")),
        Event::for_good("the battery is full", volts(l.highest))
            .from(rest, up)
            .source(h2p!("table 2: ISO 16750-2, 4.2")),
        Event::for_good("the alternator's regulator is broken", volts(l.fault))
            .asks(ToRecover)
            .from(rest, up)
            .source(h2p!("table 2: ISO 16750-2, 4.3")),
        Event::passing("a fuse blows somewhere else", volts(l.dip), |v, _| vec![(1e-3, v), (0.1, v)])
            .asks(ToRecover)
            .from(rest, zero)
            .source(h2p!("table 2: ISO 16750-2, 4.6.1")),
        start("the engine starts, warm", l.warm),
        start("the engine starts, ice-cold", l.cold).asks(ToRecover),
        Event::passing("the battery comes off while it is charged", volts(dump), move |v, _| {
            vec![(10e-3, v), (10e-3 + long, v), (20e-3 + long, l.rest)]
        })
        .asks(ToRecover)
        .behind(through)
        .from(rest, volts(2.0 * dump))
        .source(h2p!("figure 5b: ISO 16750-2, 4.6.4, test B. The alternator limits it")),
        Event::passing("the battery is the wrong way round", volts(l.reversed), |v, _| {
            vec![(1e-3, v), (0.1, v), (0.101, 0.0)]
        })
        .asks(ToRecover)
        .from(zero, volts(4.0 * l.reversed))
        .source(h2p!("table 2: ISO 16750-2, 4.7.2.3")),
        Event::passing("a loose contact, for", seconds(0.2), |long, _| vec![(1e-5, 0.0), (1e-5 + long, 0.0)])
            .asks(ToRecover)
            .from(seconds(1e-4), seconds(0.4))
            .source(h2p!("table 2: ISO 16750-2, 4.9. It names no time: 0.2 s empties everything")),
        Event::passing("the supply is cut off beside a motor", volts(cut), move |v, _| pulse(0.0, v, cut_long))
            .asks(ToRecover)
            .behind(cut_ohms)
            .from(zero, volts(3.0 * cut))
            .source(h2p!("table 4 and figure 6: ISO 7637-2, pulse 1")),
        Event::passing("somebody beside it is switched off", volts(112.0), |v, rest| pulse(rest, v, 50e-6))
            .behind(2.0)
            .from(zero, volts(336.0))
            .source(h2p!("table 4 and figure 7a: ISO 7637-2, pulse 2a")),
        Event::for_good("a signal's line is chafed and touches the battery's", volts(l.highest))
            .to_signals()
            .asks(ToRecover)
            .from(zero, up)
            .source(h2p!("table 2: ISO 16750-2, 4.10")),
        Event::for_good("a signal's line is chafed and touches ground", zero)
            .to_signals()
            .asks(ToRecover)
            .from(zero, zero)
            .source(h2p!("table 2: ISO 16750-2, 4.10")),
    ];
    let left_out = vec![
        "bursts of nanoseconds (ISO 7637-2, pulses 3a and 3b), electrostatic discharge and radio: tracks have neither inductance nor length here",
        "a load dump that no alternator limits (ISO 16750-2, test A)",
        "ripple on the supply, and a supply that sinks over minutes (ISO 16750-2, 4.4 and 4.5)",
        "heat, cold, water and shaking",
    ];
    Surroundings { name: l.name.into(), rest, behind: ohms(0.1), events, left_out }
}

/// Up within a microsecond, and down again: after `long` a tenth is left.
fn pulse(from: f64, by: f64, long: f64) -> Vec<(f64, f64)> {
    let fall = (0..=12).map(|i| {
        let share = f64::from(i) / 8.0;
        (1.1e-5 + share * long, from + by * 0.1f64.powf(share))
    });
    [(1e-5, from)].into_iter().chain(fall).chain([(1.2e-5 + 1.6 * long, from)]).collect()
}

#[test]
fn every_event_says_where_it_is_from_and_lies_on_its_own_scale() {
    for place in [car_12v(), truck_24v()] {
        assert!(!place.left_out.is_empty(), "{} claims to be complete", place.name);
        for e in place.events.iter().filter(|e| e.name != "an ordinary day") {
            assert!(!e.source.is_empty(), "{}: {} has no source", place.name, e.name);
            let (least, most) = (e.calm.min(e.wild), e.calm.max(e.wild));
            assert!((least..=most).contains(&e.asked), "{}: {} is asked beyond its scale", place.name, e.name);
        }
    }
}
