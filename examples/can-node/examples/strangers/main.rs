//! A teacher that is not the examiner.
//!
//! What can-node knows of itself it has learned from the models that also examine it, so an error in them does not show: with the models mended (`../models/main.rs`) it called 15 of 15 whole boards broken. So let
//! somebody else write a second set of models, from the same datasheets and without seeing ours. Then play every verdict with those, and let them examine the device.
//!
//! Written down before anybody has written a model.
//!
//! **Who writes them?** Four who know nothing of each other, of us and of the boards: each gets [a task](task.md), some of the 15 parts that have more to say than a resistor, and their makers' datasheets. They write a
//! model for each in the language of ngspice, with tolerances, and what the part stands. They may try their models on benches of their own. Resistors and ceramic capacitors keep our models, and so do the controller's
//! program, its radio, its ADC, and the car. Our electrolytic capacitors of 22 and 47 uF are among the parts.
//!
//! **What is played?** What `../models/play.rs` plays: 1754 verdicts, both boards as they are now, once [with ours](../models/played-now.tsv) and once [with theirs](played.tsv). For each: is there harm, yes or no?
//!
//! **Whose error is it?** Where the two do not agree, that has a cause: one number, one limit or one behaviour in one part, found by giving single parts the other model. Each cause is held against the datasheet: ours is wrong,
//! theirs is wrong, both are, or the datasheet leaves it open. (It is *wrong* by the same rule as in `../models/main.rs`: beyond the least or the most that is given; more than a third off where only a typical value is; or nothing
//! where the datasheet has a number that matters here.) A model of theirs that finds no solution is mended by whoever wrote it, who is told only that, and on which bench.
//!
//! **What is the exam?** The firmware as it is, taught with our models, looks by its own pins at 300 whole boards and at 12 boards for each of the 165 faults. None of these it has seen, and the batteries, buses and tolerances are the same
//! for both sets. It does *as well* with theirs if it calls no more than 3 of the 300 broken, names a wrong part in no more than one of a hundred times, and leaves no more than one fault more that does harm unnoticed.
//!
//! The idea is dead if one of these is so:
//! - no verdict differs, and the device does as well with theirs;
//! - verdicts differ, but none of the causes is an error of ours: then a second set costs a lot and says nothing about the first.
//!
//! Our guess: 60 of the 1754 verdicts differ, for some eight causes: three times ours is wrong, three times theirs, and twice the datasheet leaves it open. Most are limits that one has entered and the other has not. In the exam it calls 30 of the 300
//! whole boards broken, mostly for the LED and for what leaks at the dividers, and names a wrong part 3 times in a hundred. So the device does not do as well, and the idea is not dead.
//!
//! **What came of it.** It is not dead: 160 of the 1754 verdicts differ, for [eleven causes](causes.tsv), and five of these are errors of ours. We judged them by the datasheets, wrote it down, and then asked [somebody who was not told whose
//! model is whose](judge.md): they said the same of all eleven.
//!
//! | whose error | causes | verdicts |
//! |---|---|---|
//! | ours | 5 | 15 |
//! | ours, but seen only as the bench ends too soon | (the first of these five) | 123 |
//! | theirs | 3 | 6 |
//! | the datasheet leaves it open | 3 | 16 |
//!
//! The 123 are one line of a datasheet: a surge stopper stands off 30 V for good. Our scene with the surge ends 7 ms after it, when the bulk capacitors still hold 34 V, and that counted as for good. A scene can say now that it only ebbs away. What is left are two boards
//! in a truck whose battery is full, 31.2 V. [With our models mended](mended.tsv) 15 verdicts have changed from what they were, each for one of the five causes.
//!
//! So of 60 that we had guessed it was 160, of eight causes eleven; five times ours, where we had said three. And two of the five were on our own list of what is missing, where they did no good.
//!
//! **The exam.** With ours the device calls none of 300 whole boards broken, and never names a wrong part, in 531 times. With theirs it calls 246 of 300 broken, all for what it reads at IO4, and names a wrong part 15 times in 479. We had guessed 30. At IO4 hangs the light.
//!
//! - 214 of the 246: while the light is off nobody holds the line, so what a pin leaks says what is read there. Ours leaked to ground, always, and the device had learned that a healthy board reads 0. The datasheet does not say which way.
//! - 108 of them, 32 only for that: a twelfth cause, which no verdict had shown. The device pulls at the light's line and reads what the LED holds at some 40 uA. Its datasheet has one point, at 20 mA. From there down one of us had taken 2 ohm in series and the other 8, and that is 0.1 V.
//!
//! **Once more, after the mending**, when the device had learned itself again, with ours leaking either way: 0 of 300 with ours. With theirs 115 of 300, and all of these for the LED: without theirs it is 0 of 60 (`alarms`, and once by hand). It names a wrong part 24 times in 803, with three faults, all
//! at the transceiver. The LED stays as it is. Nobody can say who is right, and to choose what the examiner likes would only look like knowledge.
//!
//! How many harmful faults it does not notice says nothing with theirs: by their models as first played, nearly every fault was harmful, for the 123 of above.
//!
//! We were wrong about the cause twice before we looked at the voltages: first we had put all of it down to the leak, and then a switch that was to turn the leak off did not do that in their model.
//!
//! Two errors in the engine came to light before anything could be played: it took a node inside a model for a net of the board, and ngspice gave up where a pin floats between two diodes. Until these were mended first all and then 47 verdicts were missing. We mended them after we had
//! seen that, and no model of theirs was touched.
//!
//! What it does not say: whoever wrote these models, ours, and judged them is one kind of AI. Where both sets are wrong in the same way nobody sees it. And after the mending ours are no longer strange to theirs in five points, so a second exam with the same examiner says less than the first.
//!
//! `cargo run --release -p can-node --example strangers -- play`, `-- mended`, `-- exam` (up to an hour each)
#[path = "../models/play.rs"]
mod play;

