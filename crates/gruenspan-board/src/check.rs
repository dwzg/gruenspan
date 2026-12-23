//! Is a finished board right? Looks at its geometry only and shares no code with what made it but the arithmetic of
//! areas.
//!
//! A finding is a fact with its place, its measure and its limit. What this checker does not look at is in
//! [`Report::unchecked`], what could not be read in [`Report::unread`]: a board without findings is right as far as
//! was looked.
use crate::layout::{Copper, CopperKind, Layout};
use crate::shape::{Edges, FINE, Gap, Point, Shape, between, near};
use gruenspan::design::Side;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, HashMap};

/// Rounding in files and the polygons that stand for curves, in mm. With 0.0002, gaps drawn at exactly their limit are
/// found by the hundred; with this, one up to 0.001 short passes.
pub const SLACK: f64 = 0.0006;
/// Nearer than this is touching, in mm.
const TOUCH: f64 = 1e-6;
const UNCHECKED: [&str; 7] = [
    "silkscreen",
    "webs of solder mask between pads and openings that bare two nets",
    "spokes that tie pads to pours",
    "slivers and narrow necks",
    "lengths and pairs",
    "holes across the board's edge",
    "whether the parts are the right ones",
];

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Finding {
    /// short, clearance, open, loose, edge, hole, holes, track, via, ring, drill, courtyards, keepout, silkscreen,
    /// outline or design
    pub kind: String,
    pub text: String,
    pub at: Point,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub layer: String,
    /// Ids of the objects.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub items: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<f64>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Report {
    pub findings: Vec<Finding>,
    pub unchecked: Vec<String>,
    pub unread: Vec<String>,
}

impl Report {
    /// Nothing found, and nothing in the board that could not be read.
    pub fn ok(&self) -> bool {
        self.findings.is_empty() && self.unread.is_empty()
    }
}

pub(crate) fn spot(p: Point) -> Point {
    p.map(|v| (v * 1000.0).round() / 1000.0 + 0.0)
}

impl Finding {
    pub(crate) fn new(kind: &str, text: String, at: Point) -> Finding {
        Finding { kind: kind.into(), text, at: spot(at), ..Finding::default() }
    }

    fn on(self, layer: &str) -> Finding {
        Finding { layer: layer.into(), ..self }
    }

    fn of(self, items: &[&str]) -> Finding {
        Finding { items: items.iter().map(|i| i.to_string()).collect(), ..self }
    }

    fn measured(self, value: f64, limit: f64) -> Finding {
        Finding { value: Some(value), limit: Some(limit), ..self }
    }
}

fn say(name: &str, net: &str) -> String {
    if net.is_empty() { name.into() } else { format!("{name} [{net}]") }
}

impl Copper {
    pub(crate) fn say(&self) -> String {
        say(&self.name, &self.net)
    }
}

fn too_near(gap: f64, limit: f64) -> bool {
    gap <= 0.0 || gap < limit - SLACK
}

/// Those nearer than `far` or touching, with 0 for all that touch.
fn neighbours(a: &[&Shape], b: Option<&[&Shape]>, far: f64) -> Vec<(usize, usize, Gap)> {
    let mut out = near(a, b, far + TOUCH);
    out.iter_mut().filter(|n| n.2.mm < TOUCH).for_each(|n| n.2.mm = 0.0);
    out
}

/// Where a pad of a net tie is found: its part, layer and net.
type Pads<'a> = HashMap<(&'a str, usize, &'a str), Vec<&'a Copper>>;

/// Does `other` meet the copper of a net tie only by the tie's pad of its own net?
fn at_its_pad(tie: &Copper, other: &Copper, pads: &Pads) -> bool {
    if !tie.tie || other.net.is_empty() {
        return false;
    }
    let Some(own) = pads.get(&(tie.part.as_str(), tie.layer, other.net.as_str())) else { return false };
    let both = tie.shape.intersection(&other.shape);
    if !both.is_empty() {
        return own.iter().any(|p| p.shape.distance(&both) < SLACK);
    }
    let Some(gap) = tie.shape.gap(&other.shape, f64::INFINITY) else { return false };
    let here = Edges::along(&[gap.from]);
    own.iter().any(|p| p.shape.contains(gap.from) || p.shape.edges().nearest(&here, SLACK).is_some())
}

