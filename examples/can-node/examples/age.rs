//! What goes first when can-node gets old?
//!
//! Makers test how their parts get old: so many hours, hot and with all the voltage they stand, and they say how far a value may go until then. That is the end of one *life* here ([`Quantity::drifts`](gruenspan::Quantity::drifts)).
//! Then a value may lie anywhere within its tolerance and as far beyond. Two lives are twice as far: nobody says that, it is a straight line through one point.
//!
//! What we knew before the first run: of the 45 parts that do something, 34 have such a number, all resistors and capacitors and the coil. No chip, no diode and no surge stopper has one. So the rule in the concept (dead if no datasheet gives enough numbers) is met for the first, and for the others nobody can tell. And to have that number the electrolytic
//! capacitors had to get a resistance, which they had not had. That alone broke an input for trucks that we had called good (`CarInput::for_24v`).
//!
//! Written down before the first run. The idea is dead if one of these is so:
//! - up to two lives nothing goes wrong that goes well with a new board: not in the scenes, not in the car, and the node does not call itself broken either;
//! - what goes wrong is only what a board does whose values are half as far again from the middle as they may be, without any age (`Corner::Beyond`);
//! - for the part that goes first nobody can say within a factor of ten how many years a life is, at a given temperature.
//!
//! Our guess: in the scenes the gap goes first, at 2 lives, by the two electrolytic capacitors, and at 1 all is well. They are there twice against a broken one, but both get old together: from half a life on a node with one of them broken no longer stands the gap. The node is the first to notice, and is wrong: after one life one whole board in 20 calls itself broken, after two one in 4,
//! by the capacitors of its filters. At 40 degrees a life of the electrolytic ones is 20 years, and at 70 it is 2 and a half.
//!
//! **First round.** A new board failed in a scene that ended before its slow filter was done; the scene is longer now, and all that follows is with that. Nothing goes wrong up to one life. At one and a half the supply of the controller falls into the gap, and it starts a bit late.
//! The node calls itself broken much earlier: 27 of 240 whole boards after half a life, 67 after one. So the idea is alive by the first two rules. But a life is no time: a test at 125 degrees is another than one at 70, and a board has parts of both. So there is a
//! second round, with years.
//!
//! Its rules and guesses, written down before it ran. Chemi-Con says that an electrolytic capacitor lasts twice as long for every 10 degrees less, but 15 years at most, and Murata has an example with 8 degrees for ceramic ones. For resistors and the coil nobody says anything: they are as after their test, once 1000 hours are over.
//! Not in it is that ceramic capacitors lose a bit with the logarithm of time: Samsung draws that without a number.
//! It is dead if one of these is so:
//! - within 15 years at 70 degrees nothing goes wrong: not in the scenes, not with one of the two capacitors broken, and the node does not call itself broken;
//! - as many new boards call themselves broken whose values are half as far again from the middle: then this is not about age, but about a node that trusts its tolerances too much.
//!
//! Our guess: at 40 degrees nothing goes wrong in 15 years, and at 70 the gap does after 4. With one of the capacitors broken it does after 8 years at 40 degrees and after 1.5 at 70. The node calls itself broken by its resistors, in one board of 20, from the first year on and then no more often.
//!
//! **What came of it**, with two capacitors of 22 uF at the input, as the node had them then: by the first rule it is alive. At 40 degrees nothing goes wrong in 15 years. At 70 the gap does from the 4th on, as guessed, and with one of the capacitors broken from the 1st. At 40 degrees that is from the 2nd on, and we had guessed the 8th.
//! By the second rule what the node makes of itself is dead: 76 of 240 old boards call themselves broken (15 years at 70 degrees), and 123 new ones with values half as far again. And it is not the resistors, as we had guessed: these alone do nothing, and the ceramic capacitors all of it. The rule was meant for this half only, and says so nowhere. We take it
//! for that, as the gap has nothing to do with it: with such new boards no scene goes wrong.
//!
//! With 47 uF (`-- larger`) one capacitor may be broken for 15 years at 40 degrees, and for 3 at 70. can-node has these now, so all else here says something better today.
//!
//! `cargo run --release -p can-node --example age`, and `-- scenes`, `-- node` for the second round, and `-- larger`
use can_node::inside::{AWAKE, Bus, TOLD, insider, wakes};
use can_node::scenes::{gap, guest, node, scenes};
use can_node::{CanNode, Ports};
use can_node_firmware::{inside, know};
use gruenspan::know::{Act, Found, Knowledge, Look, Step, Way};
use gruenspan::pairs::play;
use gruenspan::scene::Scene;
use gruenspan::sim::{Corner, Sim};
use gruenspan::{Age, Block, Circuit};
use gruenspan_parts::Capacitor;
use gruenspan_worlds::car_12v;
use std::collections::{BTreeMap, BTreeSet};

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

