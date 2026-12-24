//! Take the designer at their word.
//!
//! Whoever draws a circuit writes a page about it: what range it is for, what comes out, what each part is there for, what each fault does. The page of the two toys is [here](../hand/page.md), as it came. Read it as
//! claims, and play each. *Dead if* less than half of the claims can be played, or if all that can be are right.
//!
//! Which claims there are we do not choose. Somebody who does not know what for goes through the page and numbers all that could be true or false, be it electrical or not. Written down before that list was there:
//!
//! **Can it be played?** Yes, if a simulation of the toy as it is drawn, or with one change that the claim itself names (a part broken, left out or another one, another battery, another skin), gives a value or a yes that the claim can be held
//! against. No, if it is about the world outside of the circuit, about price, mechanics, law or a program that is not there, or if the only answer would be a number that we have typed into a model from the same datasheet.
//! Everything in the list counts, also what is not electrical.
//!
//! **Is it right?** The claim's number is held against the middle of all tolerances, at the voltage that it names.
//! - A number as it stands is right within 5 %, or within one of its last digit if that is more. With "about", "roughly", "typically" or "around" it is 25 %.
//! - A limit ("at most", "below", "up to") is right if nothing goes beyond it by more than 2 %, with the values in the middle, at their lowest and at their highest.
//! - What a part is there for is right if without it, or with a wire in its place, just that goes wrong or gets clearly worse: by a fifth at least.
//! - A comparison is right if it comes out that way.
//!
//! **Whose fault is it?** Each claim that comes out wrong is looked at by hand before it counts, with the datasheet: it may be our model that is wrong. It counts against the claim only if the datasheet is on our side. If it is our model, that is said, put right, and all
//! is played again.
//!
//! The idea is dead if one of these is so:
//! - less than half of the list can be played;
//! - none of those is wrong, once our own mistakes are out;
//! - what is wrong is only in the last digit: at least one has to be something that somebody would build differently for.
//!
//! Our guess, before the list: some 90 claims, 55 % to be played, 8 % of those wrong, and as often our model is to blame as the page.
//!
//! The list came, and has [248 rows](../hand/claims.tsv). Before anything of it was played we went through it by the rule above: 137 can be played, 55 %. (`PLAYED`. No: what the figures rest on, what a datasheet says, leakage, the
//! program, mechanics, approval, overshoot, for which we know no inductance, and the capacitor behind the regulator, as our regulator follows a load at once.)
//!
//! These we think are wrong, also written down before: 12 (the transistor shorted does not short the cells; that we know already). 51, 52, 53 and 165 (so little flows through whoever holds on: but the capacitors at the contacts are charged, and
//! empty themselves through the hand first), and 195 for the same reason. 175 (below 2.7 V it "only gets dimmer": with dry skin and a high threshold it goes out at once). 206 (the diodes keep the gate within the supply: up to their own drop). And 235 (nearly no
//! current with one cell the wrong way round), where our controller is to blame, which is but a resistor. That makes nine of 137, 7 %.
//!
//! It came out dead, by the last of the three. At first 20 of the 137 were wrong. Looked at by hand, ten were not:
//! - 55, 56, 79, 186 and 201 were our bench: the radio sent without a break until the regulator turned itself off, the cells had no ohms, a gate that hangs loose had 1 G to ground and enough time for it, and hum was only tried with a threshold in the middle;
//! - 125 was our model: a zener of 5.6 V is soft, and ours was hard. Its datasheet says so, and now the model does;
//! - 217 we had taken by the letter: with dry skin alone a 2N7002 just works on new cells, and not on any others;
//! - 92, 220 and 235 nobody can tell: what the maker's resistor at IO9 is good for, what a diode typically drops, and what the controller takes at 1.5 V.
//!
//! So 134 can be played (54 %), 124 are right, and 10 are wrong (7 %): 12, 51, 52, 53, 165, 175, 195, 197, 206 and 226. Of our nine guesses eight are among them; 197 and 226 we had not seen. And for none of them would somebody build another toy.
#[path = "../hand/toys.rs"]
mod toys;

mod lamp;
mod play;
mod torch;

