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
fn main() {}
