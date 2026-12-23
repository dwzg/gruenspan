//! A finished board as plain geometry: what the checker sees. Nothing here knows what made the board.
use crate::shape::{Point, Shape};
use gruenspan::design::Side;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CopperKind {
    Pad,
    Track,
    Via,
    Pour,
    /// What a footprint draws in copper.
    Drawing,
    /// The copper in a plated hole. The checker adds it.
    Wall,
}

/// How a pad wants to be tied to the pour it stands in; nothing leaves it to the pour.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Join {
    /// spokes, solid, none, or plated: spokes to plated holes, solid to the rest.
    pub how: Option<String>,
    /// Round the pad, crossed by the spokes.
    pub gap: Option<f64>,
    /// Of a spoke.
    pub width: Option<f64>,
    /// Of the first of the four spokes in the pad's own frame, degrees.
    pub angle: f64,
    /// How far the pad is turned, degrees anticlockwise.
    pub turn: f64,
}

/// One piece of copper on one layer.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Copper {
    pub kind: CopperKind,
    /// "" is copper of no net.
    pub net: String,
    /// Index into [`Layout::layers`].
    pub layer: usize,
    pub shape: Shape,
    /// For people: "U1.3", "track".
    pub name: String,
    /// The object it belongs to: the same on every layer.
    #[serde(default)]
    pub id: String,
    /// Reference of the part it belongs to.
    #[serde(default)]
    pub part: String,
    /// What it asks for itself, in place of its net's.
    #[serde(default)]
    pub clearance: Option<f64>,
    /// Ids of objects it may touch though their nets differ.
    #[serde(default)]
    pub joined: BTreeSet<String>,
    /// A net tie's own copper: other copper may reach it where its net's pad is.
    #[serde(default)]
    pub tie: bool,
    /// Tracks: as drawn; vias: across.
    #[serde(default)]
    pub width: Option<f64>,
    /// Tracks: the points it is drawn along; vias: their middle.
    #[serde(default)]
    pub path: Vec<Point>,
    /// Vias and plated pads: narrowest copper round the hole.
    #[serde(default)]
    pub ring: Option<f64>,
    /// Meant to reach the board's edge.
    #[serde(default)]
    pub edge: bool,
    #[serde(default)]
    pub join: Option<Join>,
}

impl Copper {
    pub fn new(kind: CopperKind, net: &str, layer: usize, shape: Shape, name: &str, id: &str) -> Copper {
        Copper {
            kind,
            net: net.into(),
            layer,
            shape,
            name: name.into(),
            id: id.into(),
            part: String::new(),
            clearance: None,
            joined: BTreeSet::new(),
            tie: false,
            width: None,
            path: vec![],
            ring: None,
            edge: false,
            join: None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Hole {
    pub net: String,
    pub shape: Shape,
    /// The drill or, for a slot, its width.
    pub size: f64,
    pub plated: bool,
    pub name: String,
    pub id: String,
    /// The copper layers it goes through.
    pub layers: Vec<usize>,
    /// Of a via, or else of a pad.
    pub via: bool,
    pub slot: bool,
    /// What it asks for itself, in place of the board's rule for holes.
    pub clearance: Option<f64>,
}

/// A part's courtyards, none where it has none.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PartArea {
    pub name: String,
    pub front: Option<Shape>,
    pub back: Option<Shape>,
}

impl PartArea {
    pub fn on(&self, side: Side) -> Option<&Shape> {
        match side {
            Side::Front => self.front.as_ref(),
            Side::Back => self.back.as_ref(),
        }
    }
}

/// An area where some kinds of copper may not be.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Keepout {
    pub name: String,
    pub shape: Shape,
    pub layers: Vec<usize>,
    pub bans: Vec<CopperKind>,
    pub id: String,
}

/// An area to be filled with copper of one net round whatever else is there: what is asked for. [`crate::pour::fill`]
/// makes copper of the same id from it. Of pours of one rank the earlier goes first.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Pour {
    pub net: String,
    pub shape: Shape,
    pub layers: Vec<usize>,
    /// What it asks for itself; the nets' and the board's hold as well.
    pub clearance: f64,
    /// No neck of it is narrower.
    pub least: f64,
    /// To pads of its net, as in [`Join::how`]. Vias are always joined solid.
    pub join: String,
    /// Round a pad on spokes.
    pub gap: f64,
    /// Width of a spoke.
    pub spoke: f64,
    /// The highest goes first.
    pub rank: i32,
    /// Its outer corners: "", round or cut.
    pub corner: String,
    pub radius: f64,
    /// Pieces that reach no pad are kept from this size on, in mm2; nothing: none is.
    pub islands: Option<f64>,
    pub name: String,
    pub id: String,
}

