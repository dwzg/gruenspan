//! What happens to the node in its life, and what is expected of it then.
//!
//! The controller's side is told by its pins and not by the nets, so that a pin with no solder on it is missed.
use crate::{CanNode, Ports};
use gruenspan::edge::World;
use gruenspan::fault::{Sabotage, sabotage};
use gruenspan::guest::Guest;
use gruenspan::prelude::*;
use gruenspan::scene::Scene;
use gruenspan::sim::{Sim, Traces, Wave};
use gruenspan_parts::*;

/// A pin of the controller that drives has some 50 ohm.
const PIN: Ohms = ohms(50.0);
/// The controller at work, on top of what its model takes.
const WORKS: f64 = 0.2;
/// 120 ohm at each end of the bus.
const BUS: Ohms = ohms(60.0);

/// All scenes.
pub fn scenes<'a>(c: &'a Circuit, p: &'a Ports) -> Vec<Scene<'a>> {
    vec![works(c, p), starts(c, p), parked(c, p), surge(c, p), harness(c, p), reversed(c, p), gap(c, p)]
}

/// The node, ready to be sent anywhere: where its supply comes in, what it does all day, and by what one can tell that it works.
///
/// The controller takes its current and drives its pins from its own supply: without that it does neither.
pub fn guest<'a>(c: &'a Circuit, p: &'a Ports) -> Guest<'a> {
    guest_that_takes(c, p, WORKS)
}

/// The same, with a controller that takes so many amperes.
pub fn guest_that_takes<'a>(c: &'a Circuit, p: &'a Ports, takes: f64) -> Guest<'a> {
    let ic = &p.mcu.ic;
    let light = p.mcu.light.expect("this node has a light");
    let bus = move |from: f64, till: f64| {
        move |t: &Traces, at: f64| t.across(p.plug.high, p.plug.low).between(at + from, at + till).range()
    };
    let seen =
        |pin: Pin, from: f64, till: f64| move |t: &Traces, at: f64| t.of(pin).between(at + from, at + till).range();
    // up after 12 ms, and the filter at the ignition takes 13 ms: four times that. (Once this said 36 ms in all, and nobody saw that with an empty
    // battery it takes the ignition for off. An enemy did, by beginning with an empty one: see grow.rs.)
    Guest::new(c, p.plug.battery, seconds(66e-3), seconds(4e-3))
        .switched(p.plug.ignition)
        .signal(p.plug.high)
        .signal(p.plug.low)
        .busy(move |sim, rounds| {
            // each round it says a word, from 1 to 2 ms after its beginning
            let talks = |rest: f64, word: f64| {
                let word =
                    |at: &f64| [(at + 1e-3, rest), (at + 1.001e-3, word), (at + 2e-3, word), (at + 2.001e-3, rest)];
                Wave::Points([(0.0, rest)].into_iter().chain(rounds.iter().flat_map(word)).collect())
            };
            sim.across(p.plug.high, p.plug.low, BUS)
                .across(ic.v33, ic.gnd, ohms(3.3 / takes))
                .across(ic.v33, ic.io7, PIN)
                .switch(ic.io10, ic.v33, PIN, talks(1.0, 0.0))
                .switch(ic.io10, ic.gnd, PIN, talks(0.0, 1.0))
        })
        .always("the controller's supply", Esp32C3::TAKES, move |t, from, till| {
            t.across(ic.v33, ic.gnd).between(from, till).range()
        })
        .always("it knows that the ignition is on", p.asked.on, move |t, from, till| {
            t.of(p.asked.pin).between(from, till).range()
        })
        .always("its light", amps(0.8e-3).to(2e-3), move |t, from, till| t.current(light).between(from, till).range())
        .does("a word on the bus", volts(1.5).to(3.0), bus(1.2e-3, 1.9e-3))
        .does("silence on the bus", volts(-0.05).to(0.05), bus(2.2e-3, 3.9e-3))
        .does("it hears a word", volts(0.0).to(0.8), seen(ic.io20, 1.2e-3, 1.9e-3))
        .does("it hears silence", volts(2.5).to(3.6), seen(ic.io20, 2.2e-3, 3.9e-3))
}

