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
//! What came of it, on 2026-12-24:
//! - The first answer was a wire from the chip to a line of the bus, behind 120 ohm. A broken harness may put 16 V there, and nobody had said so of that net. Since then only
//!   nets count of which somebody has said what they may have. With that rule the ignition was missing too: nobody had said that either, and now its block does.
//! - The second was our guess, with 14 more. Built with real parts there are 16 more: 47 of 150, and none of the new parts' own faults goes unnoticed. No false alarm in 300.
//! - It proposed a divider by 6.4. Built is one by 11, from resistors that are on the board already.
//!
//! `cargo run --release -p can-node --example ears`
use can_node::inside::insider;
use can_node::{CanNode, circuit};
use gruenspan::sim::Corner;
use gruenspan_parts::Esp32C3;

fn main() -> Result<(), String> {
    let (c, p) = circuit(&CanNode { ears: false, ..CanNode::default() });
    let it = insider(&c, &p);
    let adc = (Esp32C3::ADC, Esp32C3::ADC_OFF);
    for ears in it.ears(&c.faults(""), &[Corner::Lows, Corner::Highs], 15, 2, adc)? {
        println!("{ears}\n");
    }
    Ok(())
}