use can_node::inside::{Bus, insider, wakes};
use can_node::{CanNode, circuit};
use can_node_firmware::inside::{Act as Does, Found, found};
use can_node_firmware::know::{FAULTS, HANDS, READINGS, REST, STEPS};
use gruenspan::know::{Act, Knowledge, Step};
use gruenspan::models::Models;
use gruenspan::sim::Corner;
use std::collections::{BTreeMap, BTreeSet};

const HERE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/examples/strangers");
const OURS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/examples/models/played-now.tsv");

fn main() -> Result<(), String> {
    let all: Vec<String> = std::env::args().skip(1).collect();
    let theirs = Models::read(format!("{HERE}/theirs"))?;
    match all.first().map(String::as_str) {
        Some("play") => {
            // or only with these of theirs, and what is not as it is with ours, or what a file with such lines (`@file`) says
            let (files, names): (Vec<&str>, Vec<&str>) =
                all[1..].iter().map(String::as_str).partition(|a| a.starts_with('@'));
            let unlike = || match files.first() {
                Some(f) => first_three(&f[1..]),
                None => unlike(),
            };
            let (with, to, only) = if names == ["all"] {
                (theirs, format!("{}/played-all.tsv", std::env::temp_dir().display()), Some(unlike()?))
            } else if names.is_empty() {
                (theirs, format!("{HERE}/played.tsv"), None)
            } else {
                let to = format!("{}/played-{}.tsv", std::env::temp_dir().display(), names.join("-"));
                (theirs.only(&names), to, Some(unlike()?))
            };
            let told = play::played(&CanNode::default(), &with, only.as_ref())?;
            std::fs::write(&to, told).map_err(|e| format!("{to}: {e}"))?;
            println!("{to}");
            Ok(())
        }
        // with ours, after what theirs has shown us
        Some("mended") => {
            let told = play::played(&CanNode::default(), &Models::default(), None)?;
            std::fs::write(format!("{HERE}/mended.tsv"), told).map_err(|e| e.to_string())
        }
        // both boards whole, with all of theirs or with these: does it find a solution?
        Some("whole") => {
            let names: Vec<&str> = all[1..].iter().map(String::as_str).collect();
            let with = if names.is_empty() { theirs } else { theirs.only(&names) };
            println!("{}", play::whole(&CanNode::default(), &with)?);
            Ok(())
        }
        Some("exam") => {
            exam("ours", &Models::default(), &format!("{HERE}/mended.tsv"), false)?;
            exam("theirs", &theirs, &format!("{HERE}/played.tsv"), false)
        }
        // 60 whole boards for each part of theirs alone: which one does the device not know?
        Some("alarms") => {
            exam("ours", &Models::default(), &format!("{HERE}/mended.tsv"), true)?;
            for name in theirs.names() {
                exam(name, &theirs.only(&[name]), OURS, true)?;
            }
            Ok(())
        }
        _ => Err("play, mended, whole, exam or alarms".into()),
    }
}

/// Board, scene and fault of each line.
fn first_three(path: &str) -> Result<BTreeSet<String>, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
    Ok(text.lines().map(|l| l.split('\t').take(3).collect::<Vec<_>>().join("\t")).collect())
}

/// Board, scene and fault of all verdicts that are not the same with ours and with theirs.
fn unlike() -> Result<BTreeSet<String>, String> {
    let read = |path: &str| -> Result<BTreeSet<String>, String> {
        let text = std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
        Ok(text.lines().map(|l| l.split('\t').take(4).collect::<Vec<_>>().join("\t")).collect())
    };
    let (ours, theirs) = (read(OURS)?, read(&format!("{HERE}/played.tsv"))?);
    Ok(ours.symmetric_difference(&theirs).filter_map(|l| Some(l.rsplit_once('\t')?.0.to_string())).collect())
}

