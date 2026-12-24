//! What if two things are broken?
//!
//! So far everything here broke one thing at a time. can-node has 161 faults, and 53 of them nobody misses in any scene. Most of these the node does not notice either: they sleep. That is no harm, until a second thing breaks. There are two ways in which it may then be one:
//! - **deadly**: neither does harm alone, and both together do;
//! - **blinding**: the second does harm, and alone the node would tell. With the first one there it does not.
//!
//! So for each fault that sleeps: how many more bad faults has the node from then on? (A bad one does harm in a scene, while the program runs and the node says nothing.) The node looks with what is in its firmware (`know.rs`), once with the ignition on and
//! once with it off, and each counts half. Its values are in the middle of their tolerances.
//!
//! Written down before the first run. The idea is dead if one of these is so:
//! - fewer than five bad pairs are news. No news are the two of a guard that `twice.rs` put there twice, and what one could have foretold from the single faults by adding up what each takes from every limit;
//! - whoever adds up foretells nine of ten deadly pairs: then nobody has to play any;
//! - none of the news can be put right: the first of the two is not made to show, or to do no harm, by a change of the firmware, by one part more, or by one that is something else.
//!
//! Our guess: 30 deadly pairs. Nine of them are two of the same guard, and adding up foretells five. The node itself tells of a third of them. Ten pairs blind it, most of them at the ignition's two dividers. The worst fault to sleep on is the ground pin of one guard at the bus, with three deadly partners. After any one fault that sleeps
//! the node has on average one bad fault more than the 7 that it has now.
//!
//! **What came of it**, on 2026-12-24: 48 faults do no harm alone, and 14 of their 1128 pairs do. Nine are two of the same guard, and adding up foretells seven of the 14. The node tells of four. Of the other ten one is news: the bus's low line at the transceiver's ground pin and a closed jumper, by which the resistor burns when the harness is chafed.
//! Three pairs blind the node: plug.high or plug.low open with the jumper closed, and plug.high open with bus.ic.canh at the slope pin. So four are news, and we had asked for five: **the idea is dead by its first rule**. The last of the four even rests on a model that knows nothing of its slope pin. Playing pairs on this board says little that single faults do not.
//!
//! We had guessed the nine and the worst fault to sleep on right, and that the node tells of a third. We were wrong with 30 deadly pairs, with ten that blind it, at the ignition's dividers, and with one bad fault more after any that sleeps: it is 0.6.
//!
//! The first run said that nine pairs blind it. In six of them the first fault cures the second: a coil that is shorted does not mind being open as well. Now what does no harm any more is not counted.
//!
//! **But three of the four have the jumper in them, and that is no fault.** Somebody closes it where the node is the end of the bus, and all that we had played was a node that is not. What came of that is in `neighbours.rs`, the third round. Since then the node also asks whether anybody confirms it, and so it does here: whoever runs this again finds less that is hidden.
//!
//! `cargo run --release -p can-node --example pairs` (`-- blind`: the second kind)
use can_node::inside::{AWAKE, Bus, TOLD, insider, wakes};
use can_node::scenes::{node, scenes};
use can_node_firmware::{inside, know};
use gruenspan::fault::{Fault, sabotage};
use gruenspan::know::{Act, Found, Insider, Knowledge, Look, Step, Way};
use gruenspan::sim::{Corner, Sim};
use std::collections::BTreeMap;

/// What the firmware knows, as gruenspan had learned it.
fn known() -> Knowledge {
    let act = |a: inside::Act| match a {
        inside::Act::PullUp => Act::PullUp,
        inside::Act::PullDown => Act::PullDown,
        inside::Act::High => Act::High,
        inside::Act::Low => Act::Low,
    };
    let step = |s: &inside::Step| Step { act: s.0.map(|(h, a)| (h.into(), act(a))), long: f64::from(s.1) * 1e-6 };
    let last = know::FAULTS.len() - 1;
    let look = |l: &inside::Look| Look {
        fault: l.0.into(),
        situation: l.1.into(),
        ranges: l.2.iter().map(|r| (r.0.into(), r.1.into())).collect(),
        // a whole board hears itself and the others. What the broken ones hear is not in the firmware, and only tells which it is
        talk: (l.0 == 0).then_some([(1, 1); 3]),
    };
    let of = |beyond: bool| know::LOOKS.iter().filter(move |l| (usize::from(l.0) == last) == beyond).map(look);
    Knowledge {
        faults: know::FAULTS[..last].iter().map(|f| f.1.split(" = ").map(String::from).collect()).collect(),
        situations: (0..TOLD.len()).map(|n| n.to_string()).collect(),
        hands: know::HANDS.iter().map(|h| h.to_string()).collect(),
        steps: know::STEPS.iter().map(step).collect(),
        rest: f64::from(know::REST) * 1e-6,
        readings: know::READINGS.iter().map(|r| (r.0.into(), r.1.into())).collect(),
        looks: of(false).collect(),
        beyond: of(true).map(|l| ("beyond".into(), l)).collect(),
        silent: vec![],
        more: vec![],
    }
}

