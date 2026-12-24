//! Growing can-node against an enemy: does what is left make sense, or does it only please the models?
//!
//! For each part it was written down before the first run whether it would be right to take it out. Most of the reasons are older: they
//! stand in `scenes.rs` since sabotage asked for them. They stay as they were, right or not: what came of it is in `docs/concept.md`. The idea is dead if, with all help, more parts go wrongly than rightly.
//!
//! `cargo run --release -p can-node --example grow -- 0`: 0 is the world alone, with models that are believed blindly; 1 is with an enemy; 2 is with
//! models that say what they rest on; 3 is that without an enemy.
use can_node::scenes::{guest, scenes};
use can_node::{CanNode, Ports};
use gruenspan::grow::Grower;
use gruenspan::prelude::*;
use gruenspan_worlds::car_12v;

/// Would it be right to go without it?
const RIGHT: bool = true;
const WRONG: bool = false;

const BEFORE: [(&str, bool, &str); 34] = [
    ("input.reverse", WRONG, "a reversed battery"),
    ("input.surge", WRONG, "surges, and a battery that comes off"),
    ("input.bulk", WRONG, "gaps and surges"),
    ("converter.cin", RIGHT, "TI asks for 1 uF, and there are 2.2 beside it"),
    ("converter.cin2", RIGHT, "one of the two is enough for TI. Both: wrong"),
    ("converter.cin3", RIGHT, "one of the two is enough for TI. Both: wrong"),
    ("converter.boot", WRONG, "the switch does not open without it"),
    ("converter.enable", RIGHT, "the converter pulls the pin up by itself"),
    ("converter.diode", WRONG, "the coil's current has nowhere to go"),
    ("converter.coil", WRONG, "no converter without it"),
    ("converter.cout", RIGHT, "10 uF are enough for TI. Both: wrong"),
    ("converter.cout2", RIGHT, "10 uF are enough for TI. Both: wrong"),
    ("converter.divider.high", WRONG, "it says how much"),
    ("converter.divider.low", WRONG, "it says how much"),
    ("mcu.small", WRONG, "Espressif asks for it, and tracks have inductance"),
    ("mcu.bulk", WRONG, "Espressif asks for it, and tracks have inductance"),
    ("mcu.wait", WRONG, "EN has to wait for the supply"),
    ("mcu.pull_en", WRONG, "EN would float"),
    ("mcu.strap2", WRONG, "it would not start its program"),
    ("mcu.strap8", WRONG, "it would not start its program"),
    ("mcu.strap9", WRONG, "against noise, of which no scene has any"),
    ("mcu.led", WRONG, "the light"),
    ("mcu.led_r", WRONG, "the light"),
    ("bus.guard", WRONG, "surges on the bus"),
    ("bus.small", WRONG, "TI asks for it, and tracks have inductance"),
    ("bus.quiet", WRONG, "against noise, of which no scene has any"),
    ("bus.end", RIGHT, "the termination is an option, and not soldered in"),
    ("bus.ends", RIGHT, "the termination is an option, and not soldered in"),
    ("ignition.filter", WRONG, "against noise, of which no scene has any"),
    ("ignition.clamp", RIGHT, "only for more than 50 V that stay. With the filter gone as well: wrong"),
    ("ignition.switch", WRONG, "it would not know the ignition"),
    ("ignition.pull_up", WRONG, "it would not know the ignition"),
    ("level.filter", WRONG, "against noise, and Espressif's ADC is as good as it says only with 100 nF"),
    ("converter.ic", WRONG, "the converter"),
];
/// Pairs of which one may go and not both.
const ONE_OF: [[&str; 2]; 3] = [
    ["converter.cin2", "converter.cin3"],
    ["converter.cout", "converter.cout2"],
    ["ignition.filter", "ignition.clamp"],
];

fn main() -> Result<(), String> {
    let args: Vec<usize> = std::env::args().filter_map(|a| a.parse().ok()).collect();
    let way = args.first().copied().unwrap_or(2);
    let car = car_12v();
    // without its ears: they do nothing in the scenes, so it would only take them out
    let build = |c: &mut Circuit| CanNode { ears: false, ..CanNode::default() }.build(c);
    let mut grower = Grower::new(&car, build, guest).scenes(|c, p: &Ports| scenes(c, p));
    for (path, why) in [("plug", "the outside"), ("mcu.ic", "the controller"), ("bus.ic", "the bus")] {
        grower = grower.keep(path, why);
    }
    for pad in ["en", "boot", "dm", "dp", "t3v3", "tgnd"] {
        grower = grower.keep(pad, "a hand with a probe");
    }
    if way < 2 {
        grower = grower.blind();
    }
    if way == 0 || way == 3 {
        grower = grower.alone();
    }
    let start = std::time::Instant::now();
    let out = grower.grow(8)?;
    println!("{out}\n{:.0} s\n", start.elapsed().as_secs_f64());

    let gone = |path: &str| out.gone.iter().any(|g| g.0 == path);
    let (mut right, mut wrong) = (vec![], vec![]);
    for (path, _) in &out.gone {
        let said = BEFORE.iter().find(|b| b.0 == path);
        let both = ONE_OF.iter().any(|pair| pair[1] == path && gone(pair[0]));
        match said {
            Some((_, RIGHT, why)) if !both => right.push(format!("{path}: {why}")),
            Some((_, _, why)) => wrong.push(format!("{path}: {why}")),
            None => println!("nobody has thought of {path}"),
        }
    }
    println!("{} rightly:\n  {}\n{} wrongly:\n  {}", right.len(), right.join("\n  "), wrong.len(), wrong.join("\n  "));
    for beyond in [false, true] {
        let j = grower.judge(&out, 7, 80, beyond)?;
        println!(
            "\njudged by attacks it has never seen{}: {} of {} lost",
            if beyond { ", values beyond their tolerances" } else { "" },
            j.lost.len(),
            j.fair
        );
        j.lost.iter().take(4).for_each(|l| println!("  {l}"));
    }
    println!("\n{} attacks that the first one does not stand either:", out.weak.len());
    out.weak.iter().take(12).for_each(|w| println!("  {w}"));
    println!("{:.0} s", start.elapsed().as_secs_f64());
    Ok(())
}
