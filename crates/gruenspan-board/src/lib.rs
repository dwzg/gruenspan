//! The finished board as geometry, and whether it is right.
//!
//! - [`board::problems`] says what is wrong with a design by itself: a pin without a pad, a pad in two nets.
//! - [`board::draw`] puts the footprints of a design at their places and joins them: a [`layout::Layout`].
//!   [`pour::filled`] makes its fills and [`silk::print`] its print; [`board::finished`] does all three.
//! - [`verdict::judge`] holds that against the design's requirements, its nets, and the ordinary rules of [`check`].
//!   It looks at the geometry only and does not know what made the board.
//! - [`kicad::take`] copies footprints out of KiCad's libraries into the project.
pub mod board;
pub mod check;
pub mod footprint;
pub mod kicad;
pub mod layout;
pub mod pour;
mod sexp;
pub mod shape;
pub mod silk;
pub mod verdict;
pub mod way;
