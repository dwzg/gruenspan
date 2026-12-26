//! The board: a made-up thermometer. All that is to be changed for another one is in here and in `parts`.
use crate::bricks::*;
use crate::kit::{Board, Look, Story, Supply};
use crate::parts::*;
use crate::plug;
use gruenspan::edge::World;
use gruenspan::guest::{Asks, Event, Surroundings};
use gruenspan::prelude::*;
use gruenspan::sim::{Sim, Traces, Wave};
use gruenspan_parts::Capacitor;

plug!(Power PowerPins { v5 1, gnd 2 });
plug!(Host HostPins { vio 1, scl 2, sda 3, int 4, gnd 5 });

/// One line for each line of the netlist. `mended`: with what has been found put right, so that the later steps can look behind it.
pub fn circuit(mended: bool) -> Board {
    let mut b = Board::default();
    let small = || watts(0.1).unchecked("0603, as usual");
    b.put("J1", Power, "1=5V 2=GND");
    b.put("J2", Host, "1=VIO 2=SCL 3=SDA 4=INT 5=GND");
    b.put("U1", Ld33, "IN=5V OUT=3V3 GND=GND");
    b.put("C1", Capacitor::ceramic(1e-6, 10.0), "5V GND");
    b.put("C2", Capacitor::ceramic(if mended { 10e-6 } else { 2.2e-6 }, 6.3), "3V3 GND");
    b.put("U2", Ts16, "1=3V3 2,10=GND 3=SCL 4=SDA 5=INT 6=LED 7=MODE 8=CAP 9=VIO 11=nc 12=GND 13,14,15,16=nc");
    b.put("C3", Capacitor::ceramic(100e-9, 16.0), "3V3 GND");
    b.put("C4", Capacitor::ceramic(100e-9, 16.0), "VIO GND");
    b.put("C5", Capacitor::ceramic(1e-6, 6.3), "CAP GND");
    b.put("R1", R(10e3, 0.05, small()), if mended { "INT VIO" } else { "INT 3V3" });
    b.put("R2", R(330.0, 0.05, small()), "3V3 LED_A");
    b.put("D1", led(), "A=LED_A K=LED");
    b.put("R3", R(10e3, 0.05, small()), "MODE 3V3");
    let gnd = b.net("GND");
    b.c.ground(gnd);

    // what the rails have, for the numbers. All other nets the stories measure
    for (net, v) in [("5V", volts(4.5).to(5.5)), ("3V3", volts(3.3).tol(0.02)), ("VIO", volts(1.7).to(3.6))] {
        let net = b.net(net);
        b.c.volts(net, v);
    }
    // what the datasheets ask and `needs` cannot say: numbers as claims, yes or no as `asks`
    b.c.claim("U2 VDD", volts(3.3).tol(0.02), Ts16::VDD);
    let led = (volts(3.3).tol(0.02) - volts(1.8).to(2.4)) / ohms(330.0).tol(0.05);
    b.c.claim("D1 carries", led, amps(0.0).to(0.02)).why("LED sheet (made up), page 1");
    let mode = !b.c.joined(b.at("U2.mode"), b.at("GND"));
    b.asks("U2 MODE is not hard at ground", mode, "TS16 (made up), page 3: strapped through a resistor");
    b
}

fn led() -> D {
    D {
        name: "red",
        drops: volts(1.8).to(2.4).source("LED sheet (made up), page 1: at 20 mA"),
        with: 0.02,
        n: 2.0,
        carries: amps(0.02).source("LED sheet (made up), page 1"),
        surge: None,
        blocks: Some(volts(5.0).source("LED sheet (made up), page 1")),
        breaks: None,
        heat: None,
    }
}

/// All that feeds the board, the main one first.
pub const SUPPLIES: &[Supply] = &[
    Supply { at: "J1.v5", volts: [4.5, 5.0, 5.5], ohms: 0.2 },
    Supply { at: "J2.vio", volts: [1.7, 3.3, 3.6], ohms: 0.5 },
];
/// So long after its supply has come it works, and so long is one round of what it does. In seconds.
pub const SETTLES: f64 = 20e-3;
pub const ROUND: f64 = 5e-3;

/// By what one can tell that it works.
pub const LOOKS: &[Look] = &[
    Look { what: "the sensor's supply", at: "U2.vdd U2.gnd", from: 2.7, to: 3.6 },
    Look { what: "its own 1.2 V", at: "U2.cap", from: 1.1, to: 1.3 },
    Look { what: "the host reads INT as low", at: "J2.int", from: -0.1, to: 0.4 },
    Look { what: "the LED shines", at: "-> D1.a", from: 1e-3, to: 20e-3 },
];

