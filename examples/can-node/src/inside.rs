//! can-node from inside: what its controller can do with its own pins, and in what situations it may wake up.
use crate::Ports;
use gruenspan::know::{Act, Chip, Insider, Knowledge, Says};
use gruenspan::prelude::*;
use gruenspan::sim::{Sim, Traces, Wave};
use gruenspan_parts::{Esp32C3, Sn65hvd233};

/// The controller looks at itself so long after the battery came. (The filter at the ignition takes 13 ms: four times that, and the 12 ms
/// that the supply takes.)
pub const LOOKS_AT: f64 = 66e-3;
/// How long it pulls at a pin with nothing on it but copper, at the pin with a filter, and how long it says a word. The transceiver takes
/// 190 ns at most to say it back (TI SN65HVD233, SLLS557H, t(loop) with 10 k at RS). The others on the bus look at a bit after 1.5 us or so: a word that
/// is over before that is noise to them.
const SHORT: f64 = 20e-6;
const LONG: f64 = 1e-3;
const WORD: f64 = 1e-6;

/// The harness that it hangs on.
#[derive(Clone, Copy)]
pub struct Bus {
    /// So many other nodes, and so many metres of cable.
    pub others: f64,
    pub metres: f64,
    /// Both ends together, 120 ohm each.
    pub ends: Ohms,
}

impl Bus {
    pub const SHORT: Bus = Bus { others: 1.0, metres: 1.0, ends: ohms(60.0) };
    pub const LONG: Bus = Bus { others: 10.0, metres: 20.0, ends: ohms(60.0) };
}

/// The battery and the ignition as given, and a bus. What the others have on its lines is what this node has: a transceiver, and diodes with 30 pF.
/// A metre of cable has 50 pF between its two wires, and as much from each to ground: a guess.
pub fn wakes<'a>(c: &'a Circuit, p: &Ports, battery: f64, ignition: bool, bus: Bus) -> Sim<'a> {
    let key = if ignition { battery - 0.1 } else { 0.0 };
    let (own, between) = (Sn65hvd233::HOLDS.mid() + 30e-12, Sn65hvd233::HOLDS_BETWEEN.mid());
    let sim = Sim::new(c)
        .drive_behind(p.plug.battery, Wave::step(0.0, battery, 0.0, 1e-4), ohms(0.1))
        .drive_behind(p.plug.ignition, Wave::step(0.0, key, 0.0, 1e-4), ohms(100.0))
        .across(p.plug.high, p.plug.low, bus.ends)
        .wires(p.plug.high, p.plug.low, farads(bus.others * between + bus.metres * 50e-12));
    [p.plug.high, p.plug.low].into_iter().fold(sim, |sim, line| {
        sim.wires(line, p.plug.gnd, farads(bus.others * own + bus.metres * 50e-12)).drive_behind(
            line,
            Wave::Steady(2.3),
            ohms(Sn65hvd233::LEANS.mid() / bus.others),
        )
    })
}

/// How long a bit takes on the bus, and when in it everybody looks.
const BIT: f64 = 1.0 / 500e3;
const LOOKS: f64 = 0.8;

/// What the others put on the bus while the wave is 1.
fn say<'a>(sim: Sim<'a>, p: &Ports, word: Wave) -> Sim<'a> {
    let out = ohms(19.5);
    sim.pull(p.plug.high, 3.3, out, word.clone()).pull(p.plug.low, 0.0, out, word)
}

/// Somebody says one word and does not stop.
pub fn stuck<'a>(sim: Sim<'a>, p: &Ports) -> Sim<'a> {
    say(sim, p, Wave::Steady(1.0))
}

/// What they hear. Between 0.5 and 0.9 V nobody knows.
fn hear(t: &Traces, p: &Ports, at: f64) -> Option<bool> {
    match t.of(p.plug.high).at(at) - t.of(p.plug.low).at(at) {
        v if v > 0.9 => Some(true),
        v if v < 0.5 => Some(false),
        _ => None,
    }
}

