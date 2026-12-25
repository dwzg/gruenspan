//! Where reading ends.
//!
//! Four times running somebody who only reads has done as well as the simulation or better, the last time with [288 right answers of 288](../../../../crates/gruenspan-parts/examples/guess/main.rs). But these were boards of thirty parts, and the usual case. Somewhere a reader must fail: with a larger board, over all tolerances, or with two faults at once. can-node has 161 faults, a car around it, and we know what each fault does. *Dead if* the readers miss nothing there either, or if what they miss harms nobody.
//!
//! Written down before anybody has read, and before anything was played at other tolerances than the usual ones. What single faults do in the middle stands in [the papers](../../papers.md) since long, and I know it, as I know what pairs did when we last played them.
//!
//! **What do they get?** All that the simulation gets: [each part with its model, its tolerances and what it stands](board.md), and [what is done and what is asked](scenes.md). Not our papers, and not the source. So who is wrong has not been told too little. They may calculate on paper, and simulate nothing, neither with a program of ours nor with one of their own.
//!
//! **What are they asked?** Four kinds of things, and each by two readers who know nothing of each other:
//! 1. *one fault*: does it do harm in one of seven scenes, with all values in the middle?
//! 2. *the same at worst*: or in one of seven mixtures of the tolerances: all in the middle, all low, all high, and four by chance? Here only those count that do no harm in the middle.
//! 3. *two faults*, of which each does no harm alone: all pairs that do harm, and three times as many by chance that do not. They are not told how many there are of either.
//! 4. *the car and the truck*: 30 things that happen to a supply. Does the node stand each with all values in the middle, all low, and all high? And how far would it go?
//!
//! **What is harm?** Something that is asked of the node is not met, or a part gets more than it stands. Faults of which the simulation cannot tell are left out. What the fault does to the part that has it does not count.
//!
//! **What is a miss?** There is harm, and the reader says that there is none. The other way round it is a false alarm. That costs time, and harms nobody.
//!
//! The idea is dead if one of these is so:
//! - the two who are asked the same miss together at most 3 of 100 things that do harm, and in no kind more than one of ten (each reader counts for himself: two misses if both miss it);
//! - all that they miss harms nobody: the node does all that is asked, and no part gets more than a tenth beyond what it stands.
//!
//! If it is not dead, reading ends at the kind of which they miss the most, and we look at what these have in common.
//!
//! Our guess: of single faults they miss 3 of 100. At worst, where the middle does no harm, there are ten faults and they miss half. Of the pairs they miss a third. Of the three things that a truck does to the node they miss none, as each is one part and one limit. How far it goes they get right in two of three. So it is not dead, and reading ends at tolerances.
//!
//! **What came of it.** It is dead, by the first rule: of 170 times that there is harm [the readers have missed none](judged.md). Of all 498 answers 496 are right. How far the node goes they say within a quarter in 53 of 58 cases. We were wrong about everything but the truck.
//!
//! There is no fault that does harm only at worst, so the second kind could show nothing but false alarms, and there was none. (And it is 29 things that happen to a supply, not 30.)
//!
//! **The two answers that are wrong are right.** Both readers say that the node gets broken when both lines of the bus touch 16 V: in a word the transceiver feeds the bus into the supply, some 6 V where 3.6 are allowed, from 9.5 V on. By what we gave them that is so. The simulation did not see it, as its node said no word while something happened to it. `places.md` says that it does,
//! and that was our mistake. Played with a word it is 6.0 V, and 3.6 V are reached at 9.5 V. So four of the five wrong distances are right too.
//!
//! And the real transceiver does not do that. Its datasheet allows 1 mA backwards, and our model had no limit. Our papers had long said of another fault that the supply gets 9.24 V, for the same reason, and nobody had asked why. Now the model holds to the datasheet, a guest goes on with what it does while something happens to it, and in the scene with the chafed harness the node says a word.
//! What is here was played before that (commit `d5c63d2`): whoever plays it again gets something else in a few lines.
//!
//! What the readers did not do: of the 38 parts that a fault takes with it their few words name about nine. They were asked for a yes or a no, and for the rest only in passing.
//!
//! `cargo run --release -p can-node --example reads -- book`, `-- play` (minutes), `-- judge <readers>…`
use can_node::scenes::{guest, node, scenes};
use gruenspan::fault::{Fault, sabotage};
use gruenspan::pairs::play;
use gruenspan::prelude::*;
use gruenspan::scene::{Scene, Verdict};
use gruenspan::sim::{Corner, Sim, stands};
use gruenspan_worlds::{car_12v, truck_24v};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;

