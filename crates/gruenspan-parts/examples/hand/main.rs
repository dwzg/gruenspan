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
//!
//! It came out dead, twice. Of the twenty things on the list for a hand five can be said: something bridges the cells' contacts, twice, all cells are the wrong way round, old ones are mixed with new ones, and
//! salt water. And the hand finds nothing: the lamp gives up at cells with a fifth left, which its designer says, and a coin over the cells draws 40 A from a capacitor only if that has next to no losses,
//! which nobody says of it. (In the first run both toys died of cells the wrong way round. That was the place's fault, not theirs: it turned them round within 10 us and while they touched. A child
//! takes them out first.)
//!
//! `-- parts`: is it the toys that are good, or the hand that is blind? Take out what protects them, one part at a time. That something may join two things stays in gruenspan only if in each toy one part at
//! least is missed by a joining hand alone. Written down before that ran.
mod toys;
use gruenspan::guest::Guest;
use gruenspan::prelude::*;
use gruenspan_worlds::childs_hand;

/// What the hand says to one toy without some of its parts.
fn without<B: Block>(
    toy: &B,
    guest: for<'a> fn(&'a Circuit, &'a B::Ports) -> Guest<'a>,
    parts: &[(&str, bool)],
) -> Result<(), String> {
    let mut hand = childs_hand(3);
    let keep = [
        "an ordinary day",
        "all cells are the wrong way round",
        "it falls, and the cells",
        "the cells are lithium",
        "a pin or a coin",
    ];
    hand.events.retain(|e| keep.iter().any(|k| e.name.starts_with(k)));
    println!("| without | one after the other | joined |\n|---|---|---|");
    for (part, wire) in parts {
        let mut c = Circuit::new();
        if *wire {
            c.wire_instead(part)
        } else {
            c.leave_out(part)
        }
        let ports = toy.build(&mut c);
        let guest = guest(&c, &ports);
        let (mut happens, mut joined) = (vec![], vec![]);
        for met in hand.receive(&guest)?.met {
            let Some(wrong) = met.wrong else { continue };
            // (known of the whole lamp: 40 A from a capacitor without losses)
            if met.event.ends_with("the cells' plus and the cells' minus") {
                continue;
            }
            if met.event.starts_with("a pin") { &mut joined } else { &mut happens }
                .push(format!("{}: {wrong}", met.event));
        }
        println!(
            "| {part}, {} | {} | {} |",
            if *wire { "a wire" } else { "nothing" },
            happens.join("; "),
            joined.join("; ")
        );
    }
    Ok(())
}

fn main() -> Result<(), String> {
    if std::env::args().any(|a| a == "parts") {
        let both = [
            ("guard", true),
            ("guard_r", true),
            ("feeds", true),
            ("leads", true),
            ("up", false),
            ("down", false),
            ("led_r", true),
        ];
        without(&toys::Lamp, toys::lamp, &[&both[..], &[("last", true)]].concat())?;
        return without(&toys::Torch, toys::torch, &both);
    }
    let (mut a, mut b) = (Circuit::new(), Circuit::new());
    let (lamp, torch) = (toys::Lamp.build(&mut a), toys::Torch.build(&mut b));
    println!("{}\n{}", a.check(), b.check());
    let hand = childs_hand(3);
    let (lamp, torch) = (toys::lamp(&a, &lamp), toys::torch(&b, &torch));
    println!("{}\n{}", hand.receive(&lamp)?, hand.receive(&torch)?);
    Ok(())
}