/// What the controller has of the board. In six situations: the ignition on or off, and a battery that is low, usual or full.
pub fn insider<'a>(c: &'a Circuit, p: &'a Ports) -> Insider<'a> {
    let ic = &p.mcu.ic;
    let chip = Chip {
        supply: ic.v33,
        pulls: Esp32C3::PULLS,
        drives: ohms(30.0),
        high: Esp32C3::HIGH.mid(),
        low: Esp32C3::LOW.mid(),
        samples: Esp32C3::SAMPLES,
    };
    // it runs while it has its supply and EN, and it has begun only if IO2 and IO9 were high as EN came
    let runs = move |t: &Traces, from: f64, till: f64| {
        let supply = t.across(ic.v33, ic.gnd).between(from, till);
        let part = |pin: Pin, at: f64| t.of(pin).at(at) / t.of(ic.v33).at(at);
        let high = |pin| part(pin, from) >= Esp32C3::HIGH.mid();
        supply.min() >= Esp32C3::TAKES.lo
            && supply.max() <= Esp32C3::TAKES.hi
            && [ic.en, ic.io2, ic.io9].into_iter().all(high)
    };
    let (wide, off) = (Esp32C3::ADC, Esp32C3::ADC_OFF);
    let mut it = Insider::new(c, chip, LOOKS_AT, runs)
        .analog("IO1", ic.io1, wide, off, if p.twin.is_some() { LONG } else { SHORT })
        .analog("IO2", ic.io2, wide, off, SHORT)
        .pin("IO7", ic.io7, SHORT)
        .pin("IO8", ic.io8, SHORT)
        .pin("IO9", ic.io9, SHORT)
        .pin("IO10", ic.io10, SHORT)
        .pin("IO20", ic.io20, SHORT)
        .analog("IO3", ic.io3, wide, off, LONG)
        .drives("IO7", Act::High, SHORT)
        .drives("IO7", Act::Low, SHORT)
        .drives("IO10", Act::Low, WORD);
    if p.ear.is_some() {
        it = it.analog("IO0", ic.io0, wide, off, LONG);
    }
    if p.light_heard {
        it = it.analog("IO4", ic.io4, wide, off, SHORT);
    }
    // as long as a frame with four bytes, and mostly words: never more than five bits the same are said in a row
    let bits = (0..90).map(|i| i % 6 < 5).collect();
    it = it.others(
        Says { bits, bit: BIT, looks: LOOKS },
        ("IO10", "IO20"),
        |sim, word| say(sim, p, word),
        |t, at| hear(t, p, at),
    );
    let batteries = [("low", [9.0, 11.0]), ("usual", [11.0, 14.0]), ("full", [14.0, 16.0])];
    let all = [("on", true), ("off", false)].into_iter().flat_map(|key| batteries.map(|b| (key, b)));
    for (n, ((key, on), (name, ends))) in all.enumerate() {
        let with = |ohm: f64| {
            let bus = |bus: Bus| Bus { ends: ohms(ohm), ..bus };
            vec![wakes(c, p, ends[0], on, bus(Bus::SHORT)), wakes(c, p, ends[1], on, bus(Bus::LONG))]
        };
        it = it.situation(&format!("ignition {key}, battery {name}"), with(60.0));
        // something is broken, but not here
        let stuck = with(60.0).into_iter().map(|sim| self::stuck(sim, p)).collect();
        it = it
            .beyond("the bus is cut further on", n, with(120.0), true)
            .beyond("the bus is shorted", n, with(0.1), false)
            .beyond("somebody says one word for ever", n, stuck, false);
    }
    it
}

/// In which situations the others are awake for sure, if the ignition wakes them.
pub const AWAKE: [usize; 3] = [0, 1, 2];
/// If they tell whether their ignition is on.
pub const TOLD: [usize; 6] = [1, 1, 1, 0, 0, 0];

/// What the firmware is to know: its `know.rs`.
pub fn for_firmware(it: &Insider, known: &Knowledge) -> Result<String, String> {
    // the ignition is on in the first three situations
    let on = |s: usize| AWAKE.contains(&s);
    let lists = [
        ("MUTE", "it does not hear on the bus what it says", known.unseen([Some(0), None, None], |_, _| true)),
        (
            "ALONE",
            "the ignition is on, nobody confirms what it says, and it hears nobody",
            known.unseen([Some(1), Some(0), Some(0)], |is, _| on(is)),
        ),
        (
            "UNHEARD",
            "the ignition is on, nobody confirms what it says, and it hears the others",
            known.unseen([Some(1), Some(1), Some(0)], |is, _| on(is)),
        ),
        (
            "OFF_HERE",
            "the others say that the ignition is on, and here it looks off",
            known.unseen([None, Some(1), None], |is, looks| on(is) && !on(looks)),
        ),
        (
            "ON_HERE",
            "the others say that the ignition is off, and here it looks on",
            known.unseen([None, Some(1), None], |is, looks| !on(is) && on(looks)),
        ),
    ];
    let lists = lists.map(|(name, what, all)| {
        format!("\n/// By its own pins it found nothing, but {what}.\npub const {name}: &[u8] = &{all:?};\n")
    });
    Ok(format!(
        "//! What can-node knows of itself. Written by `cargo run --release -p can-node --example knows`.\n\
         use crate::inside::{{Act, Look, Step}};\n\n\
         /// Of the circuit that this was learned from: with another one it has to learn again.\npub const MARK: u64 = {:#x};\n\n{}{}",
        it.mark()?,
        known.to_rust(),
        lists.concat()
    ))
}
