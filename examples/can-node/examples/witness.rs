//! What is each part of can-node worth as a witness, and how should it get to know the ignition?
//!
//! Since it has ears, two circuits tell it whether the ignition is on: a transistor with five parts around it, which the program asks, and a divider that only listens. The transistor is wrong with an empty
//! battery, and the divider is not. So the divider could do the job, and six parts could go. But that the node notices so much of its ignition input is only because there are two that have to agree.
//!
//! What counts is a fault by which something goes wrong that somebody asks for (`scenes.rs`), and that the node does not notice, though its program runs. "Bad ones", below. There are two questions:
//!
//! 1. `-- ways`: five ways to know the ignition, all with the LED heard. We take the one with the fewest bad ones, and of equals the one with the fewest parts.
//! 2. `-- parts`: with the divider asked and the transistor beside it (in the second round: with the two dividers), what is each part there for? It works, or it is a witness, or a burden, or neither.
//!
//! Written down before the first run. The idea is dead if one of these is so:
//! - all parts that do no job get the same verdict;
//! - the way we take, learned from and judged on boards it has not seen as in `knows.rs`, has more bad ones than the board of today, or calls one of 300 whole boards broken;
//! - the transistor is called a witness, and judged like that the board without it has no more bad ones than with it, or the other way round;
//! - anything that is asked of the node does not hold any more, in its scenes or in the car.
//!
//! Our guesses are below. For the ways: 29 bad ones, 18, 18, 22 and 18, so the second divider wins, with three parts less than today. With an empty battery the first two go wrong and the others do not.
//!
//! **What came of the first round**, on 2026-12-24: 28 bad ones, 19, 18, 18 and 17, and the second divider won. But the transistor was called neither a witness nor a burden: it showed one bad fault and brought one.
//! Judged on boards the node had not seen there were 17 with it and 18 without. By the third rule that is dead. The mistake was to call a fault noticed or not: a divider that has lost its line looks like an ignition that is off, and
//! that is noticed only while the ignition is on. The run for the parts was ended after seven of them, all neither.
//!
//! **The second round.** Now a bad fault counts by the share of situations in which it goes unnoticed, for gruenspan and for the judge (`knows -- often`, with four times as many boards for each fault, none of which was there before).
//! Less than a quarter of a fault is nothing. Written down before its first run, dead if one of these is so:
//! - all parts of the board we take that do no job get the same verdict;
//! - the way we take has more bad ones than the board of today, judged, or calls one of 300 whole boards broken;
//! - for the transistor or for the second divider, what gruenspan says (witness, burden, neither) is not what the judge says;
//! - anything that is asked of the node does not hold any more.
//!
//! Our guess: the transistor is a burden, by half a fault, and the second divider a witness, by half a fault.
//!
//! **What came of it**, on the same day: just that. Reckoned 24.0 bad ones for the board of before, 19.0 with the transistor beside the divider, 18.5 with the divider alone and 18.0 with two. The judge: 23.9, 18.8, 18.5 and 17.9, and no false
//! alarm. Of the parts 36 of 42 were as we had said. `bus.quiet` is a burden. So was the controller itself: no scene missed it, and without it nobody was left to look. That was a mistake of ours, and is mended.
//!
//! **Later that day** the transceiver's model got its supply current, which it had not drawn. With that `bus.quiet` is neither, as we had said at first (`-- bus.quiet`; the others were not tried again), and the board we took has one bad fault less, `bus.ic.vcc open`. The other ways were not tried again.
//!
//! `cargo run --release -p can-node --example witness -- ways`
use can_node::inside::insider;
use can_node::scenes::{guest, scenes};
use can_node::{CanNode, Ignition, circuit};
use gruenspan::Block;
use gruenspan::witness::{Court, Verdict};
use gruenspan_worlds::car_12v;

/// Parts that do no job, by us. All others do.
const NEITHER: &str = "converter.cin, converter.cin2, converter.cin3, converter.boot, converter.enable, converter.cout, converter.cout2, mcu.strap9, \
    bus.quiet, bus.end, bus.ends, twin.divider.low";
const WITNESS: &str = "twin.divider.high, twin";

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
                "\n{way:?}: {} parts, {} faults, {:.2} bad ones, {} at least now and then, and {} that do no harm\n  {}",
                blind.parts,
                blind.faults,
                blind.bad(),
                blind.harmful.len(),
                blind.harmless.len(),
                blind.harmful.iter().map(|(f, share)| format!("{f} ({share:.2})")).collect::<Vec<_>>().join(", ")
            );
            let (c, p) = circuit(&node(way));
            for wrong in car_12v().stands(&guest(&c, &p))?.into_iter().flatten() {
                println!("  in the car: {wrong}");
            }
            println!("  {:.0} s", start.elapsed().as_secs_f64());
        }
    }
    let only: Vec<&String> = args.iter().filter(|a| !["ways", "parts"].contains(&a.as_str())).collect();
    if args.iter().any(|a| a == "parts") || !only.is_empty() {
        let one = node(Ignition::MeasuredTwice);
        let court = Court::new(|c| one.build(c), scenes, insider);
        let whole = court.whole()?;
        let (c, _) = circuit(&one);
        let outside = |path: &str| path == "plug" || !path.contains('.');
        let paths = c.parts().map(|p| p.path.clone()).filter(|p| !outside(p));
        let (mut right, mut all) = (0, 0);
        let paths = ["twin".to_string()].into_iter().chain(paths);
        for path in paths.filter(|p| only.is_empty() || only.contains(&p)) {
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