/// With each of these broken at once: in which share of its situations the node runs and notices nothing.
fn quiet<'a>(
    it: &Insider<'a>,
    known: &Knowledge,
    days: &[(Sim<'a>, bool)],
    all: &[Vec<Fault>],
) -> Result<Vec<f64>, String> {
    let way = Way { itself: true, asks: true, awake: AWAKE.to_vec(), told: Some(TOLD.to_vec()) };
    let mut out = vec![];
    for some in all.chunks(100) {
        let benches: Vec<_> = some
            .iter()
            .flat_map(|faults| days.iter().map(move |(sim, _)| (sim, faults)))
            .map(|(sim, faults)| {
                let broken = faults.iter().fold(sim.clone(), |s, f| s.broken(sim.beyond_the_bench(*f)));
                (None, broken, Corner::Middle)
            })
            .collect();
        let seen = it.talk_to(known, &benches, true)?;
        for of in seen.chunks(days.len()) {
            let silent = of.iter().zip(days).filter(|(seen, (_, on))| {
                seen.as_ref().is_some_and(|(read, talk)| {
                    known.found_by(read, *talk, &way, if *on { 1 } else { 4 }).0 == Found::Nothing
                })
            });
            out.push(silent.count() as f64 / days.len() as f64);
        }
    }
    Ok(out)
}

fn main() -> Result<(), String> {
    let start = std::time::Instant::now();
    let (c, p) = node();
    let it = insider(&c, &p);
    if it.mark()? != know::MARK {
        return Err("the firmware knows another circuit: let it learn again".into());
    }
    let known = known();
    let bus = Bus { others: 3.0, metres: 5.0, ..Bus::SHORT };
    let days = [(wakes(&c, &p, 12.4, true, bus), true), (wakes(&c, &p, 12.9, false, bus), false)];
    if quiet(&it, &known, &days, &[vec![]])? != [1.0] {
        return Err("a whole board is called broken".into());
    }
    let (faults, scenes) = (c.faults(""), scenes(&c, &p));
    let name = |f: Fault| f.name(&c);

    if std::env::args().any(|a| a == "blind") {
        // which do harm, and which do none
        let single = sabotage(&c, &scenes, &faults)?;
        let of = |is: bool| -> Vec<Fault> {
            let names = single.cases.iter().filter(|c| c.noticed() == Some(is)).map(|c| &c.faults[0]);
            names.filter_map(|n| faults.iter().copied().find(|f| name(*f) == *n)).collect()
        };
        let (harmless, harmful) = (of(false), of(true));
        let one = |f: &[Fault]| f.iter().map(|f| vec![*f]).collect::<Vec<_>>();
        let (sleeps, bad) = (quiet(&it, &known, &days, &one(&harmless))?, quiet(&it, &known, &days, &one(&harmful))?);
        let asleep: Vec<Fault> = harmless.iter().zip(&sleeps).filter(|s| *s.1 == 1.0).map(|s| *s.0).collect();
        println!("{} harmless, {} of them sleep; {} do harm", harmless.len(), asleep.len(), harmful.len());
        println!("bad alone, {:.1}:", bad.iter().sum::<f64>());
        harmful.iter().zip(&bad).filter(|b| *b.1 > 0.0).for_each(|(f, b)| println!("  {} ({b})", name(*f)));
        let both: Vec<_> = asleep.iter().flat_map(|a| harmful.iter().map(|b| vec![*a, *b])).collect();
        let quiet = quiet(&it, &known, &days, &both)?;
        // it only hides something if there still is harm: many a second fault is cured by the first
        let more: Vec<usize> = (0..both.len()).filter(|n| quiet[*n] > bad[n % harmful.len()]).collect();
        let lots: Vec<_> = more.iter().map(|n| both[*n].clone()).collect();
        let harm = gruenspan::pairs::play(&c, &scenes, &lots)?;
        println!("the node says less of {} of {} pairs. Of these do harm:", more.len(), both.len());
        let mut worst: BTreeMap<String, f64> = BTreeMap::new();
        for ((n, pair), harm) in more.iter().zip(&lots).zip(&harm) {
            let (alone, q) = (bad[n % harmful.len()], quiet[*n]);
            let what: Vec<String> = harm
                .iter()
                .zip(&scenes)
                .filter_map(|(v, s)| match v {
                    Ok(v) if v.held() => None,
                    Ok(v) => Some(format!("{}: {}", s.name, s.tell(v))),
                    Err(e) => Some(format!("{}: nobody can tell, {e}", s.name)),
                })
                .collect();
            if what.is_empty() {
                println!("  (cured: {} by {})", name(pair[1]), name(pair[0]));
                continue;
            }
            *worst.entry(name(pair[0])).or_default() += q - alone;
            let what: String = what.join(" | ").chars().take(260).collect();
            println!("  {} hides {}: {alone} -> {q}. {what}", name(pair[0]), name(pair[1]));
        }
        println!("by the first: {worst:?}\n{:.0} s", start.elapsed().as_secs_f64());
        return Ok(());
    }

    let found = gruenspan::pairs::pairs(&c, &scenes, &faults)?;
    let deadly: Vec<_> = found.deadly().collect();
    let foretold = found.all.iter().filter(|p| p.foretold).count();
    let right = deadly.iter().filter(|p| p.foretold).count();
    println!("{} harmless faults, {} pairs, {} deadly", found.harmless.len(), found.all.len(), deadly.len());
    println!("adding up foretells {foretold}, and {right} of them are");
    println!("{} of which nobody can tell", found.all.iter().filter(|p| !p.wrong.is_empty()).count() - deadly.len());
    let quiet = quiet(&it, &known, &days, &deadly.iter().map(|p| p.faults.to_vec()).collect::<Vec<_>>())?;
    println!("the node says nothing of {:.1} of the deadly ones", quiet.iter().sum::<f64>());
    for (pair, q) in deadly.iter().zip(&quiet) {
        let [a, b] = pair.faults.map(name);
        let what = pair.wrong.iter().filter_map(|w| Some(format!("{}: {}", w.0, w.1.as_ref()?)));
        let what: String = what.collect::<Vec<_>>().join(" | ").chars().take(220).collect();
        println!("  {a} + {b} [{q}{}] {what}", if pair.foretold { ", foretold" } else { "" });
    }
    println!("{:.0} s", start.elapsed().as_secs_f64());
    Ok(())
}
