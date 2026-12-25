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
mod play;

use board::Board;
use play::{LOOKS, Range, SCENES, play, short};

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