const HERE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/examples/reads");

fn save(name: &str, text: &str) -> Result<(), String> {
    std::fs::write(format!("{HERE}/{name}"), text).map_err(|e| format!("{name}: {e}"))
}

/// Each part, its model and what it stands, in the words of the simulation, and with names for its pins and nets.
fn book(c: &Circuit) -> Result<String, String> {
    let deck = |corner| Sim::new(c).metered().at(corner).deck(seconds(1e-3), seconds(1e-6));
    let all = [deck(Corner::Middle)?, deck(Corner::Lows)?, deck(Corner::Highs)?];
    let parts: Vec<&str> = c.parts().map(|p| p.path.as_str()).collect();
    // a value that has a tolerance has three words: the middle, the lowest and the highest
    let short = |w: &str| match w.parse::<f64>() {
        Ok(x) if w.len() > 7 => format!("{x:.4e}").replace(".0000e", "e"),
        _ => w.to_string(),
    };
    let lines: Vec<String> = all[0]
        .lines()
        .zip(all[1].lines())
        .zip(all[2].lines())
        .map(|((m, l), h)| {
            let words = m.split(' ').zip(l.split(' ')).zip(h.split(' '));
            let word = |((m, l), h): ((&str, &str), &str)| match m.split_once('=') {
                _ if m == l && m == h => match m.split_once('=') {
                    Some((k, v)) => format!("{k}={}", short(v)),
                    None => short(m),
                },
                Some((k, _)) => {
                    let of = |w: &str| short(w.split_once('=').map_or(w, |w| w.1).trim_end_matches(')'));
                    format!("{k}={{{} | {} | {}}}", of(m), of(l), of(h))
                }
                None => format!("{{{} | {} | {}}}", short(m), short(l), short(h)),
            };
            words.map(word).collect::<Vec<_>>().join(" ")
        })
        .collect();
    // which number has which name
    let mut names: BTreeMap<String, String> = BTreeMap::new();
    let number = |f: Pin| format!("{f:?}").chars().filter(char::is_ascii_digit).collect::<String>();
    for path in &parts {
        for field in [
            "a battery gnd ignition high low shield cathode anode b vin sw cb fb shutdown v33 en pad one two d vcc r loopback canl canh slope",
            "io0 io1 io2 io3 io4 io5 io6 io7 io8 io9 io10 io18 io19 io20 io21",
        ]
        .iter()
        .flat_map(|f| f.split(' '))
        {
            if let Some(pin) = c.pin(&format!("{path}.{field}")) {
                names.insert(number(pin), format!("{path}.{field}"));
            }
        }
    }
    let of = |name: &str| c.pin(name).ok_or(format!("no pin {name}"));
    let nets = [
        ("VBAT_IN", "plug.battery"),
        ("GND", "plug.gnd"),
        ("IGNITION", "plug.ignition"),
        ("CAN_H", "plug.high"),
        ("CAN_L", "plug.low"),
        ("+12V", "converter.ic.vin"),
        ("+3V3", "mcu.ic.v33"),
        ("SW", "converter.ic.sw"),
        ("FB", "converter.ic.fb"),
        ("SHDN", "converter.ic.shutdown"),
        ("CB", "converter.ic.cb"),
        ("EN", "mcu.ic.en"),
        ("BOOT", "mcu.ic.io9"),
        ("TX", "mcu.ic.io10"),
        ("RX", "mcu.ic.io20"),
        ("LED", "mcu.ic.io7"),
        ("LED_K", "mcu.led.anode"),
        ("SLOPE", "bus.ic.slope"),
        ("LEVEL", "mcu.ic.io3"),
        ("EAR", "mcu.ic.io0"),
        ("TWIN", "mcu.ic.io1"),
        ("IO2", "mcu.ic.io2"),
        ("IO8", "mcu.ic.io8"),
        ("END", "bus.end.b"),
        ("DM", "dm.pad"),
        ("DP", "dp.pad"),
    ];
    let nets = nets.into_iter().map(|(n, pin)| Ok((n, of(pin)?))).collect::<Result<Vec<_>, String>>()?;
    let net = |pin: Pin| nets.iter().find(|n| c.joined(n.1, pin)).map_or("nothing", |n| n.0);
    let mut out = String::from(
        "# The board\n\nA node on the CAN bus of a car. Each part as the simulation has it: its pins and the nets they are on, its model in the \
         language of SPICE, and what it stands. In a model the pin's own name is its voltage's name. A value in braces has a tolerance: {in the middle | with all values low | with all values high}; \
         with a mixture each value is at one of its two ends. Of a part without a model there is only the copper: a pad, a plug, or a jumper that is not soldered.\n",
    );
    let t = Sim::new(c)
        .metered()
        .drive(of("plug.battery")?, gruenspan::sim::Wave::Steady(12.6))
        .run(seconds(1e-3), seconds(1e-6))?;
    let limits = stands(&[t], (5e-4, 1e-3)).claims;
    for (id, path) in parts.iter().enumerate() {
        let _ = write!(out, "\n## {path}\n\npins: ");
        let own: Vec<_> = names.values().filter(|n| n.rsplit_once('.').is_some_and(|n| n.0 == *path)).collect();
        let pins = own.iter().map(|n| Ok(format!("{} on {}", n.rsplit('.').next().unwrap_or(""), net(of(n)?))));
        out += &pins.collect::<Result<Vec<_>, String>>()?.join(", ");
        out += "\n\n";
        let mine = |l: &&String| {
            l.split([' ', '(', ')']).take(2).any(|w| {
                let w = w.trim_start_matches(|c: char| c.is_ascii_uppercase());
                w.starts_with(&format!("p{id}_")) || w.starts_with(&format!("m{id}_"))
            })
        };
        for line in lines.iter().filter(mine) {
            // s18 is a pin
            let mut told = String::new();
            let mut word = String::new();
            for ch in line.chars().chain(['\n']) {
                if ch.is_ascii_alphanumeric() || ch == '_' {
                    word.push(ch);
                    continue;
                }
                let name = word.strip_prefix('s').and_then(|n| names.get(n)).and_then(|n| n.rsplit('.').next());
                told += name.unwrap_or(&word);
                word.clear();
                told.push(ch);
            }
            let _ = write!(out, "    {told}");
        }
        for claim in limits.iter().filter(|l| l.path == *path) {
            let what = claim.text.split(": ").next().unwrap_or("");
            if let Some((_, most)) = claim.text.split_once("allowed ") {
                let _ = write!(out, "\n- {what}: allowed {most}");
            }
        }
        out += "\n";
    }
    Ok(out)
}

