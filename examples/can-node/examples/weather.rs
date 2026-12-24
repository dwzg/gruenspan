//! Six of can-node's bad faults are guards: the diodes at the bus, the stopper for surges, the large capacitor, the diode against a battery the wrong way round. Nobody misses them until the day they are
//! needed, and the node has nothing strong enough to try them. But the car has. Its battery sinks at each start of the engine, and coils are switched off beside it all day.
//!
//! So first gruenspan plays everything that a car does, from harmless to as bad as it may get, with each of the faults that do harm and go unnoticed ([`gruenspan::lesson`]). Does one of them show at
//! the pins that measure, before it does harm? The chip knows neither how bad it was nor what the battery had before (12 to 14.8 V), and its radio is off: 28 mA (ESP32-C3-WROOM-02, page 22, table
//! 6-5: 23 to 28 with all clocks) and 10 for the flash.
//!
//! Written down before the first run. The idea is dead if one of these is so:
//! - none of the six shows before it does harm, or only by something that is a surge itself, above 27 V;
//! - for what shows, there is no rule that fits into the firmware and tells it on boards and in weather that it has not been made with: at three starts of four, or for the stopper at three surges of
//!   four within the window between showing and harm;
//! - that rule calls one of 300 whole boards broken, in a car that also has bad days;
//! - what it calls broken is not among the parts that it names.
//!
//! Our guess: the diode at the input and the large capacitor show at every warm start of the engine, as the node's supply then sinks with the battery and not later. The stopper shows by a coil that is
//! switched off: what gets through stays on the large capacitor for a while, and the node can see how long. The window is narrow, from some 60 V to 100. The diodes at the bus never show. That would
//! be three of six, and 9.1 bad ones instead of 12.1. And of the others that do harm unnoticed none shows.
//!
//! **The first run** said that our guess is wrong: a start of the engine shows neither, but for the diode in the worst cold, and the stopper never shows. But it also did not do what the rule says. It held each pin by itself against all
//! that it may read on a whole board, and forgot that the ignition's line and the supply behind the diode belong together. Now all pins at once have to look like one strength and one battery, and
//! where a whole board fails that the tool says nothing. Two events are new, as the car in `gruenspan-worlds` never needs the stopper, and has no gap between 0.1 ms and 25: the surge that can-node's own
//! scene has, and a short gap. And the pin at the supply is read with its coarse range as well, as the fine one ends at 20 V.
//!
//! **What came of it**, on 2026-12-24, in 17 steps (with nine it was the same, but nobody saw where the steps were too large to tell): a warm start of the engine shows neither the diode nor the capacitor, and an
//! ice-cold one only from 3.65 V on. What does show them is a supply that falls within a millisecond, as when a fuse blows somewhere else, or surges. That happens once in a car's life. So the idea is dead by the second
//! rule. The stopper shows in a surge from 40 V on, and from 67 V on it is too late: a window, as we thought, but a car whose alternator limits its own surges never gets there. The diodes at the bus never show.
//! What to do instead: `twice.rs`. This here plays the node as it was before that.
//!
//! `cargo run --release -p can-node --example weather` (eight minutes. With `-- "a fuse"` only the events that are called so, with `-- all` also the faults that are no guards)
use can_node::scenes::guest_that_takes;
use can_node::{CanNode, circuit};
use gruenspan::guest::Asks::ToRecover;
use gruenspan::guest::Event;
use gruenspan::lesson::{Ear, Look};
use gruenspan::{seconds, volts};
use gruenspan_parts::Esp32C3;
use gruenspan_worlds::car_12v;

/// What does harm and goes unnoticed: see `neighbours.rs`, the seventh way.
const BAD: &str = "bus.guard.gnd open, bus.guard.one open, bus.guard.two open, input.bulk open, input.reverse shorted, input.surge open, \
    bus.ic.canl open, ear.divider.high open, ear.divider.low open, mcu.ic.v33 to en, mcu.pull_en shorted, mcu.wait open, \
    plug.gnd to ignition, plug.ignition open, plug.ignition to high";

fn main() -> Result<(), String> {
    let start = std::time::Instant::now();
    let (c, p) = circuit(&CanNode { twice: Default::default(), ..CanNode::default() });
    let all = c.faults("");
    let of = |name: &str| all.iter().copied().find(|f| f.name(&c) == name).ok_or(format!("nobody knows {name}"));
    // the first six are the guards. The others showed nothing new in the first run
    let few = if std::env::args().any(|a| a == "all") { usize::MAX } else { 6 };
    let faults = BAD.split(", ").take(few).map(|n| of(n.trim())).collect::<Result<Vec<_>, _>>()?;
    let ic = &p.mcu.ic;
    let ears = [
        Ear { node: ic.io0.into(), takes: Esp32C3::ADC, off: Esp32C3::ADC_OFF.hi },
        Ear { node: ic.io1.into(), takes: Esp32C3::ADC, off: Esp32C3::ADC_OFF.hi },
        Ear { node: ic.io3.into(), takes: Esp32C3::ADC_FINE, off: Esp32C3::ADC_FINE_OFF.hi },
        Ear { node: ic.io3.into(), takes: Esp32C3::ADC, off: Esp32C3::ADC_OFF.hi },
    ];
    let rest = car_12v().rest;
    let surge = Event::passing("a surge", volts(100.0), |v, rest| vec![(1e-5, v), (2e-3, v), (2.01e-3, rest)]);
    let gap = Event::passing("a gap, for", seconds(1e-3), |long, _| vec![(1e-5, 0.0), (1e-5 + long, 0.0)]);
    let car = car_12v()
        .with(surge.asks(ToRecover).behind(4.0).from(rest, volts(200.0)))
        .with(gap.from(seconds(0.0), seconds(2e-3)));
    // (an event's name, or a part of it, for that alone)
    let only = std::env::args().nth(1).filter(|a| a != "all");
    let mut car = car;
    car.events.retain(|e| only.as_ref().is_none_or(|o| e.name.contains(o.as_str())));
    let guest = guest_that_takes(&c, &p, 0.038);
    let lessons = car.teaches(&guest, &faults, &ears, volts(12.0).to(14.8), 16, seconds(1e-3))?;
    for fault in BAD.split(", ").take(few).map(str::trim) {
        println!("{fault}");
        let of = lessons.iter().filter(|l| l.fault == fault);
        for lesson in of {
            let marks = |a: &Look| match (a.shows, a.harms) {
                (None, false) => '?',
                (None, true) => 'x',
                (Some(false), false) => '.',
                (Some(true), false) => 's',
                (Some(false), true) => 'H',
                (Some(true), true) => 'B',
            };
            let line: String = lesson.at.iter().map(marks).collect();
            if line.contains(|c| c != '.') {
                println!("  {line:<10} {lesson}");
            }
        }
    }
    println!("{:.0} s", start.elapsed().as_secs_f64());
    Ok(())
}