/// The copper in plated holes, on the layers where the hole has no copper round it.
pub(crate) fn walls(layout: &Layout) -> Vec<Copper> {
    let mut has: HashMap<&str, BTreeMap<usize, &Copper>> = HashMap::new();
    for c in &layout.copper {
        has.entry(&c.id).or_default().insert(c.layer, c);
    }
    let none = BTreeMap::new();
    let mut out = vec![];
    for h in layout.holes.iter().filter(|h| h.plated) {
        let ring = has.get(h.id.as_str()).filter(|_| !h.id.is_empty()).unwrap_or(&none);
        for &n in h.layers.iter().filter(|n| !ring.contains_key(n)) {
            let mut wall = Copper::new(CopperKind::Wall, &h.net, n, h.shape.clone(), &h.name, &h.id);
            if let Some(like) = ring.values().next() {
                (wall.part, wall.clearance, wall.joined) = (like.part.clone(), like.clearance, like.joined.clone());
            }
            out.push(wall);
        }
    }
    out
}

/// The gap between two pieces of copper, from the middle lines of tracks and vias where they have one: a round end is
/// drawn as a polygon just inside its curve, and two of them are off by twice as much.
fn exact(a: &Copper, b: &Copper, gap: f64) -> f64 {
    fn line(c: &Copper) -> Option<(Edges, f64)> {
        let width = c.width.filter(|w| *w > 0.0 && !c.path.is_empty())?;
        Some((Edges::along(&c.path), width / 2.0))
    }
    let (p, q) = (line(a), line(b));
    if gap <= 0.0 || p.is_none() && q.is_none() {
        return gap;
    }
    let less = [&p, &q].into_iter().flatten().map(|l| l.1).sum::<f64>();
    let from = p.as_ref().map_or(a.shape.edges(), |l| &l.0);
    let to = q.as_ref().map_or(b.shape.edges(), |l| &l.0);
    from.nearest(to, f64::INFINITY).map_or(gap, |g| (g.mm - less).max(0.0))
}

/// Copper of different nets nearer than the larger of what the two ask for.
pub fn clearances(layout: &Layout) -> Vec<Finding> {
    let (r, mut found) = (&layout.rules, vec![]);
    let mut pads: Pads = HashMap::new();
    for c in layout.copper.iter().filter(|c| c.kind == CopperKind::Pad) {
        pads.entry((&c.part, c.layer, &c.net)).or_default().push(c);
    }
    let walls = walls(layout);
    for (n, layer) in layout.layers.iter().enumerate() {
        let cu: Vec<&Copper> = layout.copper.iter().chain(&walls).filter(|c| c.layer == n).collect();
        let shapes: Vec<&Shape> = cu.iter().map(|c| &c.shape).collect();
        let asked =
            r.nets.values().copied().chain(r.apart.iter().map(|a| a.2)).chain(cu.iter().filter_map(|c| c.clearance));
        let widest = asked.fold(r.clearance.max(r.default), f64::max);
        for (i, j, gap) in neighbours(&shapes, None, widest) {
            let (a, b) = (cu[i], cu[j]);
            if !a.net.is_empty() && a.net == b.net
                || b.joined.contains(&a.id)
                || a.joined.contains(&b.id)
                || !a.id.is_empty() && a.id == b.id
            {
                continue;
            }
            let drawn = a.kind == CopperKind::Drawing && b.kind == CopperKind::Drawing;
            if drawn && a.part == b.part && a.net.is_empty() && b.net.is_empty() {
                continue; // one drawing in several pieces
            }
            let of = |pour: bool| {
                let all = [a, b].into_iter().filter(move |c| (c.kind == CopperKind::Pour) == pour);
                all.filter_map(|c| c.clearance).reduce(f64::max)
            };
            let limit = of(false).unwrap_or_else(|| {
                let nets = r.of(&a.net).max(r.of(&b.net));
                let nets = r.pair(&a.net, &b.net).map_or(nets, |gap| nets.min(gap));
                nets.max(of(true).unwrap_or(0.0))
            });
            let limit = limit.max(r.clearance).max(r.apart(&a.net, &b.net));
            let mm = if gap.mm < limit + 4.0 * FINE { exact(a, b, gap.mm) } else { gap.mm };
            if too_near(mm, limit) && !at_its_pad(a, b, &pads) && !at_its_pad(b, a, &pads) {
                let kind = if mm <= 0.0 { "short" } else { "clearance" };
                let text = format!("{} and {}: {mm:.3} mm apart, {limit:.3} asked for", a.say(), b.say());
                let f = Finding::new(kind, text, between(gap.from, gap.to)).on(layer).of(&[&a.id, &b.id]);
                found.push(f.measured(mm, limit));
            }
        }
    }
    found
}

