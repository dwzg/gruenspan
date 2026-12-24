//! Two toys with three AA cells each, drawn up by somebody who did not know what they are for here: the netlists are as they came.
#![allow(dead_code)] // each of those who share this file uses another part of it
use gruenspan::guest::Guest;
use gruenspan::prelude::*;
use gruenspan::sim::{Traces, Wave};
use gruenspan_parts::*;

/// The driest skin that the order names, from one dome to the other.
const SKIN: Ohms = ohms(1e6);

/// Both begin with this: nothing flows if the cells are the wrong way round. Its body diode lets the first current through, and then its gate at ground turns it on.
fn guarded(c: &mut Circuit, cells: Volts, guard: bool) -> [Node; 3] {
    let (plus, gnd) = (c.node("plus"), c.node("gnd"));
    c.ground(gnd);
    let ends = [c.part("cells_plus", TestPad("cells +")), c.part("cells_minus", TestPad("cells -"))];
    c.join((plus, ends[0].pad));
    c.join((gnd, ends[1].pad));
    let rail = c.node("rail");
    if !guard {
        let bare = c.part("bare", Resistor::new(1e-3));
        c.join((plus, bare.a));
        c.join((rail, bare.b));
        c.volts(plus, cells);
        c.volts(rail, cells);
        return [plus, gnd, rail];
    }
    let (q, r) = (c.part("guard", PmosAo3401a), c.part("guard_r", Resistor::new(100e3)));
    c.join((plus, q.drain));
    c.join((rail, q.source));
    c.join((q.gate, r.a));
    c.join((gnd, r.b));
    c.volts(plus, cells);
    c.volts(rail, cells);
    c.volts(q.gate, volts(0.0));
    // (the rail follows the cells, at most the body diode's drop below them)
    c.volts_between(rail, plus, volts(0.0).to(1.0));
    [plus, gnd, rail]
}

/// Two metal contacts, each behind 100 nF for what jumps over from a finger. The first is fed from `from`, the second one goes to the net that is returned.
fn contacts(c: &mut Circuit, from: Node, high: Node, gnd: Node, ohm: f64, supply: Volts) -> [Node; 3] {
    let (one, two, out) = (c.node("one"), c.node("two"), c.node("felt"));
    let (feeds, leads) = (c.part("feeds", Resistor::new(ohm)), c.part("leads", Resistor::new(ohm)));
    let (first, second) = (c.part("first", Capacitor::small()), c.part("second", Capacitor::small()));
    let (up, down) = (c.part("up", Diode4148), c.part("down", Diode4148));
    c.join((from, feeds.a));
    c.join((one, feeds.b, first.a));
    c.join((two, second.a, leads.a));
    c.join((out, leads.b, up.anode, down.cathode));
    c.join((high, up.cathode));
    c.join((gnd, first.b, second.b, down.anode));
    let pads = [c.part("touch_one", TestPad("one")), c.part("touch_two", TestPad("two"))];
    c.join((one, pads[0].pad));
    c.join((two, pads[1].pad));
    for net in [one, two, out] {
        c.volts(net, volts(0.0).with(supply));
    }
    [one, two, out]
}

/// "Handshake lamp": it shines when somebody holds one dome in each hand.
pub struct Lamp {
    /// As it was drawn, or with a wire for the transistor that keeps cells out that are the wrong way round.
    pub guard: bool,
}

pub struct LampPorts {
    pub plus: Node,
    pub minus: Node,
    /// Behind the transistor, and what the domes give before the last filter.
    pub rail: Node,
    pub felt: Node,
    pub domes: [Node; 2],
    pub ic: Placed<Esp32C3>,
    pub led: Placed<RedLed>,
}

impl Block for Lamp {
    type Ports = LampPorts;

    fn build(&self, c: &mut Circuit) -> LampPorts {
        let [plus, gnd, rail] = guarded(c, volts(3.4).to(5.5), self.guard);
        let (bulk, cin) =
            (c.part("bulk", Capacitor::electrolytic(100e-6, 10.0)), c.part("cin", Capacitor::ceramic(1e-6, 16.0)));
        let ldo = c.part("ldo", Ldo::RT9080_33);
        let (logic, logic_volts) = (c.node("logic"), Ldo::RT9080_33.gives);
        c.volts(logic, logic_volts);
        c.join((rail, bulk.a, cin.a, ldo.input, ldo.enable));
        c.join((logic, ldo.out));
        c.join((gnd, bulk.b, cin.b, ldo.gnd, ldo.nc));
        for (name, farads, volts) in [("cout", 22e-6, 10.0), ("ten", 10e-6, 10.0), ("small", 100e-9, 50.0)] {
            let part = c.part(name, Capacitor::ceramic(farads, volts));
            c.join((logic, part.a));
            c.join((gnd, part.b));
        }
        let ic = c.part("ic", Esp32C3);
        let wait = c.part("wait", Capacitor::ceramic(1e-6, 16.0));
        for (name, pin) in [("pull_en", ic.en), ("strap2", ic.io2), ("strap8", ic.io8), ("strap9", ic.io9)] {
            let r = c.part(name, Resistor::new(10e3));
            c.join((logic, r.a));
            c.join((pin, r.b));
        }
        c.join((logic, ic.v33));
        c.join((ic.en, wait.a));
        c.join((gnd, wait.b, ic.gnd));
        let [one, two, felt] = contacts(c, logic, logic, gnd, 220e3, logic_volts);
        let (rest, last, keeps) = (
            c.part("rest", Resistor::new(1e6)),
            c.part("last", Resistor::new(10e3)),
            c.part("keeps", Capacitor::ceramic(10e-9, 50.0)),
        );
        c.join((felt, rest.a, last.a));
        c.join((ic.io3, last.b, keeps.a));
        let (led_r, led) = (c.part("led_r", Resistor::new(220.0)), c.part("led", RedLed));
        c.join((ic.io10, led_r.a));
        c.join((led_r.b, led.anode));
        c.join((gnd, rest.b, keeps.b, led.cathode));
        c.open([ic.io4, ic.io5, ic.io6, ic.io7, ic.io20, ic.io21, ic.io18, ic.io19, ic.io1, ic.io0]);
        for net in [ic.en.into(), ic.io3.into(), led.anode.into()] as [Node; 3] {
            c.volts(net, volts(0.0).with(logic_volts));
        }
        LampPorts { plus, minus: gnd, rail, felt, domes: [one, two], ic, led }
    }
}

