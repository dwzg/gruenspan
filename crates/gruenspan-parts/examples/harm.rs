//! The device happens to the place: what do two toys do to the hand that holds them?
//!
//! Of twenty things that others have listed for a child's hand, eight are that a toy gets hot, and more that its cells leak or burst. No world here asked for that. Now a place may ask something for itself, and each single fault
//! is held against it, as the standard for toys does (IEC 62115, 9.8). *Dead if* it names no fault that the designer of the two toys has not named already.
//!
//! Written down before a toy was in it. What the designer had said, on the day that the toys were drawn: "a shorted C1, C2, Q1 or U1, or a short on the board ahead of U1, would short three AA cells", so a fuse
//! belongs there, "resettable, about 0.75 A hold, low ohms". Of the torch: "no single shorted or open part shorts the battery. Every path from it begins with Q1 and then runs through 330 ohm or 100 k".
//! C1 is `bulk`, C2 `cin`, Q1 `guard` and U1 `ldo`.
//!
//! The idea is dead if one of these is so:
//! - what makes the cells hot is nothing but what the designer has named;
//! - it calls something dangerous that the datasheets say is not. (The regulator's model gave 1.2 A into a short. Its datasheet says 0.6 A, and that it turns itself off when it is too hot. We have put that right before.)
//!
//! Our guess: dead by the first. In the lamp `bulk`, `cin` and the regulator from its input to ground make the cells hot, all three the same to the circuit, and not the transistor, of which the designer is wrong: behind it is the whole lamp, and
//! not ground. In the torch nothing does. Shorts behind the regulator do not either, as it looks after itself. A fuse has to carry 0.2 A and to stop 3.4 A, so there is room for one. And both toys go on with empty cells: the torch as
//! it is touched, and the lamp always. The designer says of the torch that it "just gets dimmer", and of the lamp that its program has to sleep. That is no fault, and does not save the idea.
//!
//! It came out as guessed, and dead. One short in the lamp makes the cells hot, with three names, 8.3 A and 31 W, and none in the torch. All three the designer had named. The transistor they had named as well, and none of its faults changes what the cells
//! give. A fuse has to carry 88 mA in the mean, with bursts of 0.35 A, and to stop 3.4 A: the one that the designer asks for does. The torch with its LED's resistor bridged takes 1 A, which the cells bear, and the LED does not.
#[path = "hand/toys.rs"]
mod toys;
use gruenspan::prelude::*;
use gruenspan_worlds::childs_hand;

fn main() -> Result<(), String> {
    let (mut a, mut b) = (Circuit::new(), Circuit::new());
    let (lamp, torch) = (toys::Lamp { guard: true }.build(&mut a), toys::Torch { guard: true }.build(&mut b));
    let hand = childs_hand(3);
    println!("The lamp. {}", hand.suffers(&toys::lamp(&a, &lamp), &a.faults(""))?);
    println!("The torch. {}", hand.suffers(&toys::torch(&b, &torch), &b.faults(""))?);
    Ok(())
}