/// Which of so many things hang together.
struct Groups(Vec<usize>);

impl Groups {
    fn root(&mut self, mut i: usize) -> usize {
        while self.0[i] != i {
            self.0[i] = self.0[self.0[i]];
            i = self.0[i];
        }
        i
    }

    fn join(&mut self, a: usize, b: usize) {
        let (a, b) = (self.root(a), self.root(b));
        self.0[a] = b;
    }
}

/// Nets whose copper is in more than one piece: "open" where a pad is cut off, "loose" where the piece holds no pad (a
/// track or via that leads nowhere).
pub fn connections(layout: &Layout) -> Vec<Finding> {
    let cu: Vec<&Copper> = layout.copper.iter().filter(|c| !c.net.is_empty()).collect();
    let mut groups = Groups((0..cu.len()).collect());
    // an object is one piece on all its layers if its hole is plated
    let through: BTreeSet<&str> =
        layout.holes.iter().filter(|h| h.plated && !h.id.is_empty()).map(|h| h.id.as_str()).collect();
    let mut first: HashMap<&str, usize> = HashMap::new();
    for (i, c) in cu.iter().enumerate() {
        if matches!(c.kind, CopperKind::Pad | CopperKind::Via) && through.contains(c.id.as_str()) {
            let one = *first.entry(&c.id).or_insert(i);
            groups.join(i, one);
        }
    }
    for n in 0..layout.layers.len() {
        let at: Vec<usize> = (0..cu.len()).filter(|&i| cu[i].layer == n).collect();
        let shapes: Vec<&Shape> = at.iter().map(|&i| &cu[i].shape).collect();
        for (a, b, _) in neighbours(&shapes, None, 0.0) {
            if cu[at[a]].net == cu[at[b]].net {
                groups.join(at[a], at[b]);
            }
        }
    }
    let mut nets: BTreeMap<&str, Vec<(usize, Vec<&Copper>)>> = BTreeMap::new();
    for (i, c) in cu.iter().enumerate() {
        let (root, net) = (groups.root(i), nets.entry(&c.net).or_default());
        match net.iter_mut().find(|p| p.0 == root) {
            Some(piece) => piece.1.push(c),
            None => net.push((root, vec![c])),
        }
    }
    let pad = |piece: &[&Copper]| piece.iter().position(|c| c.kind == CopperKind::Pad);
    let ids = |piece: &[&Copper]| -> Vec<String> {
        piece.iter().map(|c| c.id.clone()).collect::<BTreeSet<_>>().into_iter().collect()
    };
    let mut found = vec![];
    for pieces in nets.values() {
        let mut real: Vec<&Vec<&Copper>> = pieces.iter().map(|p| &p.1).filter(|p| pad(p).is_some()).collect();
        real.sort_by_key(|p| std::cmp::Reverse(p.len()));
        for piece in real.iter().skip(1) {
            let of = |p: &[&Copper]| pad(p).map(|i| p[i].clone()).expect("only pieces with a pad");
            let (cut, main) = (of(piece), of(real[0]));
            let text = format!("{} is not joined to {}", cut.say(), main.name);
            let f = Finding::new("open", text, cut.shape.inner_point()).on(&layout.layers[cut.layer]);
            found.push(Finding { items: ids(piece), ..f });
        }
        for (_, piece) in pieces.iter().filter(|p| pad(&p.1).is_none()) {
            let c = piece[0];
            let f = Finding::new("loose", format!("{} joined to no pad", c.say()), c.shape.inner_point());
            found.push(Finding { items: ids(piece), ..f.on(&layout.layers[c.layer]) });
        }
    }
    found
}