const AGES: [f64; 6] = [0.0, 0.5, 1.0, 1.5, 2.0, 3.0];

fn main() -> Result<(), String> {
    let start = std::time::Instant::now();
    match std::env::args().nth(1).as_deref() {
        Some("scenes") => in_years()?,
        Some("node") => of_itself()?,
        Some("larger") => larger()?,
        _ => in_lives()?,
    }
    println!("{:.0} s", start.elapsed().as_secs_f64());
    Ok(())
}

/// What goes wrong in each of these.
fn wrong(c: &Circuit, all: Vec<Scene>) -> Result<Vec<Option<String>>, String> {
    let played = play(c, &all, &[vec![]])?.remove(0);
    let tell = |(v, s): (Result<_, String>, &Scene)| match v {
        Ok(v) if gruenspan::scene::Verdict::held(&v) => None,
        Ok(v) => Some(s.tell(&v)),
        Err(e) => Some(format!("nobody can tell: {e}")),
    };
    Ok(played.into_iter().zip(&all).map(tell).collect())
}

const YEARS: [f64; 9] = [0.0, 1.0, 2.0, 3.0, 4.0, 6.0, 8.0, 11.0, 15.0];

fn in_years() -> Result<(), String> {
    let (c, p) = node();
    let corners = Corner::all(8);
    let broken = c.faults("input.bulk").into_iter().find(|f| f.name(&c) == "input.bulk open").expect("it is there");
    for (degrees, years) in [40.0, 55.0, 70.0].iter().flat_map(|d| YEARS.map(|y| (*d, y))) {
        if years > 0.0 || degrees == 40.0 {
            let age = Age::Years(years, degrees);
            let all = corners
                .iter()
                .flat_map(|at| scenes(&c, &p).into_iter().map(move |s| s.with(|sim| sim.at(*at).aged("", age))));
            let all: Vec<Scene> = all.collect();
            let names: Vec<String> = all.iter().map(|s| s.name.clone()).collect();
            let mut by = BTreeMap::<String, usize>::new();
            for (name, _) in names.into_iter().zip(wrong(&c, all)?).filter(|w| w.1.is_some()) {
                *by.entry(name).or_default() += 1;
            }
            let alone = corners.iter().map(|at| gap(&c, &p).with(|sim| sim.at(*at).aged("", age)).set(broken));
            let alone = wrong(&c, alone.collect())?.iter().flatten().count();
            println!(
                "{degrees} degrees, {years} years: {by:?}; with one of the two broken the gap in {alone} of {}",
                corners.len()
            );
        }
    }
    Ok(())
}

/// Do larger capacitors at the input last longer? The maker has 33 and 47 uF as wide as this one, but 2 mm higher.
fn larger() -> Result<(), String> {
    let corners = Corner::all(8);
    for uf in [22.0, 33.0, 47.0] {
        let mut c = Circuit::new();
        for path in ["input.bulk", "input.bulk2"] {
            c.instead(path, Capacitor::electrolytic(uf * 1e-6, 63.0));
        }
        let p = CanNode::default().build(&mut c);
        let broken = c.faults("input.bulk").into_iter().find(|f| f.name(&c) == "input.bulk open").expect("it is there");
        let new: Vec<_> =
            corners.iter().flat_map(|at| scenes(&c, &p).into_iter().map(|s| s.with(|sim| sim.at(*at)))).collect();
        let new = wrong(&c, new)?.into_iter().flatten().count();
        let car = car_12v().stands(&guest(&c, &p))?.into_iter().flatten().collect::<Vec<_>>();
        println!("{uf} uF: new, {new} scenes go wrong, and in the car {car:?}");
        for degrees in [40.0, 70.0] {
            let gaps = YEARS
                .iter()
                .flat_map(|years| corners.iter().flat_map(move |at| [(years, at, false), (years, at, true)]));
            let all = gaps.map(|(years, at, one)| {
                let gap = gap(&c, &p).with(|sim| sim.at(*at).aged("", Age::Years(*years, degrees)));
                if one { gap.set(broken) } else { gap }
            });
            let seen = wrong(&c, all.collect())?;
            let count = |n: usize, one: usize| {
                (0..corners.len()).filter(|k| seen[(n * corners.len() + k) * 2 + one].is_some()).count()
            };
            let row = |one| (0..YEARS.len()).map(|n| count(n, one).to_string()).collect::<Vec<_>>().join(" ");
            println!(
                "  {degrees} degrees, gaps of {} by years {YEARS:?}: both {}, one broken {}",
                corners.len(),
                row(0),
                row(1)
            );
        }
    }
    Ok(())
}

