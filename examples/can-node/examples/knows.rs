//! Does can-node know what is wrong with it?
//!
//! For each fault it was written down before the first run whether the program would not run at all, whether it would see by its own pins that
//! something is wrong, or whether it would not notice. Then each fault is played on boards it has not learned from: other batteries, other mixtures of
//! tolerances.
//!
//! The idea is dead if one of these is so:
//! - it says once that a whole board is broken;
//! - more than one in ten of what it says does not have the real fault in it;
//! - more suspects are left on average than with a voltmeter at the plug and all pads (see `papers.md`): 7.2.
//!
//! Run it after each change to the circuit or a model: it writes what the firmware knows (`firmware/src/know.rs`). It takes four minutes.
//!
//! What we said was said of the board before it had ears (see `ears.rs`): with `-- deaf` that one is judged. The other ways to know the ignition (see
//! `witness.rs`) are `heard`, `switched` and `once`. For all of these nothing is written. `often` tries each fault on 24 other boards instead of 6.
//!
//! `cargo run --release -p can-node --example knows`
use can_node::inside::{Bus, insider, wakes};
use can_node::scenes::{node, scenes};
use can_node::{CanNode, Ignition, circuit};
use gruenspan::fault::sabotage;
use gruenspan::know::Found;
use gruenspan::sim::Corner;
use std::collections::{BTreeMap, BTreeSet};

const PAPERS: &str = include_str!("../papers.md");

/// Its program does not run.
const SILENT: &str = "input.reverse open, input.surge shorted, input.bulk shorted, converter.ic.gnd open, converter.ic.fb open, \
    converter.ic.vin open, converter.ic.sw open, converter.ic.gnd to fb, converter.ic.fb to shutdown, converter.ic.vin to sw, \
    converter.cin shorted, converter.cin2 shorted, converter.cin3 shorted, converter.coil open, converter.diode shorted, \
    converter.cout shorted, converter.cout2 shorted, converter.divider.high open, converter.divider.high shorted, \
    converter.divider.low open, converter.divider.low shorted, mcu.ic.v33 open, mcu.ic.en open, mcu.ic.gnd open, mcu.ic.io9 to gnd, \
    mcu.ic.io2 open, mcu.small shorted, mcu.bulk shorted, mcu.wait shorted, mcu.pull_en open, mcu.strap2 open, bus.ic.gnd to vcc, \
    bus.small shorted, plug.battery open, plug.gnd open, plug.battery to gnd";

/// It sees that something is wrong, at least with the ignition on or with the ignition off. All others: it does not notice.
const SEEN: &str = "mcu.ic.io8 open, mcu.ic.io9 open, mcu.ic.io10 open, mcu.ic.io20 open, mcu.ic.io3 open, mcu.ic.io1 open, \
    mcu.ic.io7 to io8, mcu.ic.gnd to io10, mcu.ic.io10 to io20, mcu.ic.io3 to io2, mcu.ic.io2 to io1, mcu.strap8 open, \
    mcu.strap9 open, bus.ic.d open, bus.ic.gnd open, bus.ic.vcc open, bus.ic.r open, bus.ic.d to gnd, bus.ic.vcc to r, \
    bus.ic.r to loopback, bus.ic.canl to canh, bus.guard.one to two, bus.guard.one to gnd, bus.quiet shorted, \
    ignition.switch.gate to drain, ignition.pull_up open, ignition.pull_up shorted, level.divider.high open, \
    level.divider.high shorted, level.divider.low open, level.divider.low shorted, level.filter open, level.filter shorted, \
    plug.ignition to high, plug.high to low";

/// What it says alone, and what it says told by its neighbours.
type Answers = (Option<Found>, Option<Found>);

