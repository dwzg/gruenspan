//! The test before it leaves the house.
//!
//! Some parts break unnoticed: the board works as on the first day, until the cells are put in the wrong way round. When somebody who was to build two toys read [which these are](../../../crates/gruenspan-parts/examples/page/main.rs), they thought of two tests at once. So let the circuit look for them: the fewest things that one
//! can do to a finished board from outside, with a supply and a meter, that show every fault which sleeps, and that a good board stands. *Dead if* a person with the page in hand finds as few tests that show as much, or if what they need cannot be reached from outside.
//!
//! Written down before there was a tool, and before we had seen what sleeps in can-node:
//!
//! **Which boards?** The torch and the lamp in a child's hand, and can-node in a car.
//!
//! **Which faults?** Those that `gruenspan::page` calls asleep: on an ordinary day nobody notices, and something that happens there shows them. What nobody ever notices is not asked for, and neither is what breaks two guards at once. Apart from that we look at the guards of can-node of which there are two.
//!
//! **What may one do?** Somebody at a bench has a supply from 0 to 30 V that can be clipped on either way round, the resistors 1 ohm, 100 ohm and 10 kohm to put in series with it, a wire, and a meter (1 %, and 1 uA or 1 mV; 10 Mohm). They reach what the board shows: the toys' contacts and the clips for their cells, can-node's plug and
//! the pads on its back. No program runs. One clip is at ground, the other one wherever they like, and two points may be joined. After three seconds, give or take a tenth, they read what the supply gives and the voltage at each point. That is one test.
//!
//! **When does a board pass?** Each reading has limits, from 60 good boards with mixed tolerances, and a tenth of that range and the meter's error on each side.
//!
//! **Who is the judge?** 300 other good boards, and 30 boards with each fault, all with tolerances that nobody has seen. A fault is shown if each of the 30 is found.
//!
//! **Against whom?** Two who do not know what for. They get the board's parts, the list of faults that sleep, with what comes of each, and the same bench. They write down their tests, and the same judge plays them. Limits they do not have to give: they come from the 60 good boards as well.
//!
//! The idea is dead if one of these is so:
//! - fewer than half of the faults on the three boards can be shown from outside;
//! - more than 3 of 300 good boards are called broken, or a good one gets more than its parts stand;
//! - on none of the three boards the tool beats the better one of the two: more faults shown, or as many with fewer tests.
//!
//! Our guess: for the torch two tests, and the persons have the same two. For the lamp three, and one of its faults stays hidden, as nobody can say what a gate does that hangs in the air; the persons miss the transistor that never quite turns on. In can-node a dozen faults or more sleep, and half of them can be shown; the
//! persons find a third. Of its guards that are there twice the capacitors can be told by the time that they take, and the surge stoppers cannot. So the idea lives, on can-node alone.
use can_node::scenes::{guest, node};
use gruenspan::page::asleep;
use gruenspan_worlds::car_12v;

fn main() -> Result<(), String> {
    let (c, p) = node();
    for s in asleep(&car_12v(), &guest(&c, &p), &c.faults(""))? {
        println!("{}", s.names.join(" | "));
        s.wakes().for_each(|(when, what)| println!("    {when}: {what}"));
    }
    Ok(())
}
