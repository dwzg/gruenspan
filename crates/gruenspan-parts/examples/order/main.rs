//! An order is as clear as its answers are alike.
//!
//! Whoever orders a device writes down what they have thought of. Give the same order to several designers who know nothing of each other, play what they draw, and look where it behaves differently: each such place is a sentence missing in the order. *Dead if* the differences are taste only, or if reading the order finds the same.
//!
//! Written down before there was an order, a board or a tool:
//!
//! **Who orders?** Somebody who does not know what for. They want a small thing with three AA cells, one push button and red LEDs, without any program, and write an order for it in half a page, as they would for a designer whom they will not meet.
//!
//! **Who draws?** Five who do not know of each other, nor what for. They get the order, a list of parts that we have models of, and a form for the netlist. They may not ask back.
//!
//! **Who reads?** Two who get the order alone, and write down all that they would ask before anybody draws it. They may take as many questions as they like.
//!
//! **What is played?** The same for all boards, and laid down here: the cells are put in; a short push (0.2 s), a long one (5 s), a second one while it shines, and a button that is stuck; all of that with ordinary cells, and the short push with fresh ones, with a fifth left and with empty ones (0.8 V each); the cells the wrong way round.
//! What is looked at: whether it shines and how much, how long until half and until a tenth of that is left, what it takes from the cells before, while it shines and afterwards, and which part does not stand it. No question comes from the order or from what the boards do.
//!
//! **What is a difference?** The boards fall into groups that lie a factor of two or more apart, or some do something and others do not. The tolerances of the parts must not make up for it.
//!
//! **What is a missing sentence?** A difference of which the one who ordered says, without knowing where it comes from: I care which of these I get, and I have not written it. If they have written it, a designer was wrong and not the order. If they do not care, it is taste.
//!
//! The idea is dead if one of these is so:
//! - no difference is a missing sentence;
//! - each missing sentence is among what one of the two readers has asked.
//!
//! If fewer than three boards do what the order plainly says, the experiment has failed, and not the idea.
//!
//! Our guess: four or five of five boards do it. There are some twelve differences, five of them are missing sentences, and the readers have asked four of these: how long, how bright, what a second push does, what it takes at rest. One is left, and it is about weak cells or about a button that is stuck. So it lives, by one sentence.
//!
//! **What came of it.** It is dead, by the first rule. [The order](order.md) is for a night light: three minutes, then it fades. All five boards do what it says ([1](designer1.txt), [2](designer2.txt), [3](designer3.txt), [4](designer4.txt), [5](designer5.txt), [as played](played.md)), and they are alike far beyond that. Of 13 marks in the nine scenes one is that a board shines when the cells are put in, and the other twelve are all that another one takes 3 uA at rest.
//! The one who ordered cares about neither. The readers have asked [38](reader1.md) and [45](reader2.md) questions, and both have asked about the first of the two.
//!
//! Added when we had seen that, and no part of the verdict: the one who ordered [has answered all 83 questions](answers.tsv). 17 of them are about something that they care about and have not written. No board gives any of these away, as all five do the same there. One of the 17 has got a scene of its own, one cell the wrong way round: it breaks no board.
//!
//! What we changed after the first boards had come: steps of 0.1 s and not 0.25 s, as the equations gave 33 V where 2.4 V go in, and 0.1 V the wrong way round for electrolytic capacitors.
//!
//! `cargo run --release -p gruenspan-parts --example order -- designer1.txt …` plays boards that are written down as in [parts.md](parts.md).
mod board;

use board::Board;
use gruenspan::prelude::*;
use gruenspan::sim::{Sim, Traces, Wave, stands};

/// The cells are put in at 0, the button is pushed at `PUSH`, and all ends at `END`. In seconds.
const PUSH: f64 = 600.0;
const END: f64 = 1500.0;
/// Below this no LED shines, not even in the dark, and nothing is taken from the cells.
const DARK: f64 = 10e-6;
const NOTHING: f64 = 1e-6;

struct Scene {
    name: &'static str,
    /// Three of them, and what is in series with them.
    cells: (f64, f64),
    /// From when on the button is closed, and till when.
    pushes: &'static [(f64, f64)],
}

