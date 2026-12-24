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

fn main() {
    println!("{} of 248", PLAYED.len());
}
