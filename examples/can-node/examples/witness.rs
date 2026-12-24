//! What is each part of can-node worth as a witness, and how should it get to know the ignition?
//!
//! Since it has ears, two circuits tell it whether the ignition is on: a transistor with five parts around it, which the program asks, and a divider that only listens. The transistor is wrong with an empty
//! battery, and the divider is not. So the divider could do the job, and six parts could go. But that the node notices so much of its ignition input is only because there are two that have to agree.
//!
//! What counts is a fault by which something goes wrong that somebody asks for (`scenes.rs`), and that the node does not notice, though its program runs. "Bad ones", below. There are two questions:
//!
//! 1. `-- ways`: five ways to know the ignition, all with the LED heard. We take the one with the fewest bad ones, and of equals the one with the fewest parts.
//! 2. `-- parts`: with the divider asked and the transistor beside it, what is each part there for? It works, or it is a witness, or a burden, or neither.
//!
//! Written down before the first run. The idea is dead if one of these is so:
//! - all parts that do no job get the same verdict;
//! - the way we take, learned from and judged on boards it has not seen as in `knows.rs`, has more bad ones than the board of today, or calls one of 300 whole boards broken;
//! - the transistor is called a witness, and judged like that the board without it has no more bad ones than with it, or the other way round;
//! - anything that is asked of the node does not hold any more, in its scenes or in the car.
//!
//! Our guesses are below. For the ways: 29 bad ones, 18, 18, 22 and 18, so the second divider wins, with three parts less than today. With an empty battery the first two go wrong and the others do not.
//!
//! `cargo run --release -p can-node --example witness -- ways`
use can_node::inside::insider;
use can_node::scenes::{guest, scenes};
use can_node::{CanNode, Ignition, circuit};
use gruenspan::Block;
use gruenspan::witness::{Court, Verdict};
use gruenspan_worlds::car_12v;

/// Parts that do no job, by us. All others do.
const NEITHER: &str = "converter.cin, converter.cin2, converter.cin3, converter.enable, converter.cout, converter.cout2, mcu.strap9, bus.quiet, \
    bus.end, bus.ends, ignition.filter, ignition.clamp, ignition.divider.low, ignition.pull_up";
/// (The chip has a pull-up of its own that it may switch on, so it does not need the one on the board to ask the transistor.)
const WITNESS: &str = "ignition.divider.high, ignition.switch, ignition";

fn node(ignition: Ignition) -> CanNode {
    CanNode { ignition, ..CanNode::default() }
}

fn main() -> Result<(), String> {
    let start = std::time::Instant::now();
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "ways") {
        use Ignition::*;
        for way in [Switched, SwitchedAndHeard, MeasuredAndSwitched, Measured, MeasuredTwice] {
            let court = Court::new(|c| node(way).build(c), scenes, insider);
            let blind = court.whole()?;
            println!(
                "\n{way:?}: {} parts, {} faults, {} bad ones, {} more that do no harm\n  {}",
                blind.parts,
                blind.faults,
                blind.harmful.len(),
                blind.harmless.len(),
                blind.harmful.iter().map(String::as_str).collect::<Vec<_>>().join(", ")
            );
            let (c, p) = circuit(&node(way));
            for wrong in car_12v().stands(&guest(&c, &p))?.into_iter().flatten() {
                println!("  in the car: {wrong}");
            }
            println!("  {:.0} s", start.elapsed().as_secs_f64());
        }
    }
    if args.iter().any(|a| a == "parts") {
        let one = node(Ignition::MeasuredAndSwitched);
        let court = Court::new(|c| one.build(c), scenes, insider);
        let whole = court.whole()?;
        let (c, _) = circuit(&one);
        let outside = |path: &str| path == "plug" || !path.contains('.');
        let paths = c.parts().map(|p| p.path.clone()).filter(|p| !outside(p));
        let (mut right, mut all) = (0, 0);
        for path in ["ignition".to_string()].into_iter().chain(paths) {
            let worth = court.hear(&whole, &path)?;
            let said = |list: &str| list.split(", ").any(|x| x.trim() == path);
            let guess = match () {
                _ if said(NEITHER) => "neither",
                _ if said(WITNESS) => "a witness",
                _ => "works",
            };
            let is = match worth.verdict {
                Verdict::Works(_) => "works",
                Verdict::Witness => "a witness",
                Verdict::Burden => "a burden",
                Verdict::Neither => "neither",
            };
            all += 1;
            right += usize::from(guess == is);
            let note = if guess == is { String::new() } else { format!("   <- we said: {guess}") };
            println!("{worth}{note}   ({:.0} s)", start.elapsed().as_secs_f64());
        }
        println!("{right} of {all} as we said");
    }
    Ok(())
}
