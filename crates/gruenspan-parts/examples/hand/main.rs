//! A place that is no vehicle: a child's hand.
//!
//! The two worlds that there are stand on wheels, and both say all that happens as voltages at the supply and at signal lines. Is that enough for a place where nobody has a harness? *Dead if* what happens there
//! cannot be said as voltages at a few pins.
//!
//! So that we do not judge ourselves, two others work for us who do not know what for. One lists what happens to small devices in a child's hand, in a pocket and in a greenhouse, from standards, recalls and
//! reports, and is asked not to leave out what is not electrical. The other designs two toys, as for a product: a lamp that shines when two hands hold its two metal domes, with a controller, and a torch without one that a finger turns on.
//!
//! Written down before either had answered. gruenspan had learned two things by then: a supply has a resistance of its own (three small cells have more than a car's battery), and a guest says what a hand can
//! reach, any two of which something may join: a finger, a coin. The idea is dead if one of these is so:
//! - less than half of what is on the list for a child's hand can be said as a voltage or a resistance at a few pins;
//! - it takes more than these two new words, or the second toy needs a changed line in the place;
//! - the hand finds nothing wrong with either toy, but that a battery is outside of what its maker says it is for.
//!
//! How the list is counted, also written down before it came. Something counts as said if it is a voltage or a resistance between the supply's two ends or between things that can be reached, with a number that
//! somebody has published. It does not count if it could be written as one, but the models do not know what comes of it: electrostatic discharge in nanoseconds is a voltage behind a resistance, and an answer to it from tracks without
//! inductance would be worth nothing. Water counts only between contacts outside; where it goes inside nobody can say.
//!
//! Our guess: of the hand's list just half can be said, of the pocket's a third, and of the greenhouse's two thirds. A third of what can be said is joining, and would not have been a voltage. The lamp fails in three
//! things that happen, one of them a coin that makes its regulator too hot, and the torch in one. Neither minds its cells the wrong way round.
mod toys;
use gruenspan::guest::{Event, Surroundings};
use gruenspan::prelude::*;

fn main() -> Result<(), String> {
    let (mut a, mut b) = (Circuit::new(), Circuit::new());
    let (lamp, torch) = (toys::Lamp.build(&mut a), toys::Torch.build(&mut b));
    println!("{}\n{}", a.check(), b.check());
    let table = Surroundings {
        name: "a table".into(),
        rest: volts(4.5),
        behind: ohms(0.7),
        events: vec![Event::for_good("nothing happens", volts(4.5)).from(volts(4.5), volts(4.5))],
        left_out: vec![],
    };
    println!("{}{}", table.receive(&toys::lamp(&a, &lamp))?, table.receive(&toys::torch(&b, &torch))?);
    Ok(())
}