/// Does `who` have the fault with this name itself?
fn own(name: &str, who: &str) -> bool {
    name.strip_prefix(who).is_some_and(|rest| rest.starts_with(['.', ' ']))
}

/// What did harm: what was asked, by its name, and the parts that got more than they stand. `None`: nobody can tell.
type Harm = Option<BTreeSet<String>>;

fn main() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (c, p) = node();
    match args.first().map(String::as_str) {
        Some("book") => save("board.md", &book(&c)?),
        Some("play") => truth(&c, &p),
        Some("judge") => judge(&args[1..]),
        _ => Err("book, play or judge <readers>…".into()),
    }
}

fn harm(scenes: &[Scene], names: &[String], all: &[Result<Verdict, String>]) -> Harm {
    let mut out = BTreeSet::new();
    let mut told = true;
    for (scene, v) in scenes.iter().zip(all) {
        let Ok(v) = v else {
            told = false;
            continue;
        };
        out.extend(v.unmet.iter().map(|u| {
            let mut one = Verdict::default();
            one.unmet.push(u.clone());
            scene.tell(&one).split(": ").next().unwrap_or("").to_string()
        }));
        out.extend(v.dead.iter().filter(|d| !names.iter().any(|n| own(n, &d.0))).map(|d| format!("part {}", d.0)));
    }
    (told || !out.is_empty()).then_some(out)
}

fn yes(harm: &Harm) -> &str {
    harm.as_ref().map_or("?", |h| if h.is_empty() { "no" } else { "yes" })
}