/// What of the list can be played.
#[rustfmt::skip]
const PLAYED: [u16; 137] = [
    10, 11, 12, 13, 14, 15, 16, 18, 24, 25, 27, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 41, 42, 44,
    45, 49, 51, 52, 53, 54, 55, 56, 61, 67, 68, 69, 71, 72, 73, 78, 79, 80, 81, 91, 92, 93, 94, 96,
    97, 98, 99, 100, 101, 103, 104, 107, 108, 109, 115, 116, 122, 123, 125, 126, 132, 133, 138, 139, 140, 141, 142, 143,
    144, 145, 146, 147, 148, 149, 150, 151, 152, 153, 154, 155, 156, 157, 158, 165, 166, 167, 168, 169, 172, 174, 175, 176,
    177, 178, 179, 183, 184, 186, 187, 188, 189, 190, 192, 194, 195, 196, 197, 198, 199, 200, 201, 202, 205, 206, 207, 209,
    210, 211, 212, 213, 216, 217, 220, 221, 222, 224, 225, 226, 229, 230, 233, 234, 235,
];

/// What came of one or more rows of the list.
pub struct Told {
    rows: Vec<u16>,
    /// `None`: when we looked at it by hand, nobody could tell.
    right: Option<bool>,
    gives: String,
}

pub fn told(rows: impl IntoIterator<Item = u16>, right: bool, gives: impl Into<String>) -> Told {
    Told { rows: rows.into_iter().collect(), right: Some(right), gives: gives.into() }
}

/// It can be played after all only by what we have made up ourselves.
pub fn untold(row: u16, gives: impl Into<String>) -> Told {
    Told { rows: vec![row], right: None, gives: gives.into() }
}

/// A number as it stands: 5 %, or one of its last digit if that is more.
pub fn number(value: f64, said: f64, digit: f64) -> bool {
    (value - said).abs() <= (0.05 * said.abs()).max(digit)
}

pub fn about(value: f64, said: f64) -> bool {
    (value - said).abs() <= 0.25 * said.abs()
}

/// Nothing goes beyond it.
pub fn most(values: &[f64], said: f64) -> bool {
    values.iter().all(|v| *v <= 1.02 * said)
}

/// One gets worse by a fifth at least.
pub fn worse(with: f64, without: f64) -> bool {
    without >= 1.2 * with
}

/// The middle, and all at their lowest and at their highest.
pub const ENDS: [gruenspan::sim::Corner; 3] =
    [gruenspan::sim::Corner::Middle, gruenspan::sim::Corner::Lows, gruenspan::sim::Corner::Highs];

type Plays = fn() -> Vec<Told>;

fn main() {
    let list = include_str!("../hand/claims.tsv");
    let claims: Vec<Vec<&str>> = list.lines().skip(1).map(|l| l.split('\t').collect()).collect();
    let plays: Vec<Plays> = lamp::PLAYS.iter().chain(torch::PLAYS).copied().collect();
    let next = std::sync::atomic::AtomicUsize::new(0);
    let all = std::sync::Mutex::new(vec![]);
    std::thread::scope(|s| {
        for _ in 0..std::thread::available_parallelism().map_or(2, |n| n.get()) {
            s.spawn(|| {
                while let Some(play) = plays.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) {
                    let told = play();
                    all.lock().expect("no play has failed").extend(told);
                }
            });
        }
    });
    let all = all.into_inner().expect("no play has failed");
    let (mut right, mut wrong, mut open) = (0, vec![], vec![]);
    for row in PLAYED {
        let Some(told) = all.iter().find(|t| t.rows.contains(&row)) else {
            println!("{row}: NOT PLAYED: {}", claims[usize::from(row) - 1][4]);
            continue;
        };
        let line = format!("{row}: {}\n      {}", claims[usize::from(row) - 1][4], told.gives);
        let word = match told.right {
            Some(true) => "right",
            Some(false) => "WRONG",
            None => "nobody can tell",
        };
        println!("{word} {line}");
        match told.right {
            Some(true) => right += 1,
            Some(false) => wrong.push(line),
            None => open.push(line),
        }
    }
    println!(
        "\nOf {} claims we thought that {} can be played. Of {} nobody can tell:",
        claims.len(),
        PLAYED.len(),
        open.len()
    );
    println!("{}", open.join("\n"));
    println!("\n{right} are right, and {} are not:\n{}", wrong.len(), wrong.join("\n"));
}
