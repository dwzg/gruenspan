//! The module, ready to be sent anywhere.
use crate::Ports;
use gruenspan::guest::Guest;
use gruenspan::prelude::*;
use gruenspan::sim::{Traces, Wave};
use gruenspan_parts::*;

/// The car's switch says UP, and the relay is at rest: then the retractor has to get UP and not DOWN, as if nobody were in between,
/// and the module has to know it. The firmware moves the relay only from 10 V up, so nobody asks for that here.
pub fn guest<'a>(c: &'a Circuit, p: &'a Ports) -> Guest<'a> {
    let (ic, lead) = (&p.mcu.ic, &p.lead);
    let seen = |pin: Pin| move |t: &Traces, from: f64, till: f64| t.of(pin).between(from, till).range();
    // its gates sit behind 330 k and 100 nF: 13 ms, and here four times that
    Guest::new(c, lead.battery, seconds(60e-3), seconds(4e-3))
        .switched(lead.harness_up)
        .busy(move |sim, rounds| {
            // each round the radio sends for a millisecond: 0.34 A with what the module's model takes
            let point = |at: &f64| [(at + 1e-3, 0.0), (at + 1.01e-3, 1.0), (at + 2e-3, 1.0), (at + 2.01e-3, 0.0)];
            let sends = [(0.0, 0.0)].into_iter().chain(rounds.iter().flat_map(point)).collect();
            sim.load(lead.harness_down, ohms(100.0))
                .load(lead.retractor_up, ohms(300.0))
                .load(lead.retractor_down, ohms(300.0))
                .switch(ic.v33, ic.gnd, ohms(12.0), Wave::Points(sends))
        })
        .always("the controller's supply", Esp32C3::TAKES, move |t, from, till| {
            t.across(ic.v33, ic.gnd).between(from, till).range()
        })
        .always("UP gets through to the retractor, but for", volts(-0.2).to(0.2), move |t, from, till| {
            t.across(lead.harness_up, lead.retractor_up).between(from, till).range()
        })
        .always("DOWN stays dead", volts(-0.2).to(0.2), seen(lead.retractor_down))
        .always("it knows that UP is live", volts(0.0).to(0.8), seen(ic.io1))
        .always("it knows that DOWN is dead", volts(2.5).to(3.6), seen(ic.io0))
}