/// The battery comes at 0, and the bus has its two ends.
fn on_the_car<'a>(c: &'a Circuit, p: &Ports) -> Sim<'a> {
    let battery = Wave::step(0.0, 12.6, 0.0, 1e-4);
    Sim::new(c).drive_behind(p.plug.battery, battery, ohms(0.1)).across(p.plug.high, p.plug.low, BUS)
}

/// A scene up to a moment, in ms. The controller has its supply from 12 ms on, and the last 1.5 ms could go on for ever.
fn scene<'a>(name: &str, sim: Sim<'a>, ms: f64, p: &'a Ports) -> Scene<'a> {
    let (ic, end) = (&p.mcu.ic, ms * 1e-3);
    Scene::new(name, sim, seconds(end), seconds(end / 1000.0), (end - 1.5e-3, end)).expect(
        "the controller's supply",
        Esp32C3::TAKES,
        move |t| t.across(ic.v33, ic.gnd).between(12e-3, end).range(),
    )
}

/// The program runs: the node says a word from 14 to 16 ms, measures, and has its light on.
pub fn works<'a>(c: &'a Circuit, p: &'a Ports) -> Scene<'a> {
    let ic = &p.mcu.ic;
    let sim = on_the_car(c, p)
        .drive_behind(p.plug.ignition, Wave::Steady(12.0), ohms(100.0))
        .drive_behind(ic.io10, Wave::pulse(3.3, 0.0, 14e-3, 16e-3, 1e-6), PIN)
        .drive_behind(ic.io7, Wave::step(0.0, 3.3, 10e-3, 1e-5), PIN)
        .draw(ic.v33, Wave::step(0.0, WORKS, 12e-3, 1e-5));
    let seen = |pin: Pin, from, till| move |t: &Traces| t.of(pin).between(from, till).range();
    let bus = |from, till| move |t: &Traces| t.across(p.plug.high, p.plug.low).between(from, till).range();
    let light = p.mcu.light.expect("this node has a light");
    // (it once ended at 18 ms, and with a slow filter the battery was not known by then: a fault of the scene, not of the board)
    scene("works", sim, 40.0, p)
        .expect("a word on the bus", volts(1.5).to(3.0), bus(14.5e-3, 15.5e-3)) // SLLS557H, page 7
        .expect("silence on the bus", volts(-0.05).to(0.05), bus(16.5e-3, 17.5e-3))
        .expect("it hears a word", volts(0.0).to(0.8), seen(ic.io20, 14.5e-3, 15.5e-3))
        .expect("it hears silence", volts(2.5).to(3.6), seen(ic.io20, 16.5e-3, 17.5e-3))
        .expect("it knows that the ignition is on", p.asked.on, seen(p.asked.pin, 12e-3, 40e-3))
        // 12.6 V less the diode, through 1 M and 68 k. Its filter takes 6 ms
        .expect("it knows the battery", volts(0.65).to(0.80), seen(ic.io3, 38.5e-3, 40e-3))
        .expect("its light", amps(0.8e-3).to(2e-3), move |t| t.current(light).between(12e-3, 40e-3).range())
}

/// The ignition has just come on. No program runs yet, and nobody drives any pin.
pub fn starts<'a>(c: &'a Circuit, p: &'a Ports) -> Scene<'a> {
    let ic = &p.mcu.ic;
    let sim = on_the_car(c, p).drive_behind(p.plug.ignition, Wave::Steady(12.0), ohms(100.0));
    let straps = move |t: &Traces| {
        let all = [ic.io2, ic.io8, ic.io9].map(|pin| t.of(pin).between(12e-3, 40e-3).range());
        (
            all.iter().map(|r| r.0).fold(f64::INFINITY, f64::min),
            all.iter().map(|r| r.1).fold(f64::NEG_INFINITY, f64::max),
        )
    };
    let wait = move |t: &Traces| {
        let first = |pin: Pin, v: f64| t.of(pin).points().find(|x| x.1 > v).map_or(f64::NAN, |x| x.0);
        let late = first(ic.en, 0.75 * 3.3) - first(ic.v33, 3.0);
        (late, late)
    };
    scene("starts", sim, 40.0, p)
        // 0.5 V: nobody takes that for a word (SLLS557H, page 8)
        .expect("it keeps off the bus", volts(-0.5).to(0.5), move |t| t.across(p.plug.high, p.plug.low).range())
        // at 0.75 of the supply a pin is high (ESP32-C3-WROOM-02, v1.7, page 21, table 6-3)
        .expect("IO2, IO8 and IO9 are high, so it starts its program", volts(2.5).to(3.6), straps)
        .expect("EN waits for the supply", seconds(50e-6).to(20e-3), wait)
}

