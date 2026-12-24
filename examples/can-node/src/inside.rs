//! can-node from inside: what its controller can do with its own pins, and in what situations it may wake up.
use crate::Ports;
use gruenspan::know::{Act, Chip, Insider, Knowledge};
use gruenspan::prelude::*;
use gruenspan::sim::{Sim, Traces, Wave};
use gruenspan_parts::Esp32C3;

/// The controller looks at itself so long after the battery came. (The filter at the ignition takes 13 ms: four times that, and the 12 ms
/// that the supply takes.)
pub const LOOKS_AT: f64 = 66e-3;
/// How long it pulls at a pin with nothing on it but copper, at the pin with a filter, and how long it says a word. The transceiver takes
/// 190 ns at most to say it back (TI SN65HVD233, SLLS557H, t(loop) with 10 k at RS). The others on the bus look at a bit after 1.5 us or so: a word that
/// is over before that is noise to them.
const SHORT: f64 = 20e-6;
const LONG: f64 = 1e-3;
const WORD: f64 = 1e-6;

/// The battery and the ignition as given, and a bus with its two ends.
pub fn wakes<'a>(c: &'a Circuit, p: &Ports, battery: f64, ignition: bool) -> Sim<'a> {
    let key = if ignition { battery - 0.1 } else { 0.0 };
    Sim::new(c)
        .drive_behind(p.plug.battery, Wave::step(0.0, battery, 0.0, 1e-4), ohms(0.1))
        .drive_behind(p.plug.ignition, Wave::step(0.0, key, 0.0, 1e-4), ohms(100.0))
        .across(p.plug.high, p.plug.low, ohms(60.0))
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
    for (key, on) in [("on", true), ("off", false)] {
        for (name, ends) in [("low", [9.0, 11.0]), ("usual", [11.0, 14.0]), ("full", [14.0, 16.0])] {
            let sims = ends.map(|v| wakes(c, p, v, on)).to_vec();
            it = it.situation(&format!("ignition {key}, battery {name}"), sims);
        }
    }
    it
}

/// What the firmware is to know: its `know.rs`.
pub fn for_firmware(it: &Insider, known: &Knowledge) -> Result<String, String> {
    Ok(format!(
        "//! What can-node knows of itself. Written by `cargo run --release -p can-node --example knows`.\n\
         use crate::inside::{{Act, Look, Step}};\n\n\
         /// Of the circuit that this was learned from: with another one it has to learn again.\npub const MARK: u64 = {:#x};\n\n{}",
        it.mark()?,
        known.to_rust()
    ))
}
