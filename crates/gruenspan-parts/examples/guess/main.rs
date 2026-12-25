//! Guess first, then play.
//!
//! Three times running somebody who only read has done as well as the simulation. So where is it worth its time? Let a reader say from the list of parts alone what a board will do, and how sure they are, and play it afterwards. *Dead if* the reader is right nearly everywhere, or if what they are sure of is wrong as often as the rest, so that all has to be played anyway.
//!
//! Written down before anybody has guessed, and before there were boards with mistakes:
//!
//! **Which boards?** 24, from the 17 for [the night light](../order/main.rs): twelve as they were drawn, and twelve with one mistake that chance has made. A resistor or a capacitor is ten times too large or too small, two pins of a transistor are swapped, a diode is turned round, or a part is missing. What the mistake does nobody has looked at. The designers' remarks are taken out, as they would lie.
//!
//! **Who reads?** Four, six boards each: three as drawn and three with a mistake, and no board twice in both ways. They get no order, and are not told what the board is for. They know that there may be mistakes, and not where or how many. They may calculate on paper, but simulate nothing.
//!
//! **What do they say?** Twelve numbers for each board, the same for all, and how sure they are of each that it is right, in percent.
//!
//! **What is right?** What lies at most a quarter beyond what the board does over all tolerances. Less than 10 uA is no light and less than 1 uA is nothing, for both. Where there is no light, nobody asks how long.
//!
//! **What is sure?** 90 percent or more.
//!
//! The idea is dead if one of these is so:
//! - 95 of 100 answers or more are right: then nobody has to play anything;
//! - more than 5 of 100 answers that they are sure of are wrong, or they are sure of fewer than a third: then all has to be played.
//!
//! In the first case it is the simulation that has lost, in the second one the reader.
//!
//! **Beside it** there is somebody who does not read at all, and says for each question what is in the middle of the 17 boards as drawn. Who is no better than that has read nothing.
//!
//! Our guess: of the boards as drawn 80 of 100 answers are right, of those with a mistake 65. Where the mistake has changed something, it is less than half. They are sure of half of all, and one in eight of these is wrong. So it is dead by the second rule, and the simulation is worth its time wherever a mistake may be. The one who does not read has 70 and 55.
//!
//! **What came of it.** It is dead, by the first rule, and [all of 288 answers are right](judged.md). We were wrong about everything but the one who does not read, who has 76 of 100 for the boards as drawn and 65 for the others.
//!
//! As that is too good to be believed, we looked twice. A second program, written anew, comes to the same count. The readers have opened their own files and written down their numbers, and started nothing else. With a margin of 5 percent and not 25 it is still 270 of 288. 72 of the answers are "nothing" or "no light". For 7 the board itself does so many different things over its tolerances that nearly any number is right.
//!
//! [Chance](mistakes.tsv) has made mild mistakes: 7 of 12 have changed one of the twelve numbers, 21 numbers in all. The readers have all 21, the one who does not read has one.
//!
//! They were sure of 205, and of the other 83 with no reason not to be.
#[path = "../order/board.rs"]
mod board;
#[path = "../order/play.rs"]
#[allow(dead_code)] // (it asks no more than twelve questions)
mod play;

use board::Board;
use play::{LOOKS, Range, SCENES, play, short};
use std::collections::BTreeMap;

/// Scene and look, in the order in which the readers are asked: see questions.md.
const ASKS: [(&str, usize); 12] = [
    ("a short push", 0),
    ("a short push", 1),
    ("a short push", 2),
    ("a short push", 6),
    ("a button that is stuck", 3),
    ("a button that is stuck", 6),
    ("a second push after 120 s", 1),
    ("a short push, fresh cells", 0),
    ("a short push, empty cells", 0),
    ("a short push, empty cells", 1),
    ("the cells are put in", 0),
    ("the cells the wrong way round", 6),
];
const SURE: f64 = 90.0;

/// What a board does, one range for each question.
fn does(board: &Board) -> Result<Vec<Range>, String> {
    let mut out = vec![None; ASKS.len()];
    for scene in SCENES.iter().filter(|s| ASKS.iter().any(|a| a.0 == s.name)) {
        let (seen, _) = play(board, scene)?;
        for (n, (_, look)) in ASKS.iter().enumerate().filter(|(_, a)| a.0 == scene.name) {
            // where it is dark with some tolerances, "no light" is right as well: a range that begins at 0
            let dark = seen[0].is_some_and(|light| light.0 < LOOKS[0].2);
            out[n] = seen[*look].map(|(lo, hi)| (if *look == 1 && dark { 0.0 } else { lo }, hi));
        }
    }
    Ok(out)
}

/// A guess is a number, or none where there is no light.
fn right(guess: Option<f64>, does: Range, nothing: f64) -> bool {
    match (guess, does) {
        (None, None) => true,
        (None, Some((lo, _))) => lo == 0.0,
        (Some(_), None) => false,
        (Some(x), Some((lo, hi))) => {
            let [x, lo, hi] = [x, lo, hi].map(|x| x.max(nothing));
            lo / 1.25 <= x && x <= hi * 1.25
        }
    }
}