/// The ignition is off, and its line has the most that may be there then. The worst for that is a gate that opens early: all values
/// at their lowest.
pub fn parked<'a>(c: &'a Circuit, p: &'a Ports) -> Scene<'a> {
    let line = Wave::Steady(1.4);
    let sim = on_the_car(c, p).at(Corner::Lows).drive_behind(p.plug.ignition, line, ohms(100.0));
    let knows = move |t: &Traces| t.of(p.asked.pin).between(50e-3, 60e-3).range();
    scene("parked", sim, 60.0, p).expect("it knows that the ignition is off", p.asked.off, knows)
}

/// 100 V behind 4 ohm for 2 ms, on the battery and on the ignition.
pub fn surge<'a>(c: &'a Circuit, p: &'a Ports) -> Scene<'a> {
    let wave = |rest: f64| {
        let all = [(0.0, 0.0), (1e-3, rest), (13e-3, rest), (13.01e-3, 100.0), (15e-3, 100.0), (15.01e-3, rest)];
        Wave::Points(all.to_vec())
    };
    let sim = Sim::new(c)
        .drive_behind(p.plug.battery, wave(14.0), ohms(4.0))
        .drive_behind(p.plug.ignition, wave(13.9), ohms(4.0))
        .drive_behind(p.mcu.ic.io10, Wave::Steady(3.3), PIN)
        .across(p.plug.high, p.plug.low, BUS);
    // (7 ms later the bulk capacitors still have half of it)
    scene("surge", sim, 22.0, p).ebbs()
}

/// The harness is chafed: a surge gets on both lines of the bus, and after it the battery.
pub fn harness<'a>(c: &'a Circuit, p: &'a Ports) -> Scene<'a> {
    let line = Wave::Points(vec![(0.0, 0.0), (13e-3, 0.0), (13.001e-3, 60.0), (13.05e-3, 60.0), (13.06e-3, 16.0)]);
    // it says a word while the battery is on both lines: for long it was silent here, and nobody saw what that does
    let sim = on_the_car(c, p)
        .drive_behind(p.mcu.ic.io10, Wave::pulse(3.3, 0.0, 14e-3, 16e-3, 1e-6), PIN)
        .drive_behind(p.plug.high, line.clone(), ohms(10.0))
        .drive_behind(p.plug.low, line, ohms(10.0));
    scene("harness", sim, 18.0, p)
}

/// Somebody connects the battery the wrong way round. Nobody expects it to work, only to live.
pub fn reversed<'a>(c: &'a Circuit, p: &'a Ports) -> Scene<'a> {
    let back = || Wave::step(0.0, -14.0, 0.0, 1e-4);
    let sim = Sim::new(c)
        .drive_behind(p.plug.battery, back(), ohms(0.1))
        .drive_behind(p.plug.ignition, back(), ohms(100.0))
        .across(p.plug.high, p.plug.low, BUS);
    Scene::new("reversed", sim, seconds(18e-3), seconds(18e-6), (15e-3, 18e-3))
}