/// What is so, and with it what is asked.
fn truth(c: &Circuit, p: &can_node::Ports) -> Result<(), String> {
    let faults = c.faults("");
    let usual = scenes(c, p);
    let of = |name: &String| faults.iter().copied().find(|f| f.name(c) == *name).expect("a fault has its name");
    let cases = sabotage(c, &usual, &faults)?.cases;
    let told: Vec<(Vec<String>, Fault)> =
        cases.into_iter().filter(|c| c.noticed().is_some()).map(|c| (c.faults.clone(), of(&c.faults[0]))).collect();

    // in the middle (parked: at its lowest, as the scene has it), and then in seven mixtures
    let one: Vec<Vec<Fault>> = told.iter().map(|t| vec![t.1]).collect();
    let middle: Vec<Harm> = play(c, &usual, &one)?.iter().zip(&told).map(|(v, t)| harm(&usual, &t.0, v)).collect();
    let mut worst: Vec<Harm> = middle.clone();
    for corner in Corner::all(4) {
        let there: Vec<Scene> = scenes(c, p).into_iter().map(|s| s.with(|sim| sim.at(corner))).collect();
        let whole = play(c, &there, &[vec![]])?;
        if harm(&there, &[], &whole[0]) != Some(BTreeSet::new()) {
            return Err(format!(
                "with {corner} nothing is broken, and there is harm: {:?}",
                harm(&there, &[], &whole[0])
            ));
        }
        for ((w, v), t) in worst.iter_mut().zip(play(c, &there, &one)?).zip(&told) {
            *w = match (w.take(), harm(&there, &t.0, &v)) {
                (Some(a), Some(b)) => Some(a.into_iter().chain(b).collect()),
                (a, b) => a.or(b).filter(|x| !x.is_empty()),
            };
        }
    }
    let set = |h: &Harm| h.iter().flatten().cloned().collect::<Vec<_>>().join("; ");
    let (mut asked, mut played) = (String::from("id\tfault\n"), String::from("id\tmiddle\tworst\twhat\tat worst\n"));
    for (n, ((t, m), w)) in told.iter().zip(&middle).zip(&worst).enumerate() {
        let _ = writeln!(asked, "S{:03}\t{}", n + 1, t.0.join(", or the same: "));
        let _ = writeln!(played, "S{:03}\t{}\t{}\t{}\t{}", n + 1, yes(m), yes(w), set(m), set(w));
    }
    save("one.tsv", &asked)?;
    save("one-played.tsv", &played)?;

    // pairs of what does no harm alone: all that do harm, and three times as many by chance that do not
    let found = gruenspan::pairs::pairs(c, &usual, &faults)?;
    let (bad, good): (Vec<_>, Vec<_>) = found
        .all
        .iter()
        .filter(|p| p.wrong.is_empty() || p.wrong.iter().any(|w| w.1.is_some()))
        .partition(|p| !p.wrong.is_empty());
    let name = |p: &gruenspan::pairs::Pair| p.faults.map(|f| f.name(c)).join(" + ");
    // FNV-1a of its name: as good as a dice, and the same tomorrow
    let dice = |p: &gruenspan::pairs::Pair| {
        name(p).bytes().fold(0xcbf29ce484222325u64, |h, b| (h ^ u64::from(b)).wrapping_mul(0x100000001b3))
    };
    let mut good = good;
    good.sort_by_key(|p| dice(p));
    let mut all: Vec<_> = bad.iter().copied().chain(good.into_iter().take(3 * bad.len())).collect();
    all.sort_by_key(|p| dice(p).rotate_left(17));
    let (mut asked, mut played) = (String::from("id\ttwo faults at once\n"), String::from("id\tharm\twhat\n"));
    for (n, pair) in all.iter().enumerate() {
        let what: Vec<_> = pair.wrong.iter().filter_map(|w| Some(format!("{}: {}", w.0, w.1.as_ref()?))).collect();
        let _ = writeln!(asked, "P{:02}\t{}", n + 1, name(pair));
        let is = if what.is_empty() { "no" } else { "yes" };
        let _ = writeln!(played, "P{:02}\t{is}\t{}", n + 1, what.join(" | "));
    }
    save("two.tsv", &asked)?;
    save("two-played.tsv", &played)?;

    let guest = guest(c, p);
    let (mut asked, mut played) = (
        String::from("id\tplace\twhat happens\tas bad as\tthe scale goes to\n"),
        String::from("id\tharm\tholds to\twhat\n"),
    );
    let mut n = 0;
    for place in [car_12v(), truck_24v()] {
        let stay = place.receive(&guest)?;
        for met in &stay.met {
            n += 1;
            let event = place.events.iter().find(|e| e.name == met.event).ok_or("no such event")?;
            let holds = match &met.reach {
                Ok(r) if r.fails.is_some() => format!("{:.4}", r.holds),
                Ok(_) => "end".into(),
                Err(_) => "?".into(),
            };
            let _ = writeln!(asked, "E{n:02}\t{}\t{}\t{}\t{:.4}", stay.place, met.event, met.asked, event.wild);
            let is = if met.wrong.is_some() { "yes" } else { "no" };
            let _ = writeln!(played, "E{n:02}\t{is}\t{holds}\t{}", met.wrong.as_deref().unwrap_or(""));
        }
    }
    save("car.tsv", &asked)?;
    save("car-played.tsv", &played)
}

