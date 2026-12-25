//! The test before it leaves the house.
//!
//! Some parts break unnoticed: the board works as on the first day, until the cells are put in the wrong way round. When somebody who was to build two toys read [which these are](../../../crates/gruenspan-parts/examples/page/main.rs), they thought of two tests at once. So let the circuit look for them: the fewest things that one
//! can do to a finished board from outside, with a supply and a meter, that show every fault which sleeps, and that a good board stands. *Dead if* a person with the page in hand finds as few tests that show as much, or if what they need cannot be reached from outside.
//!
//! Written down before there was a tool, and before we had seen what sleeps in can-node:
//!
//! **Which boards?** The torch and the lamp in a child's hand, and can-node in a car.
//!
//! **Which faults?** Those that `gruenspan::page` calls asleep: on an ordinary day nobody notices, and something that happens there shows them. What nobody ever notices is not asked for, and neither is what breaks two guards at once. Apart from that we look at the guards of can-node of which there are two.
//!
//! **What may one do?** Somebody at a bench has a supply from 0 to 30 V that can be clipped on either way round, the resistors 1 ohm, 100 ohm and 10 kohm to put in series with it, a wire, and a meter (1 %, and 1 uA or 1 mV; 10 Mohm). They reach what the board shows: the toys' contacts and the clips for their cells, can-node's plug and
//! the pads on its back. No program runs. One clip is at ground, the other one wherever they like, and two points may be joined. After three seconds, give or take a tenth, they read what the supply gives and the voltage at each point. That is one test.
//!
//! **When does a board pass?** Each reading has limits, from 60 good boards with mixed tolerances, and a tenth of that range and the meter's error on each side.
//!
//! **Who is the judge?** 300 other good boards, and 30 boards with each fault, all with tolerances that nobody has seen. A fault is shown if each of the 30 is found.
//!
//! **Against whom?** Two who do not know what for. They get the board's parts, the list of faults that sleep, with what comes of each, and the same bench. They write down their tests, and the same judge plays them. Limits they do not have to give: they come from the 60 good boards as well.
//!
//! The idea is dead if one of these is so:
//! - fewer than half of the faults on the three boards can be shown from outside;
//! - more than 3 of 300 good boards are called broken, or a good one gets more than its parts stand;
//! - on none of the three boards the tool beats the better one of the two: more faults shown, or as many with fewer tests.
//!
//! Our guess: for the torch two tests, and the persons have the same two. For the lamp three, and one of its faults stays hidden, as nobody can say what a gate does that hangs in the air; the persons miss the transistor that never quite turns on. In can-node a dozen faults or more sleep, and half of them can be shown; the
//! persons find a third. Of its guards that are there twice the capacitors can be told by the time that they take, and the surge stoppers cannot. So the idea lives, on can-node alone.
use can_node::scenes::node;
use gruenspan::fault::Fault;
use gruenspan::proof::Bench;
use gruenspan::{Block, Circuit};

#[path = "../../../crates/gruenspan-parts/examples/hand/toys.rs"]
mod toys;

/// What sleeps, as `gruenspan::page` has found it: in the toys (`examples/page/*.md`), and in can-node with `page::asleep` in `car_12v`.
const TORCH: &[&str] = &["guard.gate to drain", "guard.source to drain", "feeds shorted"];
const LAMP: &[&str] = &[
    "guard.gate open",
    "guard.source to drain",
    "guard.gate to source",
    "guard_r open",
    "guard.gate to drain",
    "feeds shorted",
];
const CAN: &[&str] = &["input.reverse shorted", "ear.filter open", "twin.divider.high shorted"];
/// Of these there are two, so that nobody ever notices that one is gone.
const TWICE: &[&str] = &[
    "input.surge open",
    "input.surge2 open",
    "input.bulk open",
    "input.bulk2 open",
    "bus.guard.one open",
    "bus.guard.two open",
    "bus.guard.gnd open",
    "bus.guard2.one open",
    "bus.guard2.two open",
    "bus.guard2.gnd open",
];

/// The supply's knob, the resistors and the seconds.
const VOLTS: [f64; 22] = [
    1.0, -1.0, 2.0, -2.0, 3.0, -3.0, 4.5, -4.5, 6.0, -6.0, 9.0, -9.0, 12.0, -12.0, 16.0, -16.0, 20.0, -20.0, 25.0,
    -25.0, 30.0, -30.0,
];
const OHMS: [f64; 3] = [1.0, 100.0, 10e3];
const AFTER: f64 = 3.0;

fn faults(c: &Circuit, names: &[&str]) -> Vec<Fault> {
    let all = c.faults("");
    let find = |name: &&str| *all.iter().find(|f| f.name(c) == **name).unwrap_or_else(|| panic!("no fault {name}"));
    names.iter().map(find).collect()
}

fn search(what: &str, c: &Circuit, bench: &Bench, names: &[&str]) -> Result<(), String> {
    let found = bench.search(&faults(c, names), (60, 10))?;
    println!("## {what}\n\n{found}\n");
    for (test, shows) in found.tests.iter().zip(&found.shows) {
        let shows: Vec<_> = shows.iter().map(|n| names[*n]).collect();
        println!("- {}\n  shows {}", bench.says(test), shows.join(", "));
    }
    let hidden: Vec<_> = found.hidden.iter().map(|n| names[*n]).collect();
    println!("- hidden: {}\n", if hidden.is_empty() { "none".into() } else { hidden.join(", ") });
    Ok(())
}

fn main() -> Result<(), String> {
    let which = std::env::args().nth(1).unwrap_or_default();
    let (mut a, mut b) = (Circuit::new(), Circuit::new());
    let torch = toys::Torch { guard: true }.build(&mut a);
    let lamp = toys::Lamp { guard: true }.build(&mut b);
    let toy = |c| Bench::new(c, &VOLTS, &OHMS, AFTER);
    if which == "torch" {
        let bench = toy(&a).reaches("plus", torch.plus).reaches("minus", torch.minus);
        let bench = bench.reaches("contact A", torch.contacts[0]).reaches("contact B", torch.contacts[1]);
        search("The torch", &a, &bench, TORCH)?;
    }
    if which == "lamp" {
        let bench = toy(&b).reaches("plus", lamp.plus).reaches("minus", lamp.minus);
        let bench = bench.reaches("dome A", lamp.domes[0]).reaches("dome B", lamp.domes[1]);
        search("The lamp", &b, &bench, LAMP)?;
    }
    if which == "can" || which == "twice" {
        let (c, p) = node();
        let bench = toy(&c).reaches("BAT", p.plug.battery).reaches("GND", p.plug.gnd);
        let bench = bench.reaches("IGN", p.plug.ignition).reaches("H", p.plug.high).reaches("L", p.plug.low);
        let names = ["EN", "BOOT", "D-", "D+", "3V3"];
        let bench = names.iter().zip(&p.pads).fold(bench, |b, (name, pad)| b.reaches(name, pad.pad));
        search("can-node", &c, &bench, if which == "can" { CAN } else { TWICE })?;
    }
    Ok(())
}
