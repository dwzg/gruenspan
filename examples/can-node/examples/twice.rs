//! Nothing on can-node can tell whether its guards are still there (`weather.rs`: a start of the engine does not show it, and a surge only in a narrow window). Then there could be two of each, and one
//! may be broken. That is old and plain. The question is what it is worth: a witness tells of a fault, a second guard hides it, and nobody will ever know that one of them is gone.
//!
//! Each of the four is tried alone: a second diode behind the first, a second stopper, a second large capacitor, a second pair of diodes at the bus.
//!
//! Written down before the first run. A second one is dead if one of these is so:
//! - with nothing broken something goes wrong that somebody asks for: a claim, one of can-node's seven scenes, or anything that happens in a car with 12 V, with all values in the middle or at either end;
//! - it takes away less than one bad fault. Counted are the faults of the guards that do harm in a scene. The node sees none of them, as it sees none today;
//! - it brings one that was not there.
//!
//! Our guess: the second pair at the bus takes away three, the others one each. The second diode costs 0.7 V, and with that the node tells the battery's voltage too wrong: dead by the first rule. The other three live,
//! and 12.1 bad ones become 7.1, for three parts.
//!
//! **What came of it**, on 2026-12-24: what we had guessed. With two diodes the node reads its battery as 0.7 V emptier than its program thinks. The program could be told, so that is no strong reason, but the volts are gone all the same.
//! The other three are built in, and `neighbours.rs` then reckons 7.0 bad ones, and its judge 6.8.
//!
//! `cargo run --release -p can-node --example twice`
use can_node::scenes::{guest, scenes};
use can_node::{CanNode, circuit};
use gruenspan::fault::{Case, Sabotage, sabotage};
use gruenspan_parts::Twice;
use gruenspan_worlds::car_12v;
use std::collections::BTreeSet;

/// The faults that do harm one day while on all others the node works, and those of which nobody can tell. (Who breaks it at once is noticed.)
fn harm(s: &Sabotage) -> [BTreeSet<String>; 2] {
    // the first scene is an ordinary day
    let works = |c: &&Case| c.scenes.first().is_some_and(|v| v.as_ref().is_ok_and(|v| v.held()));
    let of = |is: Option<bool>| {
        s.cases.iter().filter(works).filter(|c| c.noticed() == is).flat_map(|c| c.faults.clone()).collect()
    };
    [of(Some(true)), of(None)]
}

fn main() -> Result<(), String> {
    let start = std::time::Instant::now();
    let none = Twice::default();
    let tries = [
        ("as it is", (none, false)),
        ("two diodes", (Twice { reverse: true, ..none }, false)),
        ("two stoppers", (Twice { surge: true, ..none }, false)),
        ("two large capacitors", (Twice { bulk: true, ..none }, false)),
        ("two pairs at the bus", (none, true)),
    ];
    let mut before = BTreeSet::new();
    for (name, twice) in tries {
        println!("\n{name}");
        let (c, p) = circuit(&CanNode { twice, ..CanNode::default() });
        for claim in c.check().failed() {
            println!("  asked and not so: {} {}", claim.path, claim.text);
        }
        for wrong in car_12v().stands(&guest(&c, &p))?.into_iter().flatten() {
            println!("  in a car: {wrong}");
        }
        let guards = |f: &String| ["input.", "bus.guard"].iter().any(|g| f.starts_with(g));
        let faults: Vec<_> = c.faults("").into_iter().filter(|f| guards(&f.name(&c))).collect();
        match sabotage(&c, &scenes(&c, &p), &faults) {
            Err(e) => println!("  {e}"),
            Ok(s) => {
                let [harm, unknown] = harm(&s);
                let list = |s: Vec<&String>| s.into_iter().cloned().collect::<Vec<_>>().join(", ");
                if before.is_empty() {
                    println!("  do harm: {}", list(harm.iter().collect()));
                    before = harm.clone();
                }
                println!("  gone: {}", list(before.difference(&harm).collect()));
                println!("  new: {}", list(harm.difference(&before).collect()));
                println!("  nobody can tell: {}", list(unknown.iter().collect()));
            }
        }
    }
    println!("\n{:.0} s", start.elapsed().as_secs_f64());
    Ok(())
}