/// What goes on around it and in its program, whatever its supplies do. Whoever drives a pin does it out of their own supply, so that nobody
/// drives who has none. `rounds`: when a round of work begins.
pub fn busy<'a>(b: &'a Board, sim: Sim<'a>, _rounds: &[f64]) -> Sim<'a> {
    // the program: INT and LED low, as open drains with 40 ohm, once the chip has its 1.2 V. The host holds SCL and pulls SDA up
    let runs =
        |sim: Sim<'a>, pin: &str| sim.pull(b.at(pin), 0.0, ohms(30.0).to(50.0), Wave::step(0.0, 1.0, 2e-3, 1e-5));
    runs(runs(sim, "U2.int"), "U2.led").across(b.at("J2.scl"), b.at("J2.vio"), ohms(50.0)).across(
        b.at("J2.sda"),
        b.at("J2.vio"),
        ohms(2.2e3),
    )
}

/// What the board is for, beyond being on: each a story with its own expectations.
pub fn stories(b: &Board) -> Vec<Story<'_>> {
    // the news is over at 20 ms, and the chip lets go of INT
    let sim = Sim::new(&b.c)
        .drive_behind(b.at("J1.v5"), Wave::step(0.0, 5.0, 0.0, 1e-4), ohms(0.2))
        .drive_behind(b.at("J2.vio"), Wave::step(0.0, 3.3, 0.0, 1e-4), ohms(0.5))
        .pull(b.at("U2.int"), 0.0, ohms(40.0), Wave::pulse(0.0, 1.0, 5e-3, 20e-3, 1e-6))
        .wires(b.at("J2.int"), b.at("GND"), farads(200e-12)); // a cable
    let int = b.at("J2.int");
    vec![
        Story::new("INT goes away", sim, 25e-3, (24e-3, 25e-3))
            .expect("INT low before", volts(-0.1).to(0.4), move |t: &Traces| t.of(int).between(10e-3, 19e-3).range())
            .expect("INT high 50 us later", volts(2.31).to(3.6), move |t: &Traces| {
                t.of(int).between(20.05e-3, 25e-3).range()
            }),
    ]
}

/// Knobs, each from an everyday value to one that nobody expects it to stand.
pub fn edges(b: &Board) -> World<'_> {
    let scene = move |k: &[f64]| {
        let sim = Sim::new(&b.c)
            .drive_behind(b.at("J1.v5"), Wave::step(0.0, k[0], 0.0, 1e-4), ohms(k[1]))
            .drive_behind(b.at("J2.vio"), Wave::step(0.0, k[2], 0.0, 1e-4), ohms(0.5))
            .load(b.at("3V3"), ohms(k[3]));
        Story::new("edge", busy(b, sim, &[]), 2.0 * SETTLES, (1.5 * SETTLES, 2.0 * SETTLES))
            .works(b, 1.5 * SETTLES, 2.0 * SETTLES)
            .scene()
    };
    World::new(scene)
        .knob("5V up to", volts(5.0), volts(15.0))
        .knob("a cable with", ohms(0.2), ohms(100.0))
        .knob("VIO up to", volts(3.3), volts(6.0))
        .knob("others hang at 3V3 with", ohms(3.3e3), ohms(1.0))
}

/// Lines that leave the board, and what a hand, a tool or a drop of water can reach.
pub const SIGNALS: &[&str] = &["J2.scl", "J2.int"];
pub const REACHED: &[&str] = &["J1.v5", "J1.gnd", "J2.vio", "J2.int"];

/// Where it lives, by its main supply. (gruenspan-worlds has a car, a truck, and three AA cells in a child's hand.)
pub fn place() -> Surroundings {
    let (rest, zero) = (volts(5.0), volts(0.0));
    let events = vec![
        Event::for_good("an ordinary day", rest).from(rest, rest),
        Event::for_good("a weak port", volts(4.4)).from(rest, zero).source("unchecked: USB, at the end of a cable"),
        Event::for_good("a strong port", volts(5.5)).from(rest, volts(12.0)).source("unchecked: USB type C, the most"),
        Event::passing("a loose plug, for", seconds(0.05), |long, _| vec![(1e-5, 0.0), (1e-5 + long, 0.0)])
            .asks(Asks::ToRecover)
            .from(seconds(1e-4), seconds(0.2))
            .source("our choice"),
        Event::passing("the wrong way round", volts(-5.0), |v, _| vec![(1e-3, v), (0.05, v), (0.051, 0.0)])
            .asks(Asks::ToRecover)
            .from(zero, volts(-10.0))
            .source("our choice: nothing at J1 keeps anybody from it"),
        Event::for_good("a signal's line touches 5 V", rest)
            .to_signals()
            .asks(Asks::ToRecover)
            .from(zero, volts(10.0))
            .source("our choice"),
        Event::joins("something of metal", ohms(0.01))
            .asks(Asks::ToRecover)
            .from(ohms(1e7), ohms(1e-3))
            .source("our choice"),
    ];
    Surroundings {
        name: "a desk".into(),
        rest,
        behind: ohms(0.2),
        events,
        demands: vec![],
        left_out: vec!["static discharge, heat, radio"],
    }
}