const ORDINARY: (f64, f64) = (3.9, 0.6);

const SCENES: [Scene; 10] = [
    Scene { name: "the cells are put in", cells: ORDINARY, pushes: &[] },
    Scene { name: "a short push", cells: ORDINARY, pushes: &[(PUSH, 0.2)] },
    Scene { name: "a long push", cells: ORDINARY, pushes: &[(PUSH, 5.0)] },
    Scene { name: "a second push after 60 s", cells: ORDINARY, pushes: &[(PUSH - 60.0, 0.2), (PUSH, 0.2)] },
    Scene { name: "a button that is stuck", cells: ORDINARY, pushes: &[(PUSH, 1e4)] },
    Scene { name: "a short push, fresh cells", cells: (4.8, 0.45), pushes: &[(PUSH, 0.2)] },
    Scene { name: "a short push, a fifth left", cells: (3.3, 0.9), pushes: &[(PUSH, 0.2)] },
    Scene { name: "a short push, empty cells", cells: (2.4, 3.0), pushes: &[(PUSH, 0.2)] },
    Scene { name: "the cells the wrong way round", cells: (-4.8, 0.45), pushes: &[(PUSH, 0.2)] },
    // added once the customer had said that they care
    Scene { name: "one cell the wrong way round", cells: (1.6, 0.45), pushes: &[(PUSH, 0.2)] },
];

/// What is looked at, its unit, and below what it is nothing.
const LOOKS: [(&str, &str, f64); 7] = [
    ("how much it shines a second later", "mA", DARK * 1e3),
    ("how long until half of that is left", "s", 1.0),
    ("how long until a tenth of that is left", "s", 1.0),
    ("how much it shines in the end", "mA", DARK * 1e3),
    ("what it takes from the cells before", "uA", NOTHING * 1e6),
    ("what it takes while it shines", "mA", NOTHING * 1e3),
    ("what it takes in the end", "uA", NOTHING * 1e6),
];

/// What one board does in one run, in the units of `LOOKS`. Where there is no light nobody asks how long.
fn seen(board: &Board, scene: &Scene, t: &Traces) -> Vec<Option<f64>> {
    let from = scene.pushes.last().map_or(0.0, |p| p.0);
    let shines = |at: f64| board.leds.iter().map(|a| t.current(*a).at(at)).sum::<f64>();
    let takes = |from: f64, till: f64| t.current(board.meter).between(from, till).mean().abs();
    let light = shines(from + 1.0);
    let till = |share: f64| {
        let moments = t.current(board.leds[0]);
        let last = moments.points().map(|p| p.0).filter(|at| *at > from && shines(*at) >= light * share).last();
        (light > DARK).then(|| last.unwrap_or(from) - from)
    };
    let half = till(0.5);
    vec![
        Some(light * 1e3),
        half,
        till(0.1),
        Some(shines(END - 0.5) * 1e3),
        scene.pushes.first().map(|p| takes(p.0 - 20.0, p.0 - 1.0) * 1e6),
        half.map(|half| takes(from + 0.5, from + half.max(1.0)) * 1e3),
        Some(takes(END - 20.0, END) * 1e6),
    ]
}

type Range = Option<(f64, f64)>;

