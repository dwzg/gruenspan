//! Electronics as code.
//!
//! A [`Part`] is something one can buy, a [`Block`] is a circuit made of parts and other blocks. Both are plain
//! types. What is known about one is said once, where it is defined: its pins, what it stands, what must be true of
//! the board around it, and how it behaves. A [`Circuit`] collects that, and from it come
//!
//! - [`Circuit::check`]: whether the numbers work out, before there is any layout;
//! - [`sim::Sim`]: whether it does what it should, in ngspice, and [`sim::stands`]: whether each part outlives it;
//! - [`fault::sabotage`]: which of its parts nobody would miss, what each fault does, and how to find it;
//! - [`pairs`]: which two faults do harm together, though each alone does none;
//! - [`edge::World`]: how far its surroundings may go before it fails;
//! - [`guest::Surroundings`]: whether it would live there, with surroundings that somebody else has written;
//! - [`page::Page`]: all of that as sentences, for whoever builds, buys or repairs it;
//! - [`proof::Bench`]: what to do to a finished board from outside, so that a fault shows that nobody would notice;
//! - [`lesson`]: what the chip on it could learn from what happens there anyway of parts that nobody misses until a bad day;
//! - [`grow::Grower`]: which of its parts have to be there at all, and what for, found by playing against an enemy;
//! - [`know::Insider`]: what the chip on it can find out about the board with its own pins, as a table for its firmware;
//! - [`witness::Court`]: which of its parts do no job, and are there so that the chip notices when others are broken;
//! - [`version::Record`]: what a block has proven to do, kept beside it, and what a change to it means for all who use it;
//! - [`Circuit::design`]: the board as it is meant to be, a [`design::Design`], for placer, router and checker.
//!
//! ```
//! use gruenspan::prelude::*;
//!
//! pins! { pub struct TwoPins { a: Passive "" [1], b: Passive "" [2] } }
//!
//! #[derive(Clone)]
//! struct Resistor(Ohms);
//!
//! impl Part for Resistor {
//!     type Pins = TwoPins;
//!     fn prefix(&self) -> &str { "R" }
//!     fn footprint(&self) -> &str { "Resistor_SMD:R_0805_2012Metric" }
//! }
//!
//! /// A share of a voltage.
//! struct Divider { top: f64, bottom: f64 }
//! struct DividerPorts { input: Node, output: Node, gnd: Node }
//!
//! impl Block for Divider {
//!     type Ports = DividerPorts;
//!     fn build(&self, c: &mut Circuit) -> DividerPorts {
//!         let (input, output, gnd) = (c.node("input"), c.node("output"), c.node("gnd"));
//!         let top = c.part("top", Resistor(ohms(self.top).tol(0.01)));
//!         let bottom = c.part("bottom", Resistor(ohms(self.bottom).tol(0.01)));
//!         c.join((input, top.a));
//!         c.join((output, top.b, bottom.a));
//!         c.join((gnd, bottom.b));
//!         DividerPorts { input, output, gnd }
//!     }
//! }
//!
//! let mut c = Circuit::new();
//! let d = c.block("divider", &Divider { top: 330e3, bottom: 100e3 });
//! c.ground(d.gnd);
//! assert_eq!(c.parts().count(), 2);
//! ```
//!
//! A pin that a part does not have does not compile, and neither do units that do not fit:
//!
//! ```compile_fail
//! use gruenspan::prelude::*;
//! let _ = volts(3.3) + amps(0.1);
//! ```
mod circuit;
pub mod design;
pub mod edge;
pub mod fault;
pub mod grow;
pub mod guest;
pub mod harm;
pub mod know;
pub mod lesson;
pub mod models;
mod names;
pub mod page;
pub mod pairs;
mod part;
pub mod proof;
mod quantity;
mod report;
pub mod rule;
pub mod scene;
pub mod sim;
pub mod version;
pub mod witness;

pub use circuit::{Block, Circuit, Node, Nodes, PartInfo, Placed};
pub use names::Names;
pub use part::{Limit, Need, Part, Pin, PinInfo, PinKind, Pins, Rating, Role};
pub use quantity::{
    Age, Amp, Amps, Basis, Cooler, Farad, Farads, Henries, Henry, Life, Number, Ohm, Ohms, Quantity, Ratio, Second,
    Seconds, Unit, Volt, Volts, Watt, Watts, amps, farads, henries, ohms, ratio, seconds, volts, watts,
};
pub use report::{Claim, Report, State};

/// All one needs to describe parts and circuits.
pub mod prelude {
    pub use crate::design::Side;
    pub use crate::rule::{behind, clear, edge, gap, length, near, other, past, path, side, width};
    pub use crate::sim::{Corner, Deck, Spice};
    pub use crate::{
        Age, Amps, Block, Circuit, Cooler, Farads, Henries, Life, Limit, Need, Node, Ohms, Part, Pin, Placed, Quantity,
        Rating, Ratio, Role, Seconds, Volts, Watts, amps, farads, henries, ohms, pins, ratio, seconds, volts, watts,
    };
}