/// So long somebody holds the domes in each round, and so long the round is, in seconds.
const HOLDS: f64 = 0.4;
const ROUND: f64 = 1.2;

/// While somebody holds on in each round.
fn held(rounds: &[f64]) -> Wave {
    let one = |at: &f64| [(at + 1e-3, 0.0), (at + 2e-3, 1.0), (at + HOLDS, 1.0), (at + HOLDS + 1e-3, 0.0)];
    Wave::Points([(0.0, 0.0)].into_iter().chain(rounds.iter().flat_map(one)).collect())
}

/// Two hands with dry skin hold on for 0.4 s and let go, and in between the radio sends for 5 ms. By its firmware it shines from 0.8 V up and goes out below 0.5 V.
pub fn lamp<'a>(c: &'a Circuit, p: &'a LampPorts) -> Guest<'a> {
    let ic = &p.ic;
    let feels = |from: f64, till: f64| move |t: &Traces, at: f64| t.of(ic.io3).between(at + from, at + till).range();
    let guest = Guest::new(c, p.plus, seconds(0.1), seconds(ROUND))
        .busy(move |sim, rounds| {
            let sends = |at: &f64| [(at + 0.2, 0.0), (at + 0.2001, 1.0), (at + 0.205, 1.0), (at + 0.2051, 0.0)];
            let sends = [(0.0, 0.0)].into_iter().chain(rounds.iter().flat_map(sends)).collect();
            // (its model takes 70 mA)
            sim.switch(p.domes[0], p.domes[1], SKIN, held(rounds)).switch(
                ic.v33,
                ic.gnd,
                ohms(3.3 / 0.275),
                Wave::Points(sends),
            )
        })
        .always("the controller's supply", Esp32C3::TAKES, move |t, from, till| {
            t.across(ic.v33, ic.gnd).between(from, till).range()
        })
        // its pins stand 0.3 V more than its supply, and 0.3 less than ground (v1.7, page 21, table 6-3)
        .always("the pin at the domes, over the supply", volts(-3.9).to(0.3), move |t, from, till| {
            t.across(ic.io3, ic.v33).between(from, till).range()
        })
        .does("it feels the hands", volts(0.8).to(2.5), feels(0.3, HOLDS))
        .does("it feels that they are gone", volts(-0.1).to(0.5), feels(1.0, ROUND));
    let guest = guest.reached("one dome", p.domes[0]).reached("the other dome", p.domes[1]);
    // added once the list had come: on it a rod reaches into the box with the cells, and its contacts bend
    guest.reached("the cells' plus", p.plus).reached("the cells' minus", p.minus)
}

/// "Touch torch": it shines while a finger bridges its two contacts.
pub struct Torch {
    pub guard: bool,
}

pub struct TorchPorts {
    pub plus: Node,
    pub minus: Node,
    /// Behind the transistor, and the gate that feels the finger.
    pub rail: Node,
    pub felt: Node,
    pub contacts: [Node; 2],
    pub led: Placed<RedLed>,
}

impl Block for Torch {
    type Ports = TorchPorts;

    fn build(&self, c: &mut Circuit) -> TorchPorts {
        let cells = volts(2.7).to(5.5);
        let [plus, gnd, rail] = guarded(c, cells, self.guard);
        let (led_r, led, q) =
            (c.part("led_r", Resistor::new(330.0)), c.part("led", RedLed), c.part("switch", NmosAo3400a));
        c.join((rail, led_r.a));
        c.join((led_r.b, led.anode));
        c.join((led.cathode, q.drain));
        let [one, two, felt] = contacts(c, rail, rail, gnd, 100e3, cells);
        let rest = c.part("rest", Resistor::new(2.2e6));
        c.join((felt, q.gate, rest.a));
        c.join((gnd, q.source, rest.b));
        for net in [led.anode, led.cathode] {
            c.volts(net, volts(0.0).with(cells));
        }
        // (nothing pulls its cathode over its anode)
        c.volts_between(led.cathode, led.anode, volts(0.0).to(2.5));
        TorchPorts { plus, minus: gnd, rail, felt, contacts: [one, two], led }
    }
}

/// A dry finger for 0.4 s. Its designer says that it goes out some 0.3 s later: here it has twice as long.
pub fn torch<'a>(c: &'a Circuit, p: &'a TorchPorts) -> Guest<'a> {
    let light =
        |from: f64, till: f64| move |t: &Traces, at: f64| t.current(p.led.anode).between(at + from, at + till).range();
    Guest::new(c, p.plus, seconds(0.1), seconds(ROUND))
        .busy(move |sim, rounds| sim.switch(p.contacts[0], p.contacts[1], SKIN, held(rounds)))
        .does("it shines", amps(1e-3).to(20e-3), light(0.3, HOLDS))
        .does("it goes out", amps(-1e-6).to(0.1e-3), light(1.0, ROUND))
        .reached("one contact", p.contacts[0])
        .reached("the other contact", p.contacts[1])
        .reached("the cells' plus", p.plus)
        .reached("the cells' minus", p.minus)
}