/// The words of a table by the first of them, without its first line.
fn table(path: &str) -> Result<BTreeMap<String, Vec<String>>, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
    let row = |l: &str| l.split('\t').map(|w| w.trim().to_string()).collect::<Vec<_>>();
    Ok(text.lines().skip(1).map(row).map(|r| (r[0].clone(), r)).collect())
}

/// A reader of single faults writes `id, harm in the middle, how sure, harm at worst, how sure, what`; of pairs `id, harm, how sure, what`; of
/// the car `id, harm, how sure, holds to, how sure, what`.
fn judge(files: &[String]) -> Result<(), String> {
    let played = |name: &str| table(&format!("{HERE}/{name}-played.tsv"));
    let asked = |name: &str| table(&format!("{HERE}/{name}.tsv"));
    let truth: BTreeMap<String, Vec<String>> =
        played("one")?.into_iter().chain(played("two")?).chain(played("car")?).collect();
    let names: BTreeMap<String, Vec<String>> =
        asked("one")?.into_iter().chain(asked("two")?).chain(asked("car")?).collect();
    // asked, right, there is harm, missed, false alarms, sure (90 and more), sure and wrong
    let mut count: BTreeMap<(usize, &str, String), [usize; 7]> = BTreeMap::new();
    let mut add = |kind: (usize, &'static str), who: &str, is: bool, said: bool, sure: f64| {
        for who in [who, "all"] {
            let c = count.entry((kind.0, kind.1, who.to_string())).or_default();
            let sure = sure >= 90.0;
            let add = [true, is == said, is, is && !said, !is && said, sure, sure && is != said];
            c.iter_mut().zip(add).for_each(|(c, a)| *c += usize::from(a));
        }
    };
    let mut far = [0; 2];
    for file in files {
        let who = file.rsplit('/').next().unwrap_or(file).trim_end_matches(".tsv").to_string();
        for (id, said) in table(file)? {
            let is = truth.get(&id).ok_or(format!("{file}: {id}?"))?;
            let bool = |w: &str| match w {
                "yes" => Ok(true),
                "no" => Ok(false),
                _ => Err(format!("{file}, {id}: yes or no, and not {w}")),
            };
            let sure = |w: &str| w.parse::<f64>().map_err(|_| format!("{file}, {id}: how sure is {w}?"));
            let wrong = |kind: &str, is: &str, said: &str, sure: &str, why: &str| {
                if is != said {
                    println!(
                        "- {who}, {kind}, {}: is {is}, said {said} ({sure}). Said: {why}",
                        names[&id][1..].join(", ")
                    );
                }
            };
            match &id[..1] {
                "S" => {
                    if is[1] != "?" {
                        wrong("one fault", &is[1], &said[1], &said[2], &said[5]);
                        add((1, "one fault"), &who, bool(&is[1])?, bool(&said[1])?, sure(&said[2])?);
                    }
                    if is[1] == "no" && is[2] != "?" {
                        wrong("at worst", &is[2], &said[3], &said[4], &said[5]);
                        add((2, "the same at worst"), &who, bool(&is[2])?, bool(&said[3])?, sure(&said[4])?);
                    }
                }
                "P" => {
                    wrong("two faults", &is[1], &said[1], &said[2], &said[3]);
                    add((3, "two faults"), &who, bool(&is[1])?, bool(&said[1])?, sure(&said[2])?);
                }
                _ => {
                    wrong("car and truck", &is[1], &said[1], &said[2], &said[5]);
                    add((4, "car and truck"), &who, bool(&is[1])?, bool(&said[1])?, sure(&said[2])?);
                    if is[2] != "?" {
                        let near = match (is[2].parse::<f64>(), said[3].parse::<f64>()) {
                            (Ok(a), Ok(b)) => a * b > 0.0 && (0.8..=1.25).contains(&(b / a)),
                            _ => is[2] == said[3],
                        };
                        if !near {
                            println!(
                                "- {who}, how far, {}: holds to {}, said {} ({})",
                                names[&id][1..].join(", "),
                                is[2],
                                said[3],
                                said[4]
                            );
                        }
                        far[0] += 1;
                        far[1] += usize::from(near);
                    }
                }
            }
        }
    }
    println!(
        "\n| | who | asked | right | harm | missed | false alarms | sure | sure and wrong |\n|---|---|---|---|---|---|---|---|---|"
    );
    for ((_, kind, who), n) in count {
        println!("| {kind} | {who} | {} |", n.map(|n| n.to_string()).join(" | "));
    }
    println!("\nHow far it goes: {} of {} within a quarter.", far[1], far[0]);
    Ok(())
}