/// The firmware looks at boards that it has not learned from, with these models.
fn exam(whose: &str, models: &Models, played: &str, alarms_only: bool) -> Result<(), String> {
    let (mut c, p) = circuit(&CanNode::default());
    c.play_with(models)?;
    let c = c;
    let it = insider(&c, &p);
    // what the firmware does, and where it looks
    let act = |a: Does| match a {
        Does::PullUp => Act::PullUp,
        Does::PullDown => Act::PullDown,
        Does::High => Act::High,
        Does::Low => Act::Low,
    };
    let step = |s: &can_node_firmware::inside::Step| Step {
        act: s.0.map(|(pin, a)| (usize::from(pin), act(a))),
        long: f64::from(s.1) * 1e-6,
    };
    let does = Knowledge {
        faults: vec![],
        situations: vec![],
        hands: HANDS.iter().map(|h| h.to_string()).collect(),
        steps: STEPS.iter().map(step).collect(),
        rest: f64::from(REST) * 1e-6,
        readings: READINGS.iter().map(|r| (usize::from(r.0), usize::from(r.1))).collect(),
        looks: vec![],
        beyond: vec![],
        silent: vec![],
        more: vec![],
    };
    let boards = [(9.6, true), (12.4, true), (15.2, true), (10.3, false), (12.9, false), (14.7, false)];
    let buses =
        [Bus { others: 2.0, metres: 3.0, ..Bus::SHORT }, Bus { others: 7.0, metres: 12.0, end: true, ..Bus::SHORT }];
    let faults = c.faults("");
    let names: Vec<Vec<&str>> = FAULTS.iter().map(|f| f.1.split(" = ").collect()).collect();
    let mut all = vec![];
    let mut who = vec![];
    // the last one is what may be broken beyond the plug
    for (n, names) in names.iter().enumerate().take(if alarms_only { 1 } else { names.len() - 1 }) {
        let fault = faults.iter().copied().find(|f| names.contains(&f.name(&c).as_str()));
        if n > 0 && fault.is_none() {
            return Err(format!("nobody knows {names:?}"));
        }
        for round in 0..if alarms_only {
            10
        } else if n == 0 {
            50
        } else {
            2
        } {
            for (i, (battery, on)) in boards.iter().enumerate() {
                let corner = Corner::Mixed(700_000 + 1000 * n as u32 + 6 * round + i as u32);
                all.push((fault, wakes(&c, &p, *battery, *on, buses[(round as usize + i) % 2]), corner));
                who.push(n);
            }
        }
    }
    let seen = it.ask(&does, &all, true)?;
    // by which something goes wrong in one of the node's own scenes
    let text = std::fs::read_to_string(played).map_err(|e| format!("{played}: {e}"))?;
    let harm: BTreeSet<&str> = text
        .lines()
        .map(|l| l.split('\t').collect::<Vec<_>>())
        .filter(|l| l[0] == "can-node" && l[3] == "yes")
        .map(|l| l[2])
        .collect();
    let (mut whole, mut alarms, mut said, mut wrong, mut strange) = (0, 0, 0, vec![], 0);
    let mut quiet: BTreeMap<usize, f64> = BTreeMap::new();
    let mut unlike: BTreeMap<String, usize> = BTreeMap::new();
    for (n, read) in who.iter().zip(&seen) {
        let Some(read) = read else {
            whole += usize::from(*n == 0);
            alarms += usize::from(*n == 0);
            continue;
        };
        let mut look = [0i16; READINGS.len()];
        look.iter_mut().zip(read).for_each(|(to, r)| *to = *r as i16);
        match (found(&look), *n) {
            (is, 0) => {
                whole += 1;
                alarms += usize::from(is != Found::Nothing);
                if is != Found::Nothing {
                    *unlike.entry(blames(&look)).or_default() += 1;
                }
            }
            (Found::Nothing, n) => *quiet.entry(n).or_default() += 1.0 / 12.0,
            (Found::OneOf(s), n) => {
                said += 1;
                if !s.has(n as u8) {
                    wrong.push(names[n][0]);
                }
            }
            (Found::Unknown, _) => strange += 1,
        }
    }
    let bad: Vec<(&str, f64)> =
        quiet.iter().flat_map(|(n, q)| names[*n].iter().map(|f| (*f, *q))).filter(|(f, _)| harm.contains(f)).collect();
    println!("\n## {whose}\n\n{alarms} of {whole} whole boards called broken: {unlike:?}");
    if alarms_only {
        return Ok(());
    }
    println!("{said} times it said what is wrong, {} times wrongly: {}", wrong.len(), wrong.join(", "));
    println!("{strange} times only that something is");
    let list: Vec<String> = bad.iter().map(|(f, q)| format!("{f} ({q:.2})")).collect();
    println!("{:.2} harmful ones unnoticed: {}", bad.iter().map(|b| b.1).sum::<f64>(), list.join(", "));
    Ok(())
}

/// Which readings do not fit the whole board that it looks the most like: the pin, and the step of the look.
fn blames(look: &[i16; READINGS.len()]) -> String {
    let whole = can_node_firmware::know::LOOKS.iter().filter(|l| l.0 == 0);
    let out = |l: &can_node_firmware::inside::Look| -> Vec<usize> {
        (0..READINGS.len()).filter(|i| look[*i] < l.2[*i].0 || look[*i] > l.2[*i].1).collect()
    };
    let least = whole.map(out).min_by_key(Vec::len).unwrap_or_default();
    least
        .iter()
        .map(|i| format!("{}@{}", HANDS[usize::from(READINGS[*i].1)], READINGS[*i].0))
        .collect::<Vec<_>>()
        .join(" ")
}
