//! What JLCPCB can make, and how its machines see our footprints.
use gruenspan::design::{Design, Fill, Limits, Usual};

/// How JLCPCB's models of footprints lie, against ours. Found in their preview for rev C of probe-wink. One that is not here
/// has not been looked at.
const TURNS: [(&str, f64); 3] = [
    ("Package_TO_SOT_SMD:SOT-23", 180.0),
    ("Package_TO_SOT_SMD:TSOT-23-6", 180.0),
    ("Relay_SMD:Relay_2P2T_10x6mm_TE_IMxxG", -90.0),
];

/// Two layers with 1 oz of copper, assembled there, with `gnd` poured on both sides.
pub fn two_layers(design: &mut Design, gnd: &str) {
    // a via's hole may be 0.3 mm at least; the 0.2 mm are those that the footprint of the ESP32-C3 module has
    design.limits = Limits {
        clearance: 0.15,
        track: 0.15,
        via: 0.5,
        ring: 0.13,
        drill: 0.2,
        edge: 0.3,
        hole: 0.25,
        hole_to_hole: 0.5,
    };
    design.usual = Usual { track: 0.25, ..Usual::default() };
    let ground =
        Fill { net: gnd.into(), stitch: Some(3.0), clearance: 0.2, least: 0.25, spoke: 0.4, ..Fill::default() };
    design.fills.push(ground);
    for (footprint, turn) in TURNS.into_iter().filter(|t| design.parts.values().any(|p| p.footprint == t.0)) {
        design.assembly.turns.insert(footprint.into(), turn);
    }
}
