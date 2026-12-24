//! Can a node that nobody hears find out by asking?
//!
//! Five of the 17 faults that do harm and go unnoticed are wires and pins of the bus that have come loose. On a CAN bus everybody confirms each frame. So a node that is
//! never confirmed could know. But the others may just be asleep. There is somebody who never sleeps: the two resistors at the ends of the bus. They pull its lines together when
//! nobody says a word. Behind a cut wire they are gone, and only what the transceiver has to ground is left, some 35 k and 40 pF (until today its model had no capacitors).
//! So the node may hear its own word go on when it is long over. A CAN controller compares each bit that it says with what it hears, so this costs no part and disturbs nobody.
//!
//! Six ways, from one round of learning. The node has what its own pins tell it, and
//! 1. nothing else, as today;
//! 2. it asks, and the others may be asleep at any time;
//! 3. it asks, and the ignition wakes all: while it is on, somebody is awake;
//! 4. it listens to itself through a whole frame, and asks nobody;
//! 5. both, 3 and 4;
//! 6. and the others tell it whether their ignition is on.
//!
//! Where the others may be asleep, half of the time counts as that. `-- judge`: the same on boards and buses that the node has not learned from.
//!
//! Written down before the first run (only whole boards had been played, to see how long it takes). Asking is dead if one of these is so:
//! - a whole board is called broken, with the others awake or asleep;
//! - something is broken further on (the bus cut, shorted, or somebody says one word for ever), and the node says that it is itself, and does not say that it may be beyond the plug;
//! - with 5 there is less than a quarter of a fault less than with 4: then the resistors do it, and nobody has to be asked;
//! - for one of the ways the judge says something else than gruenspan, by more than a quarter of a fault.
//!
//! What the others tell (6 against 5) is judged alone, by the same quarter.
//!
//! Our guess: 18.0 bad ones, 17.0, 15.0, 13.0, 13.0 and 12.0. So asking for a confirmation is dead by the third rule, and what the others tell of the ignition is worth one fault. With 4 none of the five wires looks like something beyond the plug.
//!
//! **What came of the first round**, on 2026-12-24: reckoned 18.0, 17.0, 15.0, 15.0, 13.75 and 12.75, judged 17.67, 16.25, 14.5, 13.92, 13.0 and 12.0. No false alarm. But with the bus shorted or held further on the node blamed itself alone in 29
//! cases of 40. That is dead by the second rule. The mistake was ours: it had learned how that looks with one battery only. And by the fourth: gruenspan asked whether a fault may go unnoticed, and the judge how often. Between the two we also found that the transceiver's model drew no
//! current from its supply. So with that pin off it still worked, and nobody noticed.
//!
//! **The second round**, with the model mended, all of that learned in each of the six situations, and both asking how often. The rules are the same. Our guess: 16.7, 15.7, 14.2, 12.9, 12.7 and 11.7 bad ones. So whether anybody confirms what it says is worth less than a quarter
//! of a fault, and is dead by the third rule. What the others tell of the ignition is worth one.
//!
//! **What came of it**, on the same day: 16.67 bad ones, 15.67, 14.17, 13.0, 12.83 and 11.83, and the judge says 16.67, 15.83, 14.25, 13.08, 12.92 and 11.92. No false alarm. Whether anybody confirms what it says is worth 0.17 of a fault: dead. What the others tell of the
//! ignition is worth 1.0. By the letter the second rule still fails: with somebody else holding the bus the node blamed itself alone once in 20. It does so by its own pins, before it asks anybody, and as often without asking, so that says nothing against asking. But it is a mistake that is left. So can-node listens to itself, and to what the others say of the ignition: that is the seventh way, added afterwards: 12.0 bad ones, judged 12.08.
//!
//! All this was played before can-node got a second one of three of its guards (`twice.rs`). With them 7.0 bad ones are left of the 12.0, and judged 6.8 of the 12.1.
//!
//! `cargo run --release -p can-node --example neighbours` (`-- judge` also writes what the firmware knows, as `knows.rs` does: it learns the same.)
use can_node::inside::{AWAKE, Bus, TOLD, insider, stuck, wakes};
use can_node::scenes::{node, scenes};
use gruenspan::fault::sabotage;
use gruenspan::know::{Found, Way};
use gruenspan::ohms;
use gruenspan::sim::Corner;
use std::collections::{BTreeMap, BTreeSet};

