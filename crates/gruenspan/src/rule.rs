//! What must be true of the finished board, stated by the block it matters to.
use crate::circuit::{Node, Nodes, PartId, Placed};
use crate::design::Side;
use crate::part::{Part, Pin};

/// A rule before the board has its names. [`Circuit::require`](crate::Circuit::require) takes it with its reason.
#[derive(Clone, Debug)]
pub struct Rule {
    pub(crate) what: What,
    pub(crate) limit: Option<f64>,
    pub(crate) vias: u32,
    pub(crate) layers: Vec<String>,
}

#[derive(Clone, Debug)]
pub(crate) enum What {
    Near(Pin, Pin),
    Path(Pin, Pin),
    Past(Pin, Pin, Pin),
    Behind(Pin, Pin),
    Clear(Vec<Pin>, Vec<Node>),
    Length(Vec<Node>),
    Width(Vec<Node>),
    Gap(Vec<Node>, Vec<Node>),
    Side(Vec<PartId>, Side),
    Edge(Vec<PartId>),
    Other(String),
}

impl Rule {
    fn new(what: What, limit: Option<f64>) -> Self {
        Rule { what, limit, vias: 0, layers: vec!["front".into()] }
    }

    /// For a path: with so many vias at most. Without this, none.
    pub fn vias(self, most: u32) -> Self {
        Rule { vias: most, ..self }
    }

    /// For a clear area: on these layers. Without this, on the front.
    pub fn on(self, layers: &[&str]) -> Self {
        Rule { layers: layers.iter().map(|l| l.to_string()).collect(), ..self }
    }
}

fn nodes(all: impl Nodes) -> Vec<Node> {
    let mut out = vec![];
    all.each(&mut |n| out.push(n));
    out
}

/// Two pins within so many mm, middle to middle.
pub fn near(a: Pin, b: Pin, mm: f64) -> Rule {
    Rule::new(What::Near(a, b), Some(mm))
}

/// The way through the copper from one pin to the other at most so many mm long, without a via.
pub fn path(a: Pin, b: Pin, mm: f64) -> Rule {
    Rule::new(What::Path(a, b), Some(mm))
}

/// Every way through the copper from `a` to `b` leads over `guard`, or past it with a stub of so many mm at most: what
/// comes in at `a` meets the guard first.
pub fn past(guard: Pin, a: Pin, b: Pin, mm: f64) -> Rule {
    Rule::new(What::Past(guard, a, b), Some(mm))
}

/// For a block, which does not know what will hang on its nets: all that joins this net from outside the block reaches
/// `pin` only past `guard`, as with [`past`]. It works both ways: the pin may be what is to be guarded, or where the
/// surge comes in.
pub fn behind(guard: Pin, pin: Pin, mm: f64) -> Rule {
    Rule::new(What::Behind(guard, pin), Some(mm))
}

/// The area round these pins, and so many mm more, holds no copper but that of `nets` and of the pins' own parts.
pub fn clear(pins: impl IntoIterator<Item = Pin>, nets: impl Nodes, margin: f64) -> Rule {
    Rule::new(What::Clear(pins.into_iter().collect(), nodes(nets)), Some(margin))
}

/// The tracks of each net at most so many mm long in all.
pub fn length(nets: impl Nodes, mm: f64) -> Rule {
    Rule::new(What::Length(nodes(nets)), Some(mm))
}

/// Every track of these nets at least so many mm wide.
pub fn width(nets: impl Nodes, mm: f64) -> Rule {
    Rule::new(What::Width(nodes(nets)), Some(mm))
}

/// The copper of these nets at least so many mm from that of the others, on every layer.
pub fn gap(nets: impl Nodes, others: impl Nodes, mm: f64) -> Rule {
    Rule::new(What::Gap(nodes(nets), nodes(others)), Some(mm))
}

/// The part on that side of the board.
pub fn side<P: Part>(part: &Placed<P>, side: Side) -> Rule {
    Rule::new(What::Side(vec![part.id()], side), None)
}

/// The part at most so many mm from the board's edge.
pub fn edge<P: Part>(part: &Placed<P>, mm: f64) -> Rule {
    Rule::new(What::Edge(vec![part.id()]), Some(mm))
}

/// Something only a person can look at.
pub fn other(text: impl Into<String>) -> Rule {
    Rule::new(What::Other(text.into()), None)
}