/// Each with what is old.
type Old = (&'static str, Vec<(String, Age)>, bool);

fn of_itself() -> Result<(), String> {
    let (c, p) = node();
    let says = Sim::new(&c).ageing();
    let only = |what: &str| -> Vec<(String, Age)> {
        let mine = says.iter().filter(|s| s.1.iter().any(|t| t.contains(what)));
        mine.map(|s| (s.0.to_string(), Age::Lives(1.0))).collect()
    };
    let all = |age| vec![(String::new(), age)];
    let days: Vec<Old> = vec![
        ("new", vec![], false),
        ("new, and half as far again", vec![], true),
        ("only the resistors, after their test", only("UNI-ROYAL"), false),
        ("only the ceramic ones, after their test", only("X7R"), false),
        ("only the electrolytic ones, after their test", only("RVT"), false),
        ("15 years at 40 degrees", all(Age::Years(15.0, 40.0)), false),
        ("1 year at 70 degrees", all(Age::Years(1.0, 70.0)), false),
        ("5 years at 70 degrees", all(Age::Years(5.0, 70.0)), false),
        ("15 years at 70 degrees", all(Age::Years(15.0, 70.0)), false),
    ];
    for (what, old, beyond) in days {
        println!("{what}: {}", alarms(&c, &p, &old, beyond)?);
    }
    Ok(())
}

fn in_lives() -> Result<(), String> {
    let (c, p) = node();
    let says = Sim::new(&c).ageing();
    let silent: Vec<&str> = says.iter().filter(|s| s.1.is_empty()).map(|s| s.0).collect();
    println!("{} parts, of {} nobody says how they age: {}", says.len(), silent.len(), silent.join(", "));

    // the scenes, by age and by where the values lie
    let corners: Vec<Corner> = Corner::all(8);
    let names: Vec<String> = scenes(&c, &p).iter().map(|s| s.name.clone()).collect();
    let mut first: BTreeMap<(usize, usize), f64> = BTreeMap::new();
    let beyond: Vec<Corner> = (0..8).map(Corner::Beyond).collect();
    let days = AGES.iter().map(|age| (*age, &corners)).chain([(0.0, &beyond)]);
    for (age, corners) in days {
        let all = corners.iter().flat_map(|at| {
            scenes(&c, &p).into_iter().map(move |s| s.with(|sim| sim.at(*at).aged("", Age::Lives(age))))
        });
        let seen = wrong(&c, all.collect())?;
        let what = if *corners == beyond { "new, and half as far again".into() } else { format!("{age} lives") };
        println!("{what}: {} of {} go wrong", seen.iter().flatten().count(), seen.len());
        let mut told = BTreeSet::new();
        for (n, seen) in seen.iter().enumerate().filter_map(|(n, s)| Some((n, s.as_ref()?))) {
            let (at, scene) = (n / names.len(), n % names.len());
            if *corners != beyond {
                first.entry((scene, at)).or_insert(age);
            }
            if told.insert(scene) {
                println!("  {} ({:?}): {}", names[scene], corners[at], seen.chars().take(200).collect::<String>());
            }
        }
    }

    // which part it is: alone old, or alone new
    let mut asked = BTreeSet::new();
    for ((scene, at), age) in first.iter().filter(|f| *f.1 > 0.0) {
        if !asked.insert(*scene) {
            continue;
        }
        let with = |who: &str, others: f64| {
            let mine = if others > 0.0 { 0.0 } else { *age };
            scenes(&c, &p)
                .remove(*scene)
                .with(|sim| sim.at(corners[*at]).aged("", Age::Lives(others)).aged(who, Age::Lives(mine)))
        };
        let who: Vec<&str> = says.iter().filter(|s| !s.1.is_empty()).map(|s| s.0).collect();
        let alone = wrong(&c, who.iter().map(|w| with(w, 0.0)).collect())?;
        let but = wrong(&c, who.iter().map(|w| with(w, *age)).collect())?;
        let of = |seen: &[Option<String>], is: bool| -> String {
            let all = who.iter().zip(seen).filter(|(_, s)| s.is_some() == is);
            all.map(|(w, _)| *w).collect::<Vec<_>>().join(", ")
        };
        println!(
            "{} at {age} lives, {:?}. Goes wrong if only this is old: {}",
            names[*scene],
            corners[*at],
            of(&alone, true)
        );
        println!("  goes well if this is new: {}", of(&but, false));
    }

    // two of the same, and one of them broken
    let broken = c.faults("input.bulk").into_iter().find(|f| f.name(&c) == "input.bulk open").expect("it is there");
    for (what, one) in [("both electrolytic capacitors", false), ("one of them broken", true)] {
        let mut row = vec![];
        for age in AGES {
            let all = corners.iter().map(|at| {
                let gap = gap(&c, &p).with(|sim| sim.at(*at).aged("", Age::Lives(age)));
                if one { gap.set(broken) } else { gap }
            });
            row.push(format!("{} of {}", wrong(&c, all.collect())?.iter().flatten().count(), corners.len()));
        }
        println!("the gap goes wrong with {what}, by age {AGES:?}: {}", row.join(", "));
    }

    for age in AGES {
        let car = car_12v();
        let seen = car.stands(&guest(&c, &p).aged("", Age::Lives(age)))?;
        let wrong: Vec<String> = seen.into_iter().flatten().map(|w| w.chars().take(160).collect()).collect();
        println!("in the car at {age} lives: {}", if wrong.is_empty() { "all well".into() } else { wrong.join(" | ") });
    }

    // what it makes of itself
    for age in AGES {
        println!("{age} lives: {}", alarms(&c, &p, &[(String::new(), Age::Lives(age))], false)?);
    }
    Ok(())
}

/// How many of so many whole boards call themselves broken, whom they name, and by what they see.
fn alarms(c: &Circuit, p: &Ports, old: &[(String, Age)], beyond: bool) -> Result<String, String> {
    let it = insider(c, p);
    let known = known();
    let way = Way { itself: true, asks: true, awake: AWAKE.to_vec(), told: Some(TOLD.to_vec()) };
    let boards = [(9.6, true), (12.4, true), (15.2, true), (10.3, false), (12.9, false), (14.7, false)];
    let all: Vec<_> = (0..240)
        .map(|n| {
            let (battery, on) = boards[n % 6];
            let bus = Bus { others: 3.0, metres: 5.0, end: n / 6 % 2 == 1, ..Bus::SHORT };
            let sim = old.iter().fold(wakes(c, p, battery, on, bus), |sim, (who, age)| sim.aged(who, *age));
            let seed = 6_000_000 + n as u32;
            (None, sim, if beyond { Corner::Beyond(seed) } else { Corner::Mixed(seed) })
        })
        .collect();
    let (mut alarms, mut dead, mut whom, mut by) = (0, 0, BTreeMap::<String, usize>::new(), BTreeMap::new());
    for (n, seen) in it.talk_to(&known, &all, true)?.iter().enumerate() {
        let Some((read, talk)) = seen else {
            dead += 1;
            continue;
        };
        match known.found_by(read, *talk, &way, if boards[n % 6].1 { 1 } else { 4 }).0 {
            Found::Nothing => continue,
            Found::Unknown => *whom.entry("it does not know what".into()).or_default() += 1,
            Found::OneOf(all) => *whom.entry(known.faults[all[0]][0].clone()).or_default() += 1,
        }
        alarms += 1;
        // which reading is off, against the whole board that it is most like
        let off = known.looks.iter().filter(|l| l.fault == 0).map(|l| {
            let out = |(r, v): (&(i32, i32), &i32)| *v < r.0 || *v > r.1;
            (0..read.len()).filter(|i| out((&l.ranges[*i], &read[*i]))).collect::<Vec<_>>()
        });
        for i in off.min_by_key(Vec::len).unwrap_or_default() {
            let (step, hand) = known.readings[i];
            *by.entry(format!("{} in step {step}", known.hands[hand])).or_insert(0) += 1;
        }
    }
    Ok(format!("{alarms} of 240 whole boards call themselves broken, {dead} do not run. {whom:?} {by:?}"))
}
