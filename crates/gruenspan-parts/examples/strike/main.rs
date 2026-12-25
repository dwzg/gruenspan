//! Strike out a sentence.
//!
//! Take an order, leave out one sentence, and have it drawn again. Where the boards stay as they are, nobody needed the sentence, and where they fall apart it carried weight. It also shows whether such boards can fall apart at all: [five for the whole order](../order/main.rs) did not. *Dead if* they stay alike whichever sentence goes, or if a reader of the order names the same ones.
//!
//! Written down before anybody has seen an order with a sentence less:
//!
//! **Which sentences?** Four of [the night light](../order/order.md), as all would be too much. Each says something that stands nowhere else in the order, and that our judge can see:
//! - `held`: "If somebody holds the button down, or something is lying on it, nothing bad should happen."
//! - `again`: "If you press the button again while it is on or fading, you get the full three minutes again from that moment."
//! - `rest`: "There is no main switch, so it must use practically nothing while it is just standing there."
//! - `round`: "People will also put the batteries in the wrong way round sooner or later, and that must not break it."
//!
//! **Who draws?** Three for each, who know nothing of each other, nor that something is missing. They get what the five got, word by word, but for the sentence.
//!
//! **What is played?** What the five boards have been through, and one scene more, a second push after 120 s: after 60 s a board that does not begin again would have two thirds of its time left, and that is no factor of two.
//!
//! **When has a board fallen out?** If somewhere it lies a factor of two or more beyond all that the five do, over all tolerances, or if a part does not stand what it stands in all five.
//!
//! **When does a sentence carry weight?** If two or three of its three boards have fallen out, and in what the sentence is about: the stuck button, the second push, what it takes at rest, the cells the wrong way round. What falls out elsewhere is told, and does not count.
//!
//! **Who reads?** Two who get the whole order with its sentences numbered. For each sentence they say whether designers would deliver something that behaves differently without it.
//!
//! The idea is dead if one of these is so:
//! - none of the four sentences carries weight;
//! - one of the two readers is right about all four.
//!
//! Our guess: `held` and `round` carry weight, two of three boards each. `again` does not, as the simplest timer begins again by itself, and `rest` does not, as the cells have to last a year anyway. The readers say that all of `held`, `again` and `round` do, so each is wrong once, and the idea lives.
//!
//! **What came of it.** It is dead, by the second rule. [As played](played.md):
//! - `held` carries weight: all three boards shine for as long as the button is stuck, and none of the five did.
//! - `again` does not: all three begin again. Two take 18 uA with a stuck button and not 8, and one of these has a transistor that gets 1.9 V from emitter to collector. None of that is about the second push.
//! - `rest` does not: one of three takes 8 uA, the other two take next to nothing.
//! - `round` does not: all three keep out cells that are the wrong way round, though nobody has said a word of it.
//!
//! Both readers ([one](forecast1.tsv), [two](forecast2.tsv)) have said just that, yes to `held` and no to the other three. We were wrong about `round`, and about the readers.
//!
//! `cargo run --release -p gruenspan-parts --example strike -- <the five> <others>…` holds other boards against the five.
#[path = "../order/board.rs"]
mod board;
#[path = "../order/play.rs"]
mod play;

use board::Board;
use play::{LOOKS, Range, SCENES, play, short};

/// The first five files are the boards for the whole order, the others are held against them.
const WHOLE: usize = 5;

/// How this lies beyond all of those, by a factor of two or more. Below `nothing` all are alike.
fn beyond(one: Range, all: &[Range], nothing: f64) -> Option<&'static str> {
    let (lo, hi) = one.map(|(lo, hi)| (lo.max(nothing), hi.max(nothing)))?;
    let mut ends = all.iter().flatten().map(|(lo, hi)| (lo.max(nothing), hi.max(nothing)));
    let first = ends.next()?;
    let (least, most) = ends.fold(first, |r, x| (r.0.min(x.0), r.1.max(x.1)));
    if lo >= 2.0 * most {
        Some("more")
    } else if 2.0 * hi <= least {
        Some("less")
    } else {
        None
    }
}

fn main() -> Result<(), String> {
    let files: Vec<String> = std::env::args().skip(1).collect();
    if files.len() <= WHOLE {
        return Err(format!("the {WHOLE} boards for the whole order, and then the others"));
    }
    let read = |f: &String| std::fs::read_to_string(f).map_err(|e| format!("{f}: {e}"));
    let boards = files.iter().map(|f| Board::read(&read(f)?).map_err(|e| format!("{f}: {e}")));
    let boards = boards.collect::<Result<Vec<_>, _>>()?;
    let said = |r: &Range| r.map_or("-".into(), |(lo, hi)| format!("{} to {}", short(lo), short(hi)));
    let mut out = vec![vec![]; files.len()];
    for scene in &SCENES {
        let all = boards.iter().map(|b| play(b, scene)).collect::<Result<Vec<_>, _>>()?;
        let whole = &all[..WHOLE];
        for (i, (seen, hurt)) in all.iter().enumerate().skip(WHOLE) {
            for (n, (what, unit, nothing)) in LOOKS.iter().enumerate() {
                let five: Vec<Range> = whole.iter().map(|w| w.0[n]).collect();
                if let Some(how) = beyond(seen[n], &five, *nothing) {
                    let five: Vec<_> = five.iter().map(said).collect();
                    out[i].push(format!(
                        "{}: {what}, {unit}: {how}, {} (the five: {})",
                        scene.name,
                        said(&seen[n]),
                        five.join(" | ")
                    ));
                }
            }
            if !hurt.is_empty() && whole.iter().all(|w| w.1.is_empty()) {
                out[i].push(format!("{}: does not stand it: {}", scene.name, hurt.join("; ")));
            }
        }
    }
    for (file, out) in files.iter().zip(&out).skip(WHOLE) {
        println!("\n## {}\n", file.rsplit('/').next().unwrap_or(file));
        out.iter().for_each(|line| println!("- {line}"));
        if out.is_empty() {
            println!("As the five.");
        }
    }
    Ok(())
}