fn ways() -> [(&'static str, Way); 7] {
    let asks = Way { asks: true, ..Way::default() };
    let sure = Way { awake: AWAKE.to_vec(), ..asks.clone() };
    let both = Way { itself: true, ..sure.clone() };
    let told = Some(TOLD.to_vec());
    [
        ("1 its own pins", Way::default()),
        ("2 asks, all may sleep", asks),
        ("3 asks, the ignition wakes all", sure),
        ("4 listens to itself", Way { itself: true, ..Way::default() }),
        ("5 both", both.clone()),
        ("6 and is told of the ignition", Way { told: told.clone(), ..both }),
        ("7 as it is built: 4, and told of the ignition", Way { itself: true, told, ..Way::default() }),
    ]
}

fn list(all: &BTreeMap<String, f64>) -> String {
    all.iter().map(|(f, share)| format!("{f} ({share:.2})")).collect::<Vec<_>>().join(", ")
}

fn main() -> Result<(), String> {
    let start = std::time::Instant::now();
    let (c, p) = node();
    let it = insider(&c, &p);
    let faults = c.faults("");
    // by which something goes wrong that somebody asks for
    let harm: BTreeSet<String> = sabotage(&c, &scenes(&c, &p), &faults)?
        .cases
        .into_iter()
        .filter(|c| c.noticed() == Some(true))
        .flat_map(|c| c.faults)
        .collect();
    let harmful = |mut all: BTreeMap<String, f64>| {
        all.retain(|f, _| harm.contains(f));
        all
    };

    if !std::env::args().any(|a| a == "judge") {
        let round = it.round(&faults, &[Corner::Lows, Corner::Highs, Corner::Mixed(1)], 20)?;
        let mut last: Option<BTreeMap<String, f64>> = None;
        for (name, way) in ways() {
            let bad = harmful(round.often(&way));
            println!("\n{name}: {:.2} bad ones", bad.values().sum::<f64>());
            match &last {
                None => println!("  {}", list(&bad)),
                Some(first) => {
                    let of = |f: &String| bad.get(f).copied().unwrap_or(0.0);
                    let less = first.iter().filter(|(f, s)| **s - of(f) > 1e-9).map(|(f, s)| (f.clone(), s - of(f)));
                    println!("  less than at first: {}", list(&less.collect()));
                }
            }
            let wires = ["bus.ic.canh open", "bus.ic.canl open", "bus.ic.vcc open", "plug.high open", "plug.low open"];
            for (fault, what) in round.or_beyond(&way).iter().filter(|(f, _)| wires.contains(&f.as_str())) {
                println!("  {fault}, or {}", what.iter().cloned().collect::<Vec<_>>().join(", or "));
            }
            last.get_or_insert(bad);
        }
        println!("\n{:.0} s", start.elapsed().as_secs_f64());
        return Ok(());
    }

    let known = it.learn(&faults, &[Corner::Lows, Corner::Highs, Corner::Mixed(1), Corner::Mixed(2)], 60)?;
    println!("learned in {:.0} s", start.elapsed().as_secs_f64());
    let file = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("firmware/src/know.rs");
    std::fs::write(&file, can_node::inside::for_firmware(&it, &known)?)
        .map_err(|e| format!("{}: {e}", file.display()))?;
    // batteries, keys and buses that it has never seen: a whole board 300 times, each broken one 12 times, and 60 with something broken further on
    let boards = [(9.6, true), (12.4, true), (15.2, true), (10.3, false), (12.9, false), (14.7, false)];
    let buses = [Bus { others: 2.0, metres: 3.0, ..Bus::SHORT }, Bus { others: 7.0, metres: 12.0, ..Bus::SHORT }];
    let mut all = vec![];
    // which fault, whether its ignition is on, and what is broken further on
    let mut who = vec![];
    for (n, names) in known.faults.iter().enumerate() {
        let fault = faults.iter().copied().find(|f| names.contains(&f.name(&c)));
        for round in 0..if n == 0 { 50 } else { 2 } {
            for (i, (battery, on)) in boards.iter().enumerate() {
                let corner = Corner::Mixed(900_000 + 1000 * n as u32 + 6 * round + i as u32);
                all.push((fault, wakes(&c, &p, *battery, *on, buses[(round as usize + i) % 2]), corner));
                who.push((n, *on, None));
            }
        }
    }
    for i in 0..60u32 {
        let (battery, on) = boards[i as usize % 6];
        let what =
            ["the bus is cut further on", "the bus is shorted", "somebody says one word for ever"][i as usize / 20];
        let ends = [120.0, 0.05 + 0.2 * f64::from(i % 5), 60.0][i as usize / 20];
        let sim = wakes(&c, &p, battery, on, Bus { ends: ohms(ends), ..buses[i as usize % 2] });
        let sim = if i / 20 == 2 { stuck(sim, &p) } else { sim };
        all.push((None, sim, Corner::Mixed(990_000 + i)));
        who.push((0, on, Some(what)));
    }
    let seen = it.talk_to(&known, &all, true)?;
    for (name, way) in ways() {
        let (mut alarms, mut whole, mut said, mut wrong) = (0, 0, 0, vec![]);
        let mut quiet: BTreeMap<usize, f64> = BTreeMap::new();
        let mut boards: BTreeMap<usize, f64> = BTreeMap::new();
        let mut further: BTreeMap<&str, BTreeMap<&str, usize>> = BTreeMap::new();
        for ((n, on, what), seen) in who.iter().zip(&seen) {
            *boards.entry(*n).or_default() += 1.0;
            let Some((read, Some(talk))) = seen else { continue };
            let slept = [talk[0], 0, 0];
            let talks = match what {
                Some("the bus is cut further on") => vec![slept],
                _ if way.asks && !*on => vec![*talk, slept],
                _ if way.asks && way.awake.is_empty() => vec![*talk, slept],
                _ => vec![*talk],
            };
            let count = talks.len() as f64;
            for talk in talks {
                let (found, beyond) = known.found_by(read, Some(talk), &way, if *on { 1 } else { 4 });
                if let Some(what) = what {
                    let says = match (&found, beyond.is_empty()) {
                        (Found::Nothing, _) => "nothing",
                        (Found::Unknown, true) => "something is wrong",
                        (Found::Unknown, false) => "beyond the plug",
                        (_, false) => "itself, or beyond the plug",
                        (_, true) => "ITSELF",
                    };
                    *further.entry(what).or_default().entry(says).or_default() += 1;
                } else if *n == 0 {
                    whole += 1;
                    alarms += usize::from(found != Found::Nothing);
                } else {
                    match found {
                        Found::Nothing => *quiet.entry(*n).or_default() += 1.0 / count,
                        Found::OneOf(s) => {
                            said += 1;
                            if !s.contains(n) {
                                wrong.push(known.faults[*n][0].as_str());
                            }
                        }
                        Found::Unknown => {}
                    }
                }
            }
        }
        let shares = quiet
            .iter()
            .flat_map(|(n, q)| known.faults[*n].iter().map(|f| (f.clone(), *q / boards[n])).collect::<Vec<_>>());
        let bad = harmful(shares.collect());
        println!("\n{name}: {:.2} bad ones\n  {}", bad.values().sum::<f64>(), list(&bad));
        println!(
            "  {alarms} false alarms of {whole}; {said} times it said what is wrong, {} times wrongly: {}",
            wrong.len(),
            wrong.join(", ")
        );
        for (what, says) in further {
            println!("  {what}: {says:?}");
        }
    }
    println!("\n{:.0} s", start.elapsed().as_secs_f64());
    Ok(())
}
