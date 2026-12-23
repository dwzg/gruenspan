//! Parts and circuits that know of no board.
//!
//! The behaviour here is simple and our own, not the makers' models. Numbers nobody has held against a datasheet yet
//! are marked as unchecked, and whatever rests on them is reported as such.
mod circuits;
pub mod jlcpcb;
mod joints;
mod parts;
mod supply;

pub use circuits::*;
pub use parts::*;
pub use supply::*;