/// A loose contact in the harness: the battery is away for 1 ms while the controller works.
pub fn gap<'a>(c: &'a Circuit, p: &'a Ports) -> Scene<'a> {
    let battery = [(0.0, 0.0), (1e-4, 12.6), (14e-3, 12.6), (14.01e-3, 0.0), (15e-3, 0.0), (15.01e-3, 12.6)];
    let sim = Sim::new(c)
        .drive_behind(p.plug.battery, Wave::Points(battery.to_vec()), ohms(0.1))
        .drive_behind(p.mcu.ic.io10, Wave::Steady(3.3), PIN)
        .draw(p.mcu.ic.v33, Wave::step(0.0, WORKS, 12e-3, 1e-5))
        .across(p.plug.high, p.plug.low, BUS);
    // (what flows back into the capacitors is over after some 5 ms more, and what is left then would go on for ever)
    scene("gap", sim, 24.0, p)
}

/// The car around the node, as far as it reaches the supply: how high the battery is, how deep and how long it sinks when the engine is
/// started, what the harness has in it, what the controller takes, and what hangs on the bus.
pub fn car<'a>(c: &'a Circuit, p: &'a Ports) -> World<'a> {
    let ic = &p.mcu.ic;
    let with = move |knobs: &[f64]| {
        let &[high, low, long, harness, takes, bus] = knobs else { unreachable!("there are six knobs") };
        let (from, till) = (13e-3, 13.01e-3 + long);
        let battery =
            vec![(0.0, 0.0), (1e-3, high), (from, high), (from + 1e-5, low), (till, low), (till + 1e-5, high)];
        let sim = Sim::new(c)
            .drive_behind(p.plug.battery, Wave::Points(battery), ohms(harness))
            .drive_behind(p.plug.ignition, Wave::Steady(12.0), ohms(100.0))
            .drive_behind(ic.io10, Wave::pulse(3.3, 0.0, 15e-3, 17e-3, 1e-6), PIN)
            .draw(ic.v33, Wave::step(0.0, (takes - 0.07).max(0.0), 12e-3, 1e-5)) // its model takes 70 mA
            .across(p.plug.high, p.plug.low, ohms(bus));
        let word = move |t: &Traces| t.across(p.plug.high, p.plug.low).between(15.5e-3, 16.9e-3).range();
        // (behind a bad contact the capacitors take their time, and what flows then does not go on for ever)
        scene("car", sim, 60.0, p).expect("a word on the bus", volts(1.5).to(3.0), word)
    };
    World::new(with)
        .knob("the battery at", volts(12.6), volts(60.0))
        .knob("sinks to", volts(12.6), volts(0.0))
        .knob("for", seconds(50e-6), seconds(20e-3))
        .knob("a harness with", ohms(0.1), ohms(50.0))
        .knob("a controller that takes", amps(0.1), amps(1.0))
        .knob("a bus with", ohms(60.0), ohms(10.0))
}