/// Copper too near the board's edge or beyond it. An unplated slot is milled like the edge and counts as one.
pub fn edges(layout: &Layout) -> Vec<Finding> {
    let Some(board) = &layout.outline else {
        return vec![Finding::new("outline", "the board's outline is not closed".into(), [0.0; 2])];
    };
    let (limit, mut found) = (layout.rules.edge, vec![]);
    let cu: Vec<&Copper> = layout.copper.iter().filter(|c| !c.edge && !c.shape.is_empty()).collect();
    for c in &cu {
        let (mm, at) = match board.within(&c.shape) {
            Some(g) if g.mm >= TOUCH => (g.mm, between(g.from, g.to)),
            _ => {
                (0.0, board.edges().nearest(c.shape.edges(), f64::INFINITY).map_or([0.0; 2], |g| between(g.from, g.to)))
            }
        };
        if too_near(mm, limit) {
            let text = format!("{}: {mm:.3} mm from the board's edge, {limit:.3} asked for", c.say());
            found.push(Finding::new("edge", text, at).on(&layout.layers[c.layer]).of(&[&c.id]).measured(mm, limit));
        }
    }
    let slots: Vec<_> = layout.holes.iter().filter(|h| h.slot && !h.plated).collect();
    let (a, b): (Vec<_>, Vec<_>) = (slots.iter().map(|h| &h.shape).collect(), cu.iter().map(|c| &c.shape).collect());
    for (i, j, gap) in neighbours(&a, Some(&b), limit) {
        let (h, c, mm) = (slots[i], cu[j], gap.mm);
        if h.id != c.id && too_near(mm, limit) {
            let text =
                format!("{}: {mm:.3} mm from the slot of {}, {limit:.3} asked for", c.say(), say(&h.name, &h.net));
            let f = Finding::new("edge", text, between(gap.from, gap.to)).on(&layout.layers[c.layer]);
            found.push(f.of(&[&c.id, &h.id]).measured(mm, limit));
        }
    }
    found
}

/// Holes too near foreign copper or each other, or too small.
pub fn holes(layout: &Layout) -> Vec<Finding> {
    let (r, hs, mut found) = (&layout.rules, &layout.holes, vec![]);
    let shapes: Vec<&Shape> = hs.iter().map(|h| &h.shape).collect();
    let own = |c: &Copper| c.clearance.filter(|_| c.kind != CopperKind::Pour);
    let asked = hs.iter().filter_map(|h| h.clearance).chain(layout.copper.iter().filter_map(own));
    let far = asked.fold(r.hole, f64::max);
    for (n, layer) in layout.layers.iter().enumerate() {
        let cu: Vec<&Copper> = layout.copper.iter().filter(|c| c.layer == n).collect();
        for (i, j, gap) in neighbours(&shapes, Some(&cu.iter().map(|c| &c.shape).collect::<Vec<_>>()), far) {
            let (h, c, mm) = (&hs[i], cu[j], gap.mm);
            if !h.layers.contains(&n) || h.id == c.id || !h.net.is_empty() && h.net == c.net || c.joined.contains(&h.id)
            {
                continue;
            }
            let limit = r.hole.max(h.clearance.unwrap_or(0.0)).max(own(c).unwrap_or(0.0));
            if too_near(mm, limit) {
                let of = say(&h.name, &h.net);
                let text = format!("{}: {mm:.3} mm from the hole of {of}, {limit:.3} asked for", c.say());
                let f = Finding::new("hole", text, between(gap.from, gap.to)).on(layer).of(&[&c.id, &h.id]);
                found.push(f.measured(mm, limit));
            }
        }
    }
    for (i, j, gap) in neighbours(&shapes, None, r.hole_to_hole) {
        let (a, b, mm, limit) = (&hs[i], &hs[j], gap.mm, r.hole_to_hole);
        if a.id != b.id && !a.slot && !b.slot && a.layers.iter().any(|n| b.layers.contains(n)) && too_near(mm, limit) {
            let (p, q) = (say(&a.name, &a.net), say(&b.name, &b.net));
            let text = format!("the holes of {p} and {q}: {mm:.3} mm apart, {limit:.3} asked for");
            found.push(Finding::new("holes", text, between(gap.from, gap.to)).of(&[&a.id, &b.id]).measured(mm, limit));
        }
    }
    for h in hs.iter().filter(|h| h.size < r.drill - TOUCH) {
        let text = format!("the hole of {}: {:.3} mm, at least {:.3} asked for", say(&h.name, &h.net), h.size, r.drill);
        found.push(Finding::new("drill", text, h.shape.centroid()).of(&[&h.id]).measured(h.size, r.drill));
    }
    found
}

/// Tracks, vias and the rings round holes below the least the rules allow.
pub fn widths(layout: &Layout) -> Vec<Finding> {
    let (r, mut found, mut seen) = (&layout.rules, vec![], BTreeSet::new());
    for c in &layout.copper {
        let across = match c.kind {
            CopperKind::Track => Some(("track", "width", c.width, r.track)),
            CopperKind::Via => Some(("via", "diameter", c.width, r.via)),
            _ => None,
        };
        for (kind, what, value, limit) in across.into_iter().chain([("ring", "ring round the hole", c.ring, r.ring)]) {
            let Some(value) = value.filter(|v| *v < limit - TOUCH) else { continue };
            if !c.id.is_empty() && !seen.insert((&c.id, kind, value.to_bits())) {
                continue; // the same on another layer
            }
            let text = format!("{}: {what} {value:.3} mm, at least {limit:.3} asked for", c.say());
            let f = Finding::new(kind, text, c.shape.inner_point()).on(&layout.layers[c.layer]);
            found.push(f.of(&[&c.id]).measured(value, limit));
        }
    }
    found
}

