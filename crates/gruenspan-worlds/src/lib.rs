//! Places a device may live in, that know of no device: a car, a truck, a child's hand.
//!
//! The levels of the first two are those that ISO 16750-2 and ISO 7637-2 name. We have not read the standards themselves, which cost money, but what others say
//! of them: each event names where. How well a device has to come through is for the maker of the car and the maker of the device to
//! agree on. What stands here is our choice: it goes on working wherever a driver would notice, and else it recovers.
//!
//! What goes on for a minute or an hour is played until nothing moves any more, and counts as going on for good.
use gruenspan::guest::Asks::ToRecover;
use gruenspan::guest::{Event, Surroundings};
use gruenspan::harm::{Demand, Spares};
use gruenspan::{Volts, amps, ohms, seconds, volts, watts};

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

/// Energizer's handbooks and sheets for AA cells.
macro_rules! cells {
    ($at:literal) => {
        concat!("Energizer, ", $at)
    };
}
/// IEC 62115 of 2003 as India has printed it, IS 15644:2006. Later editions differ, and we have not read them.
macro_rules! toys {
    ($at:literal) => {
        concat!("IEC 62115:2003 as IS 15644:2006, ", $at)
    };
}

/// A small child's hand, with a toy in it that has so many alkaline AA cells in a row. The first place here that is no vehicle.
///
/// Of twenty things that others have listed for such a hand these are the few that are electrical. What the list names most often is not what happens to the toy but what the toy does to the hand: it gets hot.
/// No place here asks that of its guest.
pub fn childs_hand(cells: u32) -> Surroundings {
    let n = f64::from(cells);
    let rest = volts(1.5 * n);
    let all = |each: f64| volts(each * n);
    let stays = |name: &str, volts: Volts, ohm: f64| Event::for_good(name, volts).behind(ohm);
    let touches = |name: &str, ohm: f64| Event::joins(name, ohms(ohm)).asks(ToRecover).from(ohms(1e7), ohms(1e-3));
    // the old ones come out first. Nobody turns them round while they touch
    let put_in = |name: &str, volts: Volts| {
        let shape = |v, _| vec![(1e-3, 0.0), (0.3, 0.0), (0.301, v), (0.8, v), (0.801, 0.0), (1.1, 0.0)];
        Event::passing(name, volts, shape).asks(ToRecover)
    };
    let (zero, twice) = (volts(0.0), all(3.0));
    let events = vec![
        stays("an ordinary day", rest, 0.225 * n).from(rest, rest),
        stays("the cells are fresh", all(1.6), 0.15 * n)
            .from(rest, twice)
            .source(cells!("E91: 150 to 300 milliohm fresh; Alkaline Handbook: 1.6 V in its example")),
        stays("the cells are lithium cells", all(1.83), 0.15 * n)
            .from(rest, twice)
            .source(cells!("L91 and L92 handbook: up to 1.83 V fresh")),
        // (1.1 V at 10 ohm, so that is what 1.17 V behind 0.63 ohm give)
        stays("a fifth is left in the cells", all(1.17), 0.63 * n)
            .from(rest, zero)
            .source(cells!("Alkaline Handbook: about 20 % left at 1.1 V under load; figure 10, by eye: 0.63 ohm")),
        stays("one empty cell among fresh ones", volts(1.6 * (n - 1.0) + 0.85), 0.15 * (n - 1.0) + 0.63)
            .from(rest, zero)
            .source(cells!("Alkaline Handbook: do not mix; figure 10, by eye: 0.85 V and 0.63 ohm")),
        put_in("one cell is the wrong way round", volts(1.6 * (n - 2.0)))
            .behind(0.15 * n)
            .from(rest, all(-1.6))
            .source(toys!("14.9 names reversed cells")),
        put_in("all cells are the wrong way round", all(-1.6))
            .behind(0.15 * n)
            .from(zero, all(-6.4))
            .source(toys!("5.13: battery toys are also tested with the polarity reversed")),
        Event::passing("it falls, and the cells jump off their contacts for", seconds(0.2), |long, _| {
            vec![(1e-5, 0.0), (1e-5 + long, 0.0)]
        })
        .asks(ToRecover)
        .from(seconds(1e-4), seconds(0.4))
        .source("CPSC, toy test manual, table 2: falls from 0.9 to 1.4 m. It names no time: 0.2 s as in a car"),
        // (that something is felt that is there is no fault: it only has to stand it)
        touches("a wet finger", 7.1e3)
            .source("Turner, NASA literature review (1973): two fingers in salt water for 15 minutes and more"),
        touches("a mouth", 170.0).source(
            "saliva has 5.9 mS/cm (PMC8946539): 170 ohm for 1 cm2 at 1 cm. Our estimate, nobody has measured it",
        ),
        touches("salt water", 60.0)
            .source(toys!("11.1: 15 minutes in water with 1 % salt, about 17 mS/cm. Our estimate for 1 cm2 at 1 cm")),
        touches("a pin or a coin", 0.01).source(toys!("9.4: a steel pin of 0.5 mm, a rod of 1 mm")),
    ];
    // A cell may get 45 K warmer. In Energizer's figure of a lithium cell that is shorted it comes to rest at 1.1 A and 53 K, so at some 27 K for each watt. In a box with two others it will be more
    let demands = vec![
        Demand {
            name: "the cells get hot".into(),
            volts: all(1.6),
            behind: ohms(0.15 * n),
            spares: Spares::Heat(watts(1.7 * n)),
            source: toys!("9.8 and 9.9; L91 and L92 handbook, figure 16").into(),
        },
        // (how much is too much is our choice: a tenth of a milliampere takes two months to empty what is left)
        Demand {
            name: "the cells are empty, and it goes on".into(),
            volts: all(0.8),
            behind: ohms(0.63 * n),
            spares: Spares::Drain(amps(1e-4)),
            source: cells!("Alkaline Handbook: 0.8 V for each cell at least, or it gasses").into(),
        },
    ];
    let left_out = vec![
        "how hot the toy itself gets: that lies with its case. Of its cells it is in the demands",
        "that a cell leaks or bursts as it is mixed with others, or charged",
        "electrostatic discharge: tracks have neither inductance nor length here",
        "falls, pulling, twisting, biting, small parts that come off, sharp wires, noise",
        "water inside, where nobody knows what it joins",
        "a child that holds on to what moves: a motor is the toy's own",
        "more cells than there is room for (IEC 62115, 9.7), and cells of a kind with another voltage",
    ];
    Surroundings {
        name: "a child's hand, as far as it is electrical".into(),
        rest,
        behind: ohms(0.225 * n),
        events,
        demands,
        left_out,
    }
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
    Surroundings { name: l.name.into(), rest, behind: ohms(0.1), events, demands: vec![], left_out }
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
    for place in [car_12v(), truck_24v(), childs_hand(3)] {
        assert!(!place.left_out.is_empty(), "{} claims to be complete", place.name);
        assert!(
            place.demands.iter().all(|d| !d.source.is_empty()),
            "{} asks for something, and nobody said so",
            place.name
        );
        for e in place.events.iter().filter(|e| e.name != "an ordinary day") {
            assert!(!e.source.is_empty(), "{}: {} has no source", place.name, e.name);
            let (least, most) = (e.calm.min(e.wild), e.calm.max(e.wild));
            assert!((least..=most).contains(&e.asked), "{}: {} is asked beyond its scale", place.name, e.name);
        }
    }
}