/// `play <boards>…` prints what each does, `judge <played.tsv> <mistakes.tsv> <guesses.tsv>…` holds the guesses against it.
fn main() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let read = |f: &String| std::fs::read_to_string(f).map_err(|e| format!("{f}: {e}"));
    let name = |f: &str| f.rsplit('/').next().unwrap_or(f).trim_end_matches(".txt").to_string();
    match args.split_first() {
        Some((how, files)) if how == "play" => {
            println!("board\tquestion\tlowest\thighest");
            for f in files {
                let board = Board::read(&read(f)?).map_err(|e| format!("{f}: {e}"))?;
                for (n, r) in does(&board)?.iter().enumerate() {
                    let said = r.map_or("-\t-".into(), |(lo, hi)| format!("{lo:.6}\t{hi:.6}"));
                    println!("{}\t{}\t{said}", name(f), n + 1);
                }
            }
            Ok(())
        }
        Some((how, files)) if how == "judge" && files.len() > 2 => {
            let texts = files.iter().map(read).collect::<Result<Vec<_>, _>>()?;
            judge(&texts)
        }
        _ => Err("play <boards>…, or judge <played.tsv> <mistakes.tsv> <guesses.tsv>…".into()),
    }
}

/// The words of a table, without its first line.
fn rows(text: &str) -> impl Iterator<Item = Vec<&str>> {
    text.lines().skip(1).map(|l| l.split('\t').map(str::trim).collect())
}

fn judge(texts: &[String]) -> Result<(), String> {
    let number = |x: &str| x.parse::<f64>().ok();
    let does: BTreeMap<(String, usize), Range> = rows(&texts[0])
        .filter_map(|r| Some(((r[0].into(), r[1].parse().ok()?), number(r[2]).zip(number(r[3])))))
        .collect();
    // board, what it was drawn as, and the mistake
    let from: BTreeMap<&str, (&str, &str)> = rows(&texts[1]).map(|r| (r[0], (r[1], r[2]))).collect();
    let drawn: Vec<&str> = from.values().map(|f| f.0).chain(does.keys().map(|k| k.0.as_str())).collect();
    let drawn: std::collections::BTreeSet<&str> = drawn.into_iter().filter(|b| !from.contains_key(b)).collect();
    let nothing = |q: usize| LOOKS[ASKS[q - 1].1].2;
    // the one who does not read: the middle of all as drawn
    let middle = |q: usize| -> Option<f64> {
        let mut all: Vec<f64> = drawn
            .iter()
            .filter_map(|b| does.get(&(b.to_string(), q)).copied().flatten())
            .map(|r| (r.0 + r.1) / 2.0)
            .collect();
        all.sort_by(f64::total_cmp);
        (2 * all.len() > drawn.len()).then(|| all[all.len() / 2])
    };
    let mut count: BTreeMap<String, [usize; 6]> = BTreeMap::new();
    for (reader, text) in texts[2..].iter().enumerate() {
        for r in rows(text) {
            let (board, q) = (r[0], r[1].parse::<usize>().map_err(|e| format!("{r:?}: {e}"))?);
            let (guess, sure) = (number(r[2]), number(r[3]).ok_or(format!("{r:?}: how sure?"))?);
            let truth = *does.get(&(board.to_string(), q)).ok_or(format!("{r:?}: no such board"))?;
            let (was, mistake) = *from.get(board).ok_or(format!("{board}: from where?"))?;
            let before = does.get(&(was.to_string(), q)).copied().flatten();
            let ok = right(guess, truth, nothing(q));
            // changed by the mistake: what the board did before would be wrong now
            let changed = mistake != "-" && !right(before.map(|b| (b.0 + b.1) / 2.0), truth, nothing(q));
            let mut groups = vec!["all".to_string(), format!("reader {}", reader + 1), format!("question {q:2}")];
            groups.push(if mistake == "-" { "as drawn" } else { "with a mistake" }.into());
            if mistake != "-" {
                groups.push(if changed { "with a mistake, changed" } else { "with a mistake, as before" }.into());
            }
            let dumb = right(middle(q), truth, nothing(q));
            for g in groups {
                let c = count.entry(g).or_default();
                let sure = sure >= SURE;
                let add = [true, ok, sure, sure && !ok, !sure && !ok, dumb];
                c.iter_mut().zip(add).for_each(|(c, a)| *c += usize::from(a));
            }
            if !ok {
                let said = truth.map_or("-".into(), |(lo, hi)| format!("{} to {}", short(lo), short(hi)));
                println!("{board}\t{q}\tguess {}\tsure {sure}\tdoes {said}\t{mistake}", r[2]);
            }
        }
    }
    println!(
        "\n| | answers | right | sure | sure and wrong | not sure and wrong | who does not read is right |\n|---|---|---|---|---|---|---|"
    );
    for (g, [all, ok, sure, sure_wrong, wrong, dumb]) in count {
        println!("| {g} | {all} | {ok} | {sure} | {sure_wrong} | {wrong} | {dumb} |");
    }
    Ok(())
}
