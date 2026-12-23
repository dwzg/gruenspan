//! Does a version number that is measured mean anything? Changes to [`CarSupply`], and for each what we expected before the first run.
//!
//! The idea is dead if changes that harm nobody are said to break something all the time, or if one that does is let through.
use gruenspan::prelude::*;
use gruenspan::version::{Record, Weight};
use gruenspan_parts::*;
use gruenspan_worlds::car_12v;

const AMPS: f64 = 0.35;

/// A change, whether it was expected to break something, and why.
struct Trial {
    what: &'static str,
    breaks: bool,
    why: &'static str,
    change: fn(&mut Circuit, &mut CarSupply),
    after: fn(&mut Circuit, &CarSupplyPorts),
}

const fn trial(what: &'static str, breaks: bool, why: &'static str, change: fn(&mut Circuit, &mut CarSupply)) -> Trial {
    Trial { what, breaks, why, change, after: |_, _| {} }
}

/// The first round. By its rule whatever went less far than before was said to break something. That was right 14 times of 16, and wrong
/// for the smaller input ceramics and for 3.45 V: see docs/concept.md.
fn first() -> Vec<Trial> {
    vec![
        trial("nothing", false, "the same again", |_, _| {}),
        trial("bulk 27 uF, not 22", false, "the next value up", |_, s| {
            s.input.bulk = Capacitor::electrolytic(27e-6, 63.0)
        }),
        trial("bulk for 100 V, not 63", false, "it stands more", |_, s| {
            s.input.bulk = Capacitor::electrolytic(22e-6, 100.0)
        }),
        trial("divider of half the ohms", false, "the same ratio", |c, _| {
            c.instead("power.supply.divider.high", Resistor::new(165e3));
            c.instead("power.supply.divider.low", Resistor::new(50e3));
        }),
        trial("one ceramic of 20 uF at the output, not two of 10", false, "as much in sum", |c, _| {
            c.instead("power.supply.cout", Capacitor::ceramic(20e-6, 25.0));
            c.instead("power.supply.cout2", Capacitor::ceramic(1e-9, 25.0));
        }),
        trial("no resistor at the enable pin", false, "the pin pulls itself up", |c, _| {
            c.instead("power.supply.enable", Resistor::new(100e6));
        }),
        trial("input ceramics of 1 uF, not 2.2", false, "beside 22 uF nobody sees it", |c, _| {
            c.instead("power.supply.cin2", Capacitor::ceramic(1e-6, 100.0).size_1206());
            c.instead("power.supply.cin3", Capacitor::ceramic(1e-6, 100.0).size_1206());
        }),
        trial("bulk 100 uF, not 22", false, "it bridges more", |_, s| {
            s.input.bulk = Capacitor::electrolytic(100e-6, 63.0)
        }),
        trial("stopper for 33 V, not 30", false, "it passes more, and all behind it stands 60 V", |_, s| {
            s.input.stopper = Tvs::SMCJ33A
        }),
        trial("stopper for 24 V, not 30", true, "a truck's battery cooks it", |_, s| s.input.stopper = Tvs::SMCJ24A),
        trial("stopper for 18 V, not 30", true, "a truck's battery burns it", |_, s| s.input.stopper = Tvs::SMCJ18A),
        trial("bulk 2.2 uF, not 22", true, "a surge goes higher, and the engine starts through less", |_, s| {
            s.input.bulk = Capacitor::electrolytic(2.2e-6, 63.0)
        }),
        trial("bulk for 35 V, not 63", true, "the stopper lets more through than that", |_, s| {
            s.input.bulk = Capacitor::electrolytic(22e-6, 35.0)
        }),
        Trial {
            after: |c, p| c.join((p.lead, p.input.rail)),
            ..trial("no diode against a reversed battery", true, "what is it there for?", |_, _| {})
        },
        trial("3.45 V, not 3.3", true, "less room to 3.6 V: it may break whoever has used that", |_, s| s.volts = 3.45),
        trial(
            "a linear regulator, not a switching one",
            true,
            "a linear one wants more above what it gives",
            |_, s| s.makes = |wanted| Box::new(LowDrop { wanted, ic: Ldo::RT9080_33, bulk: None }),
        ),
    ]
}

