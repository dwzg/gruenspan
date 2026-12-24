//! Can can-node be changed so that it knows more of itself, for next to nothing?
//!
//! Two of its pins that measure are free. gruenspan looks for the two nets at which they would show the most. Those are built into the circuit with
//! real parts, and it learns and is judged as in `knows.rs`, with the same boards that it has not learned from.
//!
//! Written down before the first run. The idea is dead if one of these is so:
//! - of the 150 faults there were, it notices fewer than 41 now. It was 31;
//! - it calls one of 300 whole boards broken;
//! - what it does not notice, with the new parts' own faults, does not get less by ten. It was 85;
//! - it takes more than four new parts, or anything that was asked of the node does not hold any more.
//!
//! Our guess: gruenspan takes the ignition at the plug, by a divider, and the LED's pin, by a wire. It reckons with 15 more, and built for real there are 13. Of the bus's lines, which looked best
//! as long as nobody asked how long it takes to measure, nothing will be left: the word there is too short.
//!
//! `cargo run --release -p can-node --example ears`
use can_node::inside::insider;
use can_node::scenes::node;
use gruenspan::sim::Corner;
use gruenspan_parts::Esp32C3;

fn main() -> Result<(), String> {
    let (c, p) = node();
    let it = insider(&c, &p);
    let adc = (Esp32C3::ADC, Esp32C3::ADC_OFF);
    for ears in it.ears(&c.faults(""), &[Corner::Lows, Corner::Highs], 15, 2, adc)? {
        println!("{ears}\n");
    }
    Ok(())
}