/// What a board does in a scene, over all tolerances, and which parts do not stand it.
fn play(board: &Board, scene: &Scene) -> Result<(Vec<Range>, Vec<String>), String> {
    let (volts, behind) = scene.cells;
    let mut on = vec![(0.0, 0.0)];
    for (at, long) in scene.pushes {
        on.extend([(*at, 0.0), (at + 1e-3, 1.0)]);
        if at + long < END {
            on.extend([(at + long, 1.0), (at + long + 1e-3, 0.0)]);
        }
    }
    let sim = Sim::new(&board.c).drive_behind(board.cells[0], Wave::step(0.0, volts, 0.0, 1e-3), ohms(behind)).switch(
        board.button[0],
        board.button[1],
        ohms(0.1),
        Wave::Points(on),
    );
    // (with steps of 0.25 s the equations gave 33 V once where 2.4 V go in, with 0.1 s and 0.05 s they do not)
    let runs = sim.corners(6, seconds(END), seconds(0.1))?;
    let all: Vec<_> = runs.iter().map(|t| seen(board, scene, t)).collect();
    let range = |n: usize| {
        let one: Vec<f64> = all.iter().filter_map(|s| s[n]).collect();
        let ends = one.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |r, x| (r.0.min(*x), r.1.max(*x)));
        (!one.is_empty()).then_some(ends)
    };
    let from = scene.pushes.last().map_or(1.0, |p| p.0 + 1.0);
    if range(0).is_some_and(|(lo, hi)| lo < DARK * 1e3 && hi > DARK * 1e3) {
        let dark = runs.iter().zip(&all).filter(|(_, s)| s[0] < Some(DARK * 1e3)).map(|(t, _)| t.corner.to_string());
        eprintln!("{}: dark with {}", scene.name, dark.collect::<Vec<_>>().join(", "));
    }
    let hurt = stands(&runs, (from, from + 60.0)).failed().map(|c| format!("{} {}", c.path, c.text)).collect();
    Ok(((0..LOOKS.len()).map(range).collect(), hurt))
}

/// The answers in groups, each at least twice as much as the one before. Below `nothing` all are alike.
fn groups(answers: &[(usize, (f64, f64))], nothing: f64) -> Vec<Vec<usize>> {
    let mut all: Vec<_> = answers.iter().map(|(who, (lo, hi))| (*who, lo.max(nothing), hi.max(nothing))).collect();
    all.sort_by(|a, b| a.1.total_cmp(&b.1));
    let (mut out, mut top): (Vec<Vec<usize>>, f64) = (vec![], 0.0);
    for (who, lo, hi) in all {
        match out.last_mut() {
            Some(group) if lo < 2.0 * top => group.push(who),
            _ => out.push(vec![who]),
        }
        top = top.max(hi);
    }
    out
}

fn main() -> Result<(), String> {
    let files: Vec<String> = std::env::args().skip(1).collect();
    let read = |f: &String| std::fs::read_to_string(f).map_err(|e| format!("{f}: {e}"));
    let boards = files.iter().map(|f| Board::read(&read(f)?).map_err(|e| format!("{f}: {e}")));
    let boards = boards.collect::<Result<Vec<_>, _>>()?;
    let mut count = 0;
    for scene in &SCENES {
        println!("\n## {}\n", scene.name);
        let all = boards.iter().map(|b| play(b, scene)).collect::<Result<Vec<_>, _>>()?;
        for (n, (what, unit, nothing)) in LOOKS.iter().enumerate() {
            let said = |r: &Range| r.map_or("-".into(), |(lo, hi)| format!("{} to {}", short(lo), short(hi)));
            let row: Vec<_> = all.iter().map(|(seen, _)| said(&seen[n])).collect();
            let answers: Vec<_> = all.iter().enumerate().filter_map(|(i, (s, _))| Some((i + 1, s[n]?))).collect();
            let groups = groups(&answers, *nothing);
            let differ = groups.len() > 1;
            count += usize::from(differ);
            let mark = if differ { format!(" **{count}: {groups:?}**") } else { String::new() };
            println!("- {what}, {unit}: {}{mark}", row.join(" | "));
        }
        let hurt: Vec<_> = all.iter().enumerate().filter(|(_, (_, hurt))| !hurt.is_empty()).collect();
        if !hurt.is_empty() {
            let mark = if hurt.len() < all.len() {
                count += 1;
                format!(" **{count}**")
            } else {
                String::new()
            };
            println!("- what does not stand it:{mark}");
            hurt.iter().for_each(|(i, (_, hurt))| println!("  - board {}: {}", i + 1, hurt.join("; ")));
        }
    }
    println!("\n{count} differences");
    Ok(())
}

/// Three digits.
fn short(x: f64) -> String {
    if x.abs() < 5e-3 {
        return "0".into();
    }
    let digits = (2 - x.abs().max(1e-3).log10().floor() as i32).max(0) as usize;
    format!("{x:.digits$}")
}