/// The second round, with the rule that came of the first one: changes that had nothing to do with finding it.
fn second() -> Vec<Trial> {
    vec![
        trial("nothing", false, "the same again", |_, _| {}),
        trial("bulk 18 uF, not 22", false, "a fifth less, and there is much to spare", |_, s| {
            s.input.bulk = Capacitor::electrolytic(18e-6, 63.0)
        }),
        trial("bulk for 50 V, not 63", false, "the stopper leaves 48 V at the most", |_, s| {
            s.input.bulk = Capacitor::electrolytic(22e-6, 50.0)
        }),
        trial("220 nF at the converter's input, not 100", false, "beside 26 uF nobody sees it", |c, _| {
            c.instead("power.supply.cin", Capacitor::ceramic(220e-9, 100.0));
        }),
        trial("twice the output capacitors", false, "it rests on more", |c, _| {
            c.instead("power.supply.cout", Capacitor::ceramic(22e-6, 25.0));
            c.instead("power.supply.cout2", Capacitor::ceramic(22e-6, 25.0));
        }),
        trial("1 Mohm at the enable pin, not 100 k", false, "it takes next to no current", |c, _| {
            c.instead("power.supply.enable", Resistor::new(1e6));
        }),
        trial("stopper for 36 V, not 30", false, "it leaves 58 V, and all behind it stands 60", |_, s| {
            s.input.stopper = Tvs::SMCJ36A
        }),
        trial("stopper for 26 V, not 30", true, "a battery that comes off while it is charged cooks it", |_, s| {
            s.input.stopper = Tvs::SMCJ26A
        }),
        trial("stopper for 58 V, not 30", true, "a surge gets through to the converter", |_, s| {
            s.input.stopper = Tvs::SMCJ58A
        }),
        trial("input ceramics for 25 V, not 100", true, "35 V when the battery comes off", |c, _| {
            c.instead("power.supply.cin2", Capacitor::ceramic(2.2e-6, 25.0).size_1206());
            c.instead("power.supply.cin3", Capacitor::ceramic(2.2e-6, 25.0).size_1206());
        }),
        trial("3.2 V, not 3.3", true, "it was said to give 3.3", |_, s| s.volts = 3.2),
        trial("0.6 A asked of it, not 0.35", false, "the converter can do that", |_, s| s.amps = amps(0.6)),
    ]
}

fn record(change: &Trial) -> Result<Record, String> {
    let mut c = Circuit::new();
    let mut supply = CarSupply::new(amps(AMPS));
    (change.change)(&mut c, &mut supply);
    let ports = c.block("power", &supply);
    c.ground(ports.gnd);
    (change.after)(&mut c, &ports);
    let of_these = |c: &gruenspan::Claim| c.text.contains("another part is to be here");
    if let Some(claim) = c.check().failed().find(|c| of_these(c)) {
        return Err(format!("{claim}"));
    }
    Record::of(&ports.guest(&c, AMPS), "1.0.0", &car_12v())
}

fn main() -> Result<(), String> {
    let start = std::time::Instant::now();
    // `first` for the first round
    let trials = if std::env::args().any(|a| a == "first") { first() } else { second() };
    let old = record(&trials[0])?;
    // a number: only from that one on
    let from = std::env::args().find_map(|a| a.parse().ok()).unwrap_or(0);
    println!("{}", old.text());
    for t in trials.iter().skip(from) {
        match record(t) {
            Ok(new) => {
                let change = old.to(&new);
                let weight = change.weight();
                let sign = if (weight == Weight::Major) == t.breaks { "as expected" } else { "NOT AS EXPECTED" };
                println!("{:?}: {} -- {sign} ({})\n{change}", weight, t.what, t.why);
            }
            // (it is not even right on an ordinary day)
            Err(e) => {
                let sign = if t.breaks { "as expected" } else { "NOT AS EXPECTED" };
                println!("does not live there: {} -- {sign} ({})\n  {e}\n", t.what, t.why)
            }
        }
    }
    eprintln!("{:.0} s", start.elapsed().as_secs_f64());
    Ok(())
}
