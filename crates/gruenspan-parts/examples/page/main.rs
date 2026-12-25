//! What the page does not say.
//!
//! Of what the toys' designer has written of them 93 % is right (see the example `word`). That the torch goes on shining with empty cells they have not written. So the circuit writes a page of its own: a sentence for each end of its range,
//! each fault, each thing that happens to it, what it draws, and which part is close to what it stands. What [the designer's page](../hand/page.md) says as well is struck out. *Dead if* nothing is left that somebody who builds it or buys it would want to know.
//!
//! Written down before there was a tool or a sentence:
//!
//! **Who writes?** Something in `gruenspan` that knows neither toy nor hand: it gets a guest and a place, and nothing else. No sentence is written or left out by us. Faults that do the same are one sentence. The parts' names are put into those of the designer by a table.
//!
//! **Who judges?** Two who do not know what for, where the sentences come from, or that there is a page. One is to build a hundred of these toys, the other to buy one for a child. They get all the sentences, mixed, what the designer has said as well among them, and for each they say: *this changes what I do*, and what
//! they do then; or *good to know*; or *noise*. That none changes anything is a good answer too, and they are told so.
//!
//! **Who strikes out?** A third one who knows as little gets the designer's page and the sentences: the page says it, or it follows from it at once; or the page says otherwise; or it does not say it.
//!
//! **What counts?** A sentence that the page does not say, that changes what at least one of the two does, and that is true: each is looked at by hand, with the datasheets. What rests on a mistake or a gap in our models is out, and so is what is only so because the toy's program is not there.
//! Two things do not count, as we knew them already: the torch on empty cells, and the ampere through its LED when the resistor is bridged.
//!
//! The idea is dead if one of these is so:
//! - nothing counts;
//! - of all sentences that the page does not say, less than one in ten changes what somebody does: then nobody would read it to the end.
//!
//! Our guess: 120 sentences for both toys, a third of them on the page. Fifteen in a hundred of what is left change something, and half of those rest on our models or on the program that is not there. It lives, narrowly, by two to four sentences, and they are about guards that break without anybody noticing: with the
//! transistor against reversed cells shorted the toy goes on as before, until somebody puts the cells in the wrong way round.
#[path = "../hand/toys.rs"]
mod toys;
use gruenspan::page::Page;
use gruenspan::prelude::*;
use gruenspan_worlds::childs_hand;

/// What the designer calls the parts, and what they are by the designer's own table.
const LAMP: &[(&str, &str)] = &[
    ("guard_r", "R1"),
    ("guard", "Q1"),
    ("bulk", "C1"),
    ("cin", "C2"),
    ("ldo", "U1"),
    ("cout", "C3"),
    ("ten", "C4"),
    ("small", "C5"),
    ("pull_en", "R2"),
    ("wait", "C6"),
    ("strap2", "R3"),
    ("strap8", "R4"),
    ("strap9", "R5"),
    ("feeds", "R6"),
    ("first", "C7"),
    ("second", "C8"),
    ("leads", "R7"),
    ("rest", "R8"),
    ("up", "D1"),
    ("down", "D2"),
    ("last", "R9"),
    ("keeps", "C9"),
    ("led_r", "R10"),
    ("led", "LED1"),
    ("ic", "U2"),
];
const TORCH: &[(&str, &str)] = &[
    ("guard_r", "R1"),
    ("guard", "Q1"),
    ("led_r", "R2"),
    ("led", "LED1"),
    ("switch", "Q2"),
    ("feeds", "R3"),
    ("first", "C1"),
    ("second", "C2"),
    ("leads", "R4"),
    ("rest", "R5"),
    ("up", "D1"),
    ("down", "D2"),
];

/// A part's name in a sentence stands alone, or with one of its pins, before "open", "shorted", "to", or what it stands. Longer names are first.
fn named(text: &str, names: &[(&str, &str)]) -> String {
    let mut out = String::new();
    for word in text.split_inclusive([' ', ',', ';', ':']) {
        let end = word.trim_end_matches([' ', ',', ';', ':']);
        let (part, pin) = end.split_once('.').map_or((end, ""), |(a, b)| (a, b));
        // ("up" and "down", "first" and "small" are words as well: they are parts only before a fault)
        let next = text[out_len(text, word)..].trim_start();
        let faulty = !pin.is_empty()
            || word.ends_with(": ")
            || ["open", "shorted", "sees", "takes", "turns"].iter().any(|w| next.starts_with(w));
        match names.iter().find(|n| n.0 == part && faulty) {
            Some((_, name)) => {
                out += name;
                if !pin.is_empty() {
                    out = out + "." + pin;
                }
                out += &word[end.len()..];
            }
            None => out += word,
        }
    }
    out
}

/// Where the text goes on after this piece of it.
fn out_len(text: &str, piece: &str) -> usize {
    piece.as_ptr() as usize - text.as_ptr() as usize + piece.len()
}

fn main() -> Result<(), String> {
    let (mut a, mut b) = (Circuit::new(), Circuit::new());
    let (lamp, torch) = (toys::Lamp { guard: true }.build(&mut a), toys::Torch { guard: true }.build(&mut b));
    let hand = childs_hand(3);
    let which = std::env::args().nth(1).unwrap_or_default();
    if which != "lamp" {
        println!(
            "# The torch\n{}",
            named(&Page::of(&hand, &toys::torch(&b, &torch), &b.faults(""))?.to_string(), TORCH)
        );
    }
    if which != "torch" {
        println!("# The lamp\n{}", named(&Page::of(&hand, &toys::lamp(&a, &lamp), &a.faults(""))?.to_string(), LAMP));
    }
    Ok(())
}