/// Least values in mm; 0 asks for nothing.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Rules {
    pub clearance: f64,
    pub track: f64,
    pub via: f64,
    pub ring: f64,
    pub drill: f64,
    pub edge: f64,
    /// Copper to a foreign hole.
    pub hole: f64,
    pub hole_to_hole: f64,
    /// Clearance of nets that are not in `nets`.
    pub default: f64,
    pub nets: BTreeMap<String, f64>,
    /// Two nets that run as a pair, and their gap.
    pub pairs: Vec<(String, String, f64)>,
    /// Two nets, and what they keep at least, whatever else.
    pub apart: Vec<(String, String, f64)>,
}

fn of_two(all: &[(String, String, f64)], a: &str, b: &str) -> Option<f64> {
    all.iter().filter(|(p, q, _)| (p == a && q == b) || (p == b && q == a)).map(|t| t.2).reduce(f64::max)
}

impl Rules {
    /// The clearance of a net.
    pub fn of(&self, net: &str) -> f64 {
        self.nets.get(net).copied().unwrap_or(self.default)
    }

    pub fn pair(&self, a: &str, b: &str) -> Option<f64> {
        of_two(&self.pairs, a, b)
    }

    pub fn apart(&self, a: &str, b: &str) -> f64 {
        of_two(&self.apart, a, b).unwrap_or(0.0)
    }
}

/// Something that was in the source and is not in here.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Unread(pub String, pub f64, pub f64);

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Layout {
    pub name: String,
    /// Copper layers, front to back.
    pub layers: Vec<String>,
    /// The board with its cut-outs; none if it is not closed.
    pub outline: Option<Shape>,
    pub copper: Vec<Copper>,
    pub holes: Vec<Hole>,
    pub parts: Vec<PartArea>,
    pub keepouts: Vec<Keepout>,
    /// What is asked for; the copper made of it is in `copper`.
    pub pours: Vec<Pour>,
    pub rules: Rules,
    /// Openings in the solder mask, front and back.
    pub mask: [Vec<Shape>; 2],
    pub paste: [Vec<Shape>; 2],
    /// Print, front and back; none: nobody has looked at it.
    pub silk: Option<[Vec<Shape>; 2]>,
    /// Texts that were asked for and found no place.
    pub unprinted: Vec<String>,
    pub unread: Vec<Unread>,
}

impl Layout {
    pub fn new(name: &str, layers: &[&str], outline: Option<Shape>) -> Layout {
        let layers = layers.iter().map(|l| l.to_string()).collect();
        Layout { name: name.into(), layers, outline, ..Layout::default() }
    }

    /// Lay a track along the points.
    pub fn track(&mut self, net: &str, layer: usize, path: &[Point], width: f64, id: &str) {
        let shape = Shape::stroke(path, width);
        let track = Copper::new(CopperKind::Track, net, layer, shape, "track", id);
        self.copper.push(Copper { width: Some(width), path: path.to_vec(), ..track });
    }

    /// Set a via through all layers. The mask covers it.
    pub fn via(&mut self, net: &str, at: Point, size: f64, drill: f64, id: &str) {
        let shape = Shape::disc(at, size / 2.0);
        for n in 0..self.layers.len() {
            let via = Copper::new(CopperKind::Via, net, n, shape.clone(), "via", id);
            self.copper.push(Copper { ring: Some((size - drill) / 2.0), width: Some(size), path: vec![at], ..via });
        }
        self.holes.push(Hole {
            net: net.into(),
            shape: Shape::disc(at, drill / 2.0),
            size: drill,
            plated: true,
            name: "via".into(),
            id: id.into(),
            layers: (0..self.layers.len()).collect(),
            via: true,
            slot: false,
            clearance: None,
        });
    }

    /// The indices of the copper layers named "front", "back", "inner" (all of them), or by their own name.
    pub fn layers_named(&self, names: &[impl AsRef<str>]) -> Vec<usize> {
        let last = self.layers.len() - 1;
        let mut out = BTreeSet::new();
        for n in names {
            match n.as_ref() {
                "front" => _ = out.insert(0),
                "back" => _ = out.insert(last),
                "inner" => out.extend(1..last),
                n => out.extend(self.layers.iter().position(|l| l == n)),
            }
        }
        out.into_iter().collect()
    }
}