fn main() -> Result<(), String> {
    let start = std::time::Instant::now();
    let way = |ignition| CanNode { ignition, ..CanNode::default() };
    let often = std::env::args().any(|a| a == "often");
    let other = std::env::args().skip(1).find(|a| a != "often").map(|a| match a.as_str() {
        "deaf" => Ok(CanNode::deaf()),
        "heard" => Ok(way(Ignition::SwitchedAndHeard)),
        "switched" => Ok(way(Ignition::MeasuredAndSwitched)),
        "once" => Ok(way(Ignition::Measured)),
        _ => Err(format!("nobody knows {a}")),
    });
    let other = other.transpose()?;
    let old: Vec<String> = {
        let (c, _) = circuit(&CanNode::deaf());
        c.faults("").iter().map(|f| f.name(&c)).collect()
    };
    let (c, p) = other.as_ref().map_or_else(node, circuit);
    let it = insider(&c, &p);
    let faults = c.faults("");
    let known = it.learn(&faults, &[Corner::Lows, Corner::Highs, Corner::Mixed(1), Corner::Mixed(2)], 60)?;
    println!("learned in {:.0} s: {known}", start.elapsed().as_secs_f64());
    if other.is_none() {
        let file = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("firmware/src/know.rs");
        std::fs::write(&file, can_node::inside::for_firmware(&it, &known)?)
            .map_err(|e| format!("{}: {e}", file.display()))?;
    }
    for (net, shows) in known.more.iter().take(8) {
        println!("one more pin at {net} would show {}: {}", shows.len(), shows.join(", "));
    }

    // by which something goes wrong that somebody asks for
    let harm: BTreeSet<String> = sabotage(&c, &scenes(&c, &p), &faults)?
        .cases
        .into_iter()
        .filter(|c| c.noticed() == Some(true))
        .flat_map(|c| c.faults)
        .collect();

    // boards it has never seen: a whole one 300 times, and each broken one 6 times
    let boards = [(9.6, true), (12.4, true), (15.2, true), (10.3, false), (12.9, false), (14.7, false)];
    let buses = [Bus { others: 2.0, metres: 3.0, ..Bus::SHORT }, Bus { others: 7.0, metres: 12.0, ..Bus::SHORT }];
    let mut all = vec![];
    let mut who = vec![];
    for (n, names) in known.faults.iter().enumerate() {
        let fault = faults.iter().copied().find(|f| names.contains(&f.name(&c)));
        let rounds = match (n, often) {
            (0, _) => 50,
            (_, true) => 4,
            (_, false) => 1,
        };
        for round in 0..rounds {
            for (i, (battery, on)) in boards.iter().enumerate() {
                all.push((
                    fault,
                    wakes(&c, &p, *battery, *on, buses[i % 2]),
                    Corner::Mixed(if often { 500_000 } else { 5000 } + 1000 * n as u32 + 6 * round + i as u32),
                ));
                who.push(n);
            }
        }
    }
    let mut outcomes: BTreeMap<usize, Vec<Answers>> = BTreeMap::new();
    for (i, read) in it.ask(&known, &all, true)?.into_iter().enumerate() {
        // alone; and told by the neighbours whether the ignition is on, and what battery they have
        let (battery, on) = boards[i % boards.len()];
        let near = |s: usize| {
            let (from, till) = [(9.0, 11.0), (11.0, 14.0), (14.0, 16.0)][s % 3];
            (s < 3) == on && battery > from - 1.2 && battery < till + 1.2
        };
        let alone = read.as_ref().map(|r| known.found(r, |_| true));
        let told = read.as_ref().map(|r| known.found(r, near));
        outcomes.entry(who[i]).or_default().push((alone, told));
    }

    type Way = fn(&Answers) -> &Option<Found>;
    let ways: [(&str, Way); 2] = [("alone", |o| &o.0), ("told by its neighbours", |o| &o.1)];
    for (name, way) in ways {
        println!("\n## {name}\n");
        let whole = &outcomes[&0];
        let alarms = whole.iter().filter(|o| *way(o) != Some(Found::Nothing)).count();
        println!("a whole board: {alarms} false alarms of {}", whole.len());
        let (mut said, mut wrong, mut unknown, mut left) = (0, vec![], vec![], vec![]);
        let mut lists: BTreeMap<&str, Vec<String>> = BTreeMap::new();
        let (mut right, mut bad, mut there) = (0, vec![], 0);
        let mut shares = vec![];
        for (n, all) in outcomes.iter().filter(|o| *o.0 > 0) {
            for o in all {
                match way(o) {
                    Some(Found::OneOf(s)) if s.contains(n) => {
                        said += 1;
                        left.push(s.iter().map(|s| known.faults[*s].len()).sum::<usize>());
                    }
                    Some(Found::OneOf(s)) => {
                        said += 1;
                        wrong.push(format!("{} taken for {}", known.faults[*n][0], known.faults[s[0]][0]));
                    }
                    Some(Found::Unknown) => unknown.push(known.faults[*n][0].clone()),
                    _ => {}
                }
            }
            let seen = all.iter().any(|o| !matches!(way(o), None | Some(Found::Nothing)));
            let is = if seen {
                "seen"
            } else if all.iter().all(|o| way(o).is_none()) {
                "silent"
            } else {
                "hidden"
            };
            let quiet = all.iter().filter(|o| *way(o) == Some(Found::Nothing)).count() as f64 / all.len() as f64;
            for f in &known.faults[*n] {
                if quiet > 0.0 && harm.contains(f) {
                    shares.push((quiet, f.as_str()));
                }
                let in_list = |list: &str| list.split(", ").any(|x| x.trim() == f);
                let was = if in_list(SILENT) {
                    "silent"
                } else if in_list(SEEN) {
                    "seen"
                } else {
                    "hidden"
                };
                let new = !old.contains(f);
                there += usize::from(!new);
                right += usize::from(was == is && !new);
                if is == "hidden" && harm.contains(f) {
                    bad.push(f.as_str());
                }
                let note = match was == is {
                    _ if new => " (a new part)".into(),
                    true => String::new(),
                    false => format!(" (we said {was})"),
                };
                lists.entry(is).or_default().push(format!("{f}{note}"));
            }
        }
        for (is, list) in &lists {
            let new = list.iter().filter(|l| l.contains("a new part")).count();
            println!("{} {is}, {new} of them with the ears: {}\n", list.len(), list.join(", "));
        }
        println!("{} hidden and harmful: {}\n", bad.len(), bad.join(", "));
        let each: Vec<String> = shares.iter().map(|(share, f)| format!("{f} ({share:.2})")).collect();
        println!(
            "{:.2} bad ones, by the share of boards on which it does not notice: {}\n",
            shares.iter().map(|s| s.0).sum::<f64>(),
            each.join(", ")
        );
        println!("{right} of {there} as we said, of the board before it had ears");
        println!(
            "{said} times it said what is wrong; {} times the real one was not among them: {}",
            wrong.len(),
            wrong.join("; ")
        );
        println!("{} times only that something is: {}", unknown.len(), unknown.join(", "));
        // the voltmeter's guide, for those faults that both of them know
        let guide =
            PAPERS.split("## How to find a fault").nth(1).and_then(|s| s.split("\n## ").next()).unwrap_or_default();
        let leaves: Vec<Vec<&str>> = guide
            .lines()
            .filter_map(|l| l.trim().strip_prefix("- "))
            .filter(|l| !l.starts_with("**"))
            .map(|l| l.split("; ").flat_map(|n| n.split(" or ")).collect())
            .collect();
        let (mut here, mut there) = (vec![], vec![]);
        for (n, all) in outcomes.iter().filter(|o| *o.0 > 0) {
            let sizes = all.iter().filter_map(|o| match way(o) {
                Some(Found::OneOf(s)) => Some(s.iter().map(|s| known.faults[*s].len()).sum::<usize>() as f64),
                _ => None,
            });
            let sizes: Vec<f64> = sizes.collect();
            let leaf = leaves.iter().find(|l| l.iter().any(|name| known.faults[*n].iter().any(|f| f == name)));
            if let (Some(leaf), false) = (leaf, sizes.is_empty()) {
                here.push(sizes.iter().sum::<f64>() / sizes.len() as f64);
                there.push(leaf.len() as f64);
            }
        }
        let mean = |all: &[f64]| all.iter().sum::<f64>() / all.len().max(1) as f64;
        println!(
            "of {} faults that the voltmeter finds too: {:.1} suspects, with the voltmeter {:.1}",
            here.len(),
            mean(&here),
            mean(&there)
        );
        println!("{:.1} suspects left on average", left.iter().sum::<usize>() as f64 / left.len().max(1) as f64);
    }
    println!("\n{:.0} s", start.elapsed().as_secs_f64());
    Ok(())
}