/// Every fault there is, in every scene. And where nobody notices one, why that is so.
pub fn broken(c: &Circuit, p: &Ports) -> Result<Sabotage, String> {
    let out = sabotage(c, &scenes(c, p), &c.faults(""))?;
    let mean = "the converter's model is a mean over many switchings: it has neither the switch nor the ripple";
    let tracks = "tracks have no inductance here; its datasheet asks for the capacitor";
    let low = "with the low line at ground there is still enough between the two";
    let high = "high at the start is what they have to be, and nobody uses them later";
    let noise = "against noise in the harness, of which no scene has any";
    let ear =
        "it only listens, to tell the node what is broken elsewhere (examples/ears.rs), and it tells of itself too";
    let twin = "a witness: its reading has to agree with that of the other divider (examples/witness.rs), and that tells of either";
    let two = "there are two of it, so that one may be broken (examples/twice.rs). Nobody will know that it is";
    let end = "the termination is not soldered in, and one more is not too much for the bus";
    // LMR16006 datasheet, 8.3.4
    let could_go = "the converter pulls the pin up by itself: the resistor could go";
    let guard = "it runs, but TI recommends 100 k between the pin and VIN to protect it";
    let answers = [
        ("converter.coil shorted", mean),
        ("converter.cin open", mean),
        ("converter.cin2 open", mean),
        ("converter.cin3 open", mean),
        ("converter.cout open", mean),
        ("converter.cout2 open", mean),
        ("converter.enable open", could_go),
        (
            "converter.ic.gnd open",
            "not known: no datasheet says what the chip does without its ground, and its model goes on as if it had it",
        ),
        ("converter.ic.shutdown open", could_go),
        ("converter.enable shorted", guard),
        ("converter.ic.shutdown to vin", guard),
        ("mcu.small open", tracks),
        ("mcu.bulk open", tracks),
        ("bus.small open", tracks),
        ("mcu.ic.io8 to io9", high),
        ("mcu.strap2 shorted", high),
        ("mcu.strap8 shorted", high),
        ("mcu.strap9 shorted", "only who pulls BOOT low to load a program would notice, and no scene does"),
        ("mcu.strap9 open", "IO9 has a pull-up of its own, 45 k: this one is for noise"),
        ("mcu.ic.io9 open", "then the pull-up inside is alone, and that is enough"),
        ("bus.ic.loopback to canl", low),
        ("bus.ic.loopback open", "the transceiver pulls it down by itself, with 100 k: page 21, table 2"),
        (
            "bus.slope shorted",
            "without a resistor it is as fast as it can be, and too fast is only what somebody hears who listens to the harness",
        ),
        ("bus.guard.two to gnd", low),
        ("bus.guard2.two to gnd", low),
        ("bus.guard.one open", two),
        ("bus.guard.two open", two),
        ("bus.guard.gnd open", two),
        ("bus.guard2.one open", two),
        ("bus.guard2.two open", two),
        ("bus.guard2.gnd open", two),
        ("input.surge open", two),
        ("input.surge2 open", two),
        ("input.bulk open", two),
        ("input.bulk2 open", two),
        ("plug.low to shield", low),
        ("bus.end open", end),
        ("bus.ends shorted", end),
        ("bus.quiet open", "the transceiver pulls its input up by itself, with 100 k: this one is for noise"),
        ("level.filter open", noise),
        ("twin", twin),
        ("mcu.ic.io1", twin),
        ("mcu.ic.io2 to io1", "IO2 has to be high at the start, and its 10 k are stronger than a divider of 100 k"),
        ("mcu.ic.io4 open", ear),
    ];
    Ok(answers.into_iter().fold(out, |out, (fault, why)| out.because(fault, why)))
}

/// The node as it is built.
pub fn node() -> (Circuit, Ports) {
    crate::circuit(&CanNode::default())
}

/// Three nodes on one harness. Each is a block like any other, and the car is a circuit made of them.
pub fn three() -> (Circuit, [Ports; 3]) {
    let mut c = Circuit::new();
    let nodes = ["front", "middle", "rear"].map(|name| c.block(name, &CanNode::default()));
    for other in &nodes[1..] {
        c.join((nodes[0].plug.battery, other.plug.battery));
        c.join((nodes[0].plug.high, other.plug.high));
        c.join((nodes[0].plug.low, other.plug.low));
    }
    (c, nodes)
}

/// The one in front is silent. The one in the middle says a word, and the one in the rear is to hear it.
pub fn talk_of_two<'a>(c: &'a Circuit, [front, middle, rear]: &'a [Ports; 3]) -> Scene<'a> {
    let sim = on_the_car(c, middle)
        .drive_behind(front.mcu.ic.io10, Wave::Steady(3.3), PIN)
        .drive_behind(rear.mcu.ic.io10, Wave::Steady(3.3), PIN)
        .drive_behind(middle.mcu.ic.io10, Wave::pulse(3.3, 0.0, 14e-3, 16e-3, 1e-6), PIN);
    let hears = |from, till| move |t: &Traces| t.of(rear.mcu.ic.io20).between(from, till).range();
    scene("talk of two", sim, 18.0, rear)
        .expect("the rear hears a word", volts(0.0).to(0.8), hears(14.5e-3, 15.5e-3))
        .expect("the rear hears silence", volts(2.5).to(3.6), hears(16.5e-3, 17.5e-3))
}