/// Parts that stand on each other.
pub fn courtyards(layout: &Layout) -> Vec<Finding> {
    let mut found = vec![];
    for side in [Side::Front, Side::Back] {
        let (names, yards): (Vec<_>, Vec<_>) =
            layout.parts.iter().filter_map(|p| Some((p.name.as_str(), p.on(side)?))).unzip();
        for (i, j, _) in neighbours(&yards, None, 0.0) {
            let both = yards[i].intersection(yards[j]);
            // (drawn on a grid, neighbours overlap by a hair)
            if !both.grown(-0.005).is_empty() {
                let text = format!("{} and {} overlap", names[i], names[j]);
                let f = Finding::new("courtyards", text, both.inner_point()).on(side.name());
                found.push(f.of(&[names[i], names[j]]).measured(both.area().sqrt(), 0.0));
            }
        }
    }
    found
}

/// Copper where an area allows none of its kind.
pub fn keepouts(layout: &Layout) -> Vec<Finding> {
    let mut found = vec![];
    for k in &layout.keepouts {
        for c in layout.copper.iter().filter(|c| k.bans.contains(&c.kind) && k.layers.contains(&c.layer)) {
            if c.shape.overlaps(&k.shape, 1e-6) {
                let name = if k.name.is_empty() { "without a name" } else { &k.name };
                let at = c.shape.gap(&k.shape, f64::INFINITY).map_or([0.0; 2], |g| g.from);
                let f = Finding::new("keepout", format!("{} in the area {name}", c.say()), at);
                found.push(f.on(&layout.layers[c.layer]).of(&[&c.id, &k.id]));
            }
        }
    }
    found
}

/// Print on openings of the solder mask or beyond the edge, and texts that found no place.
pub fn silkscreen(layout: &Layout) -> Vec<Finding> {
    let found = |text: String, at: Point| Finding::new("silkscreen", text, at);
    let mut out: Vec<Finding> =
        layout.unprinted.iter().map(|t| found(format!("no room for the text {t}"), [0.0; 2])).collect();
    for (n, side) in [Side::Front, Side::Back].iter().enumerate() {
        let print: Vec<&Shape> = layout.silk.iter().flat_map(|s| &s[n]).collect();
        let bare: Vec<&Shape> = layout.mask[n].iter().collect();
        for (i, j, gap) in neighbours(&print, Some(&bare), 0.0) {
            if print[i].overlaps(bare[j], 1e-4) {
                out.push(found("print on an opening of the solder mask".into(), gap.from).on(side.name()));
            }
        }
        for s in print {
            if layout.outline.as_ref().is_some_and(|board| s.difference(board).area() > 1e-4) {
                out.push(found("print beyond the board's edge".into(), s.inner_point()).on(side.name()));
            }
        }
    }
    out
}

/// All of the above.
pub fn check(layout: &Layout) -> Report {
    let tests = [connections, clearances, edges, holes, widths, courtyards, keepouts, silkscreen];
    let findings = std::thread::scope(|s| {
        let runs: Vec<_> = tests.into_iter().map(|test| s.spawn(move || test(layout))).collect();
        runs.into_iter().flat_map(|r| r.join().expect("a test that does not panic")).collect()
    });
    let mut lost: Vec<(String, usize)> = vec![];
    let empty =
        layout.pours.iter().filter(|p| !layout.copper.iter().any(|c| c.kind == CopperKind::Pour && c.id == p.id));
    let empty = empty.map(|p| format!("the fill of {} without copper: nobody made it, or it has no room", p.net));
    for u in layout.unread.iter().map(|u| u.0.clone()).chain(empty) {
        match lost.iter_mut().find(|l| l.0 == u) {
            Some(l) => l.1 += 1,
            None => lost.push((u, 1)),
        }
    }
    Report {
        findings,
        unchecked: UNCHECKED
            .iter()
            .filter(|u| **u != "silkscreen" || layout.silk.is_none())
            .map(|u| u.to_string())
            .collect(),
        unread: lost.into_iter().map(|(w, n)| if n > 1 { format!("{w} ({n} times)") } else { w }).collect(),
    }
}
