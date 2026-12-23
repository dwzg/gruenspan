//! The tracks of a board: a layout as a problem for the router, and its answer as tracks and vias.
//!
//! Fills count as connections. The router is told what hangs together in a fill as it is now, and lays a track only
//! where other tracks have cut that. Then the fills are made again round the new tracks, and what is still apart is
//! routed in a further pass. Inner layers that fills cover for the most part are planes: no tracks there, and what is
//! not on them reaches them by a via.
//!
//! The pads of a `path` are joined first, by tracks of their own whatever fill is there, and an area to be `clear` is
//! closed to other nets then. Of the other requirements `length` makes a net's way dearer, `width` sets the least width,
//! and the nets of a `gap` keep apart where they find a way to. Whether that was enough, the verdict says; nothing here
//! is taken for granted.
use crate::cover::{cover, line, outlines, round_all};
use gruenspan::design::{Design, Requirement};
use gruenspan_board::board::{Footprints, Routed, Track, Via, draw};
use gruenspan_board::layout::{Copper, CopperKind, Layout};
use gruenspan_board::pour::filled;
use gruenspan_board::shape::{Edges, Point, Shape, dist};
use gruenspan_route::problem::{self, Keepout, Net, Problem, Role, Solution};
use gruenspan_route::race;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::f64::consts::PI;

/// What a via costs, mm of track.
pub const VIA: f64 = 3.0;
/// The same for what a `path` joins, where vias are counted.
const FIRST: f64 = 30.0;
/// mm: ways that may be no longer are laid before all others.
const TIGHT: f64 = 10.0;
/// mm round a pad that stay open for its own net where an area is closed to others.
const OUT: f64 = 0.5;
/// mm that tracks keep from a plated pad that hangs in a fill by its spokes, where they can.
const ROOM: f64 = 0.8;
/// An inner layer filled by more than this share of the board is a plane.
const PLANE: f64 = 0.5;
/// After so many rounds of the router a freer way of routing is tried.
const ROUNDS: u32 = 30;
/// Orders of the nets tried then.
const RACE: u64 = 4;
/// The router is called so many times at most, each time with the fills made anew round the last tracks.
const PASSES: usize = 4;
/// The grid is 0.05 mm where that makes no more cells than this, else 0.1 mm.
const CELLS: f64 = 6e6;
/// Height of the bands that stand for a closed area that is no rectangle, mm.
const BAND: f64 = 0.2;
/// Nearer than this is touching, mm.
const TOUCH: f64 = 1e-6;

/// How the router is to go about it.
#[derive(Clone, Debug)]
pub struct Manner {
    /// A connection without a way at its width may be as narrow as the manufacturer allows, not only as narrow as the
    /// usual track.
    pub narrow: bool,
    /// Tracks may also run through inner layers that are filled, but for one of each net.
    pub few: bool,
    pub rounds: u32,
}

impl Default for Manner {
    fn default() -> Manner {
        Manner { narrow: false, few: false, rounds: ROUNDS }
    }
}

/// Which manners are tried. The second takes many times as long, and another placement may do without it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Ways {
    /// Planes whole, tracks at their width.
    First,
    /// Tracks on inner layers that are filled too, all but one for each net, and narrower where one finds no way; in
    /// several orders of the nets side by side, of which the first to come clean is taken.
    Second,
    /// The second where the first leaves something apart.
    Both,
}

/// Pads that are to be joined by tracks of their own.
#[derive(Clone, Debug, PartialEq)]
pub struct Group {
    pub net: String,
    pub pads: Vec<String>,
    pub weight: f64,
}

// ---- what is there
/// A pad, track or via with all its layers: what the router takes for one.
struct Item<'a> {
    copper: Vec<&'a Copper>,
    /// Radius.
    hole: f64,
    plated: bool,
}

impl Item<'_> {
    fn first(&self) -> &Copper {
        self.copper[0]
    }

    fn is_pad(&self) -> bool {
        self.first().kind == CopperKind::Pad
    }

    fn on(&self, layer: usize) -> impl Iterator<Item = &Shape> {
        self.copper.iter().filter(move |c| c.layer == layer).map(|c| &c.shape)
    }

    /// As shapes on the routing layers. `index`: their numbers by copper layer.
    fn shapes(&self, index: &BTreeMap<usize, usize>) -> Vec<problem::Shape> {
        let mut groups: Vec<(&Copper, Vec<usize>)> = vec![];
        for c in &self.copper {
            if let Some(&n) = index.get(&c.layer) {
                match groups.iter_mut().find(|g| g.0.shape == c.shape) {
                    Some(g) => g.1.push(n),
                    None => groups.push((c, vec![n])),
                }
            }
        }
        let mut out = vec![];
        for (c, mut layers) in groups {
            layers.sort_unstable();
            let own = match (c.width, &c.path[..]) {
                (Some(w), [at]) => vec![line(*at, *at, w / 2.0)],
                (Some(w), path) if !path.is_empty() => path.windows(2).map(|p| line(p[0], p[1], w / 2.0)).collect(),
                _ => outlines(&c.shape),
            };
            let pad = self.is_pad();
            out.extend(own.into_iter().map(|s| problem::Shape { layers: layers.clone(), pad, ..s }));
        }
        if let Some(s) = out.first_mut() {
            s.hole = self.hole;
        }
        out
    }
}

/// What lies on a board but fills, and what of it hangs together.
struct Board<'a> {
    layout: &'a Layout,
    items: Vec<Item<'a>>,
    /// Holes without copper: their shape and radius.
    bare: Vec<(&'a Shape, f64)>,
    by_net: BTreeMap<&'a str, Vec<usize>>,
}

/// Items by their number, then the layout's copper: which of them are one.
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

impl<'a> Board<'a> {
    fn new(layout: &'a Layout) -> Board<'a> {
        let (mut items, mut index): (Vec<Item>, HashMap<&str, usize>) = Default::default();
        for c in layout.copper.iter().filter(|c| c.kind != CopperKind::Pour) {
            let known = (!c.id.is_empty()).then(|| *index.entry(&c.id).or_insert(items.len()));
            match known.filter(|&i| i < items.len()) {
                Some(i) => items[i].copper.push(c),
                None => items.push(Item { copper: vec![c], hole: 0.0, plated: false }),
            }
        }
        let mut bare = vec![];
        for h in &layout.holes {
            let item = index.get(h.id.as_str()).copied();
            if let Some(i) = item {
                (items[i].hole, items[i].plated) = (h.size / 2.0, h.plated);
            }
            if item.is_none() || !h.plated {
                let [x0, y0, x1, y1] = h.shape.bounds();
                bare.push((&h.shape, (x1 - x0).max(y1 - y0) / 2.0));
            }
        }
        let mut by_net: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
        for (i, it) in items.iter().enumerate() {
            let net = it.copper[0].net.as_str();
            if !net.is_empty() {
                by_net.entry(net).or_default().push(i);
            }
        }
        Board { layout, items, bare, by_net }
    }

    /// The fills of a net: the number of the copper, and it.
    fn fills(&self, net: &str) -> impl Iterator<Item = (usize, &'a Copper)> {
        let all = self.layout.copper.iter().enumerate();
        all.filter(move |(_, c)| c.kind == CopperKind::Pour && c.net == net)
    }

    /// The number of a fill in [`Groups`].
    fn fill(&self, copper: usize) -> usize {
        self.items.len() + copper
    }

    /// Which items touch, and which hang in one fill on a layer that `solid` says.
    fn joined(&self, solid: impl Fn(usize) -> bool) -> Groups {
        let mut groups = Groups((0..self.items.len() + self.layout.copper.len()).collect());
        for (net, mine) in &self.by_net {
            for layer in 0..self.layout.layers.len() {
                let own = mine.iter().flat_map(|&i| self.items[i].on(layer).map(move |s| (i, s)));
                let fills = self.fills(net).filter(|(_, c)| c.layer == layer && solid(layer));
                let here: Vec<(usize, &Shape)> = own.chain(fills.map(|(k, c)| (self.fill(k), &c.shape))).collect();
                let shapes: Vec<&Shape> = here.iter().map(|h| h.1).collect();
                for (a, b, _) in gruenspan_board::shape::near(&shapes, None, TOUCH) {
                    groups.join(here[a].0, here[b].0);
                }
            }
        }
        groups
    }
}

/// The number of pieces its pads are in, for each net in more than one, fills counted as they are.
pub fn apart(layout: &Layout) -> BTreeMap<String, usize> {
    let board = Board::new(layout);
    let mut groups = board.joined(|_| true);
    let mut pieces = |mine: &[usize]| {
        let pads = mine.iter().filter(|&&i| board.items[i].is_pad());
        pads.map(|&i| groups.root(i)).collect::<BTreeSet<_>>().len()
    };
    board.by_net.iter().map(|(net, mine)| (net.to_string(), pieces(mine))).filter(|(_, n)| *n > 1).collect()
}

fn outline(layout: &Layout) -> &Shape {
    layout.outline.as_ref().expect("a board whose edge closes")
}

/// The inner layers that fills cover for the most part. few: of these only the fullest one of each net.
pub fn planes(layout: &Layout, few: bool) -> BTreeSet<usize> {
    let last = layout.layers.len() - 1;
    let mut area: BTreeMap<usize, BTreeMap<&str, f64>> = BTreeMap::new();
    for c in layout.copper.iter().filter(|c| c.kind == CopperKind::Pour && 0 < c.layer && c.layer < last) {
        *area.entry(c.layer).or_default().entry(&c.net).or_default() += c.shape.area();
    }
    let much = PLANE * outline(layout).area();
    area.retain(|_, of| of.values().sum::<f64>() > much);
    if !few {
        return area.into_keys().collect();
    }
    // (of equals the one nearest to a face: most tracks run there)
    let rank = |n: usize, mm2: f64| (mm2.round() as i64, -(n.min(last - n) as i64), -(n as i64));
    let nets: BTreeSet<&str> = area.values().flat_map(|of| of.keys().copied()).collect();
    let fullest = |net: &&str| {
        let on = area.iter().filter_map(|(&n, of)| Some((rank(n, *of.get(net)?), n)));
        on.max().map(|m| m.1)
    };
    nets.iter().filter_map(fullest).collect()
}

// ---- what is asked for
/// Which nets are quiet and which noisy, and how far apart, from the gaps asked for, as far as two sides can hold them.
fn sides(design: &Design) -> (BTreeMap<&str, Role>, f64) {
    let (mut role, mut far): (BTreeMap<&str, Role>, f64) = (BTreeMap::new(), 0.0);
    for r in design.requirements.iter().filter(|r| r.kind == "gap") {
        let Some(limit) = r.limit.filter(|l| *l > 0.0) else { continue };
        let has = |names: &[String], what: Role| names.iter().any(|n| role.get(n.as_str()) == Some(&what));
        let (a, b) = match has(&r.of, Role::Noisy) || has(&r.to, Role::Quiet) {
            true => (Role::Noisy, Role::Quiet),
            false => (Role::Quiet, Role::Noisy),
        };
        if !has(&r.of, b) && !has(&r.to, a) {
            // (else the verdict will have to say so)
            role.extend(r.of.iter().map(|n| (n.as_str(), a)).chain(r.to.iter().map(|n| (n.as_str(), b))));
            far = far.max(limit);
        }
    }
    (role, far)
}

/// The pads that a `path` joins: those that hang together by such ways are laid as one. short: only ways of at most
/// [`TIGHT`] mm, else all.
pub fn first(design: &Design, short: bool) -> Vec<Group> {
    let on: HashMap<&str, &str> =
        design.nets.iter().flat_map(|(n, net)| net.pads.iter().map(move |p| (p.as_str(), n.as_str()))).collect();
    let filled = |net: &str| design.fills.iter().any(|f| f.net == net);
    // (pads that hang together, and the shortest way asked for between any of them)
    let mut groups: Vec<(Vec<&str>, f64)> = vec![];
    let mut join = |a, b, limit: f64| {
        let mut one = (vec![a, b], limit);
        groups.retain_mut(|g| {
            let meets = g.0.contains(&a) || g.0.contains(&b);
            if meets {
                one.0.append(&mut g.0);
                one.1 = one.1.min(g.1);
            }
            !meets
        });
        groups.push(one);
    };
    for r in design.requirements.iter().filter(|r| r.kind == "path") {
        let (a, b, limit) = (r.of[0].as_str(), r.to[0].as_str(), r.limit.unwrap_or(f64::INFINITY));
        if on.contains_key(a) && on.get(a) == on.get(b) && (limit <= TIGHT || !short) {
            join(a, b, limit);
        }
    }
    // what may run through an area kept for some nets has to do so before it is closed
    for r in design.requirements.iter().filter(|r| r.kind == "clear") {
        let mut here: BTreeMap<&str, &str> = BTreeMap::new();
        for pad in &r.of {
            if let Some(&net) = on.get(pad.as_str()).filter(|n| r.to.iter().any(|t| t == **n) && !filled(n)) {
                match here.get(net) {
                    Some(before) => join(before, pad, f64::INFINITY),
                    None => _ = here.insert(net, pad),
                }
            }
        }
    }
    let mut out: Vec<Group> = groups
        .into_iter()
        .map(|(pads, limit)| Group {
            net: on[pads[0]].into(),
            pads: pads.into_iter().collect::<BTreeSet<_>>().into_iter().map(String::from).collect(),
            weight: (2.0 * TIGHT / limit).max(1.0),
        })
        .collect();
    out.sort_by(|a, b| (&a.net, &a.pads).cmp(&(&b.net, &b.pads)));
    out
}

/// By layer: what no track or via may enter, for the areas to be `clear`. Where nets without a fill are allowed in one,
/// theirs are the first ones laid, and only after them it is closed, but for the way out of their own pads.
fn kept(layout: &Layout, design: &Design, first: bool) -> Vec<(usize, Shape)> {
    let mut out = vec![];
    let pads = || layout.copper.iter().filter(|c| c.kind == CopperKind::Pad);
    let filled = |net: &String| design.fills.iter().any(|f| f.net == *net);
    for r in design.requirements.iter().filter(|r| r.kind == "clear" && (!first || r.to.iter().all(filled))) {
        let around = Shape::union(pads().filter(|c| r.of.contains(&c.name)).map(|c| &c.shape));
        let area = around.hull().grown(r.limit.unwrap_or(0.0));
        for n in layout.layers_named(&r.layers) {
            let own = pads().filter(|c| c.layer == n && r.to.contains(&c.net)).map(|c| c.shape.grown(OUT));
            out.push((n, area.difference(&Shape::union(&own.collect::<Vec<_>>()))));
        }
    }
    out
}

/// By layer: openings in the mask that are not for a pad. A track there would lie bare.
fn opened(layout: &Layout) -> Vec<(usize, Shape)> {
    let mut out = vec![];
    for (n, side) in [(0, 0), (layout.layers.len() - 1, 1)] {
        let pads: Vec<_> = layout.copper.iter().filter(|c| c.kind == CopperKind::Pad && c.layer == n).collect();
        let own = |s: &&Shape| !pads.iter().any(|p| p.shape.touches(s));
        out.extend(layout.mask[side].iter().filter(own).map(|s| (n, s.clone())));
    }
    out
}

/// What a requirement of this kind asks of a net, the most of several.
fn asked(design: &Design, kind: &str, net: &str) -> Option<f64> {
    let of = |r: &&Requirement| r.kind == kind && r.of.iter().any(|n| n == net);
    design.requirements.iter().filter(of).filter_map(|r| r.limit).reduce(f64::max)
}

// ---- the problem
/// The problem for a layout with its fills made, and the copper layers it lays tracks on. first: what is to be joined
/// now, and nothing else; if empty, all that is apart.
pub fn problem(layout: &Layout, design: &Design, manner: &Manner, first: &[Group]) -> (Problem, Vec<usize>) {
    let (rules, limits, usual) = (&layout.rules, &design.limits, &design.usual);
    let inner = planes(layout, manner.few);
    let routing: Vec<usize> = (0..layout.layers.len()).filter(|n| !inner.contains(n)).collect();
    let index: BTreeMap<usize, usize> = routing.iter().enumerate().map(|(k, &n)| (n, k)).collect();
    let board = Board::new(layout);
    let items = &board.items;
    let mut groups = board.joined(|n| inner.contains(&n));
    let edge = outline(layout);
    let area @ [x0, y0, x1, y1] = edge.bounds();
    let cells = (x1 - x0) * (y1 - y0) * routing.len() as f64 / (0.05 * 0.05);
    let step = if cells < CELLS { 0.05 } else { 0.1 };

    let (role, far) = sides(design);
    let role_of = |net: &str| role.get(net).copied().unwrap_or_default();
    let keep = |net: &str| rules.clearance.max(rules.of(net));
    let base = |name: &str| {
        let least = asked(design, "width", name).unwrap_or(0.0);
        let width = design.nets[name].track.unwrap_or(usual.track).max(least);
        let thin = if manner.narrow { limits.track.max(0.01) } else { width.min(usual.track) };
        Net {
            name: name.into(),
            width,
            narrow: Some(width.min(thin.max(least))),
            clearance: keep(name),
            weight: if asked(design, "length", name).is_some() { 3.0 } else { 1.0 },
            role: role_of(name),
            pieces: vec![],
            plane: vec![],
            pours: vec![],
        }
    };
    let shapes = |ids: &[usize]| ids.iter().flat_map(|&i| items[i].shapes(&index)).collect::<Vec<_>>();
    // the parts of a net that are apart, in the order of their first member's name
    let split = |groups: &mut Groups, mine: &[usize]| {
        let mut out: Vec<(usize, Vec<usize>)> = vec![];
        for &i in mine {
            let root = groups.root(i);
            match out.iter_mut().find(|p| p.0 == root) {
                Some(p) => p.1.push(i),
                None => out.push((root, vec![i])),
            }
        }
        out.sort_by_key(|p| &items[p.1[0]].first().id);
        out
    };

    let mut nets = vec![];
    // items that are pieces of a net, and need not be told as something in the way
    let mut own: HashSet<usize> = HashSet::new();
    let mut rooms = vec![];
    let mut bound = board.joined(|_| false);
    for g in first {
        let has = |ids: &[usize]| ids.iter().any(|&i| items[i].is_pad() && g.pads.contains(&items[i].first().name));
        let mut all = split(&mut bound, board.by_net.get(g.net.as_str()).map_or(&[], |m| &m[..]));
        all.retain(|p| has(&p.1));
        let pieces: Vec<_> = all.iter().map(|p| shapes(&p.1)).filter(|s| !s.is_empty()).collect();
        if pieces.len() > 1 {
            nets.push(Net { pieces, weight: g.weight, ..base(&g.net) });
            own.extend(all.into_iter().flat_map(|p| p.1));
        }
    }
    for (&net, mine) in board.by_net.iter().filter(|(net, _)| first.is_empty() && design.nets.contains_key(**net)) {
        // the fills on layers with tracks, and what hangs in them
        let hangs: Vec<(&Copper, BTreeSet<usize>)> = board
            .fills(net)
            .filter(|(_, c)| index.contains_key(&c.layer))
            .map(|(_, c)| {
                let on = |i: &usize| items[*i].on(c.layer).any(|s| s.touches(&c.shape));
                (c, mine.iter().copied().filter(on).collect())
            })
            .collect();
        for (c, ids) in &hangs {
            for &i in ids.iter().filter(|&&i| items[i].is_pad() && items[i].plated) {
                let on = items[i].on(c.layer).flat_map(outlines);
                rooms.extend(on.map(|s| problem::Shape { layers: vec![index[&c.layer]], room: ROOM, ..s }));
            }
        }
        // of several fills on planes that no copper joins, the largest is the plane
        let islands: Vec<_> = board.fills(net).filter(|(_, c)| inner.contains(&c.layer)).collect();
        let most = |a: &&(usize, &Copper), b: &&(usize, &Copper)| {
            a.1.shape.area().total_cmp(&b.1.shape.area()).then(b.0.cmp(&a.0))
        };
        let main = islands.iter().max_by(most).map(|m| groups.root(board.fill(m.0)));
        let mut plane = vec![];
        for (k, c) in &islands {
            if Some(groups.root(board.fill(*k))) == main {
                plane.extend(round_all(&c.shape));
            }
        }
        let mut left = split(&mut groups, mine);
        let on_plane = |p: &(usize, Vec<usize>)| Some(p.0) == main;
        if left.len() < if main.is_some() { 1 } else { 2 } || left.iter().all(on_plane) {
            continue;
        }
        left.retain(|p| {
            let away = !on_plane(p);
            if away {
                own.extend(&p.1);
            }
            away
        });
        let left: Vec<_> = left.iter().map(|p| (&p.1, shapes(&p.1))).filter(|p| !p.1.is_empty()).collect();
        if main.is_some() {
            nets.extend(left.into_iter().map(|p| Net { pieces: vec![p.1], plane: plane.clone(), ..base(net) }));
            continue;
        }
        let mut pours = vec![];
        for (c, ids) in &hangs {
            let in_it = |p: &(&Vec<usize>, Vec<problem::Shape>)| p.0.iter().any(|i| ids.contains(i));
            let pieces: Vec<usize> = (0..left.len()).filter(|&p| in_it(&left[p])).collect();
            if pieces.len() > 1 {
                pours.extend(round_all(&c.shape).into_iter().map(|outline| problem::Pour {
                    layer: index[&c.layer],
                    outline,
                    pieces: pieces.clone(),
                    width: layout.pours.iter().find(|p| p.id == c.id).map_or(0.2, |p| p.least),
                    clearance: c.clearance.unwrap_or(0.0).max(keep(net)),
                }));
            }
        }
        nets.push(Net { pieces: left.into_iter().map(|p| p.1).collect(), pours, ..base(net) });
    }

    let mut fixed = vec![];
    for it in items.iter().enumerate().filter(|(i, _)| !own.contains(i)).map(|(_, it)| it) {
        let c = it.first();
        let clearance = c.clearance.map_or_else(|| keep(&c.net), |own| own.max(rules.clearance));
        let role = role_of(&c.net);
        fixed.extend(it.shapes(&index).into_iter().map(|s| problem::Shape { clearance, role, ..s }));
    }
    let every: Vec<usize> = (0..routing.len()).collect();
    let bar = |s: problem::Shape, clearance: f64| problem::Shape { layers: every.clone(), clearance, ..s };
    for &(shape, r) in &board.bare {
        if (shape.area() - PI * r * r).abs() > 0.05 * shape.area() {
            fixed.extend(outlines(shape).into_iter().map(|s| bar(s, rules.hole))); // a slot
        } else {
            let m = shape.centroid();
            fixed.push(problem::Shape { hole: r, ..bar(line(m, m, r), rules.hole) });
        }
    }
    if edge.area() < 0.99999 * (x1 - x0) * (y1 - y0) {
        // the edge is more than a rectangle
        for ring in edge.simpler(0.002).rings() {
            let sides = (0..ring.len()).map(|i| line(ring[i], ring[(i + 1) % ring.len()], 0.002));
            fixed.extend(sides.map(|s| bar(s, rules.edge)));
        }
    }
    let mut keepouts = vec![];
    let mut close = |shape: &Shape, layers: Vec<usize>, tracks: bool, vias: bool| {
        if !layers.is_empty() {
            let all = cover(shape, BAND).into_iter();
            keepouts.extend(all.map(|area| Keepout { area, layers: layers.clone(), tracks, vias }));
        }
    };
    for k in &layout.keepouts {
        let bans = |kind| k.bans.contains(&kind);
        if bans(CopperKind::Track) || bans(CopperKind::Via) {
            let layers = k.layers.iter().filter_map(|n| index.get(n).copied()).collect();
            close(&k.shape, layers, bans(CopperKind::Track), bans(CopperKind::Via));
        }
    }
    for (n, shape) in opened(layout).into_iter().chain(kept(layout, design, !first.is_empty())) {
        close(&shape, index.get(&n).copied().into_iter().collect(), true, true);
    }
    let widest = |k: usize| design.nets.values().filter_map(|n| n.via).map(|v| v[k]).fold(usual.via[k], f64::max);
    let via = problem::Via { d: widest(0), hole: widest(1), cost: if first.is_empty() { VIA } else { FIRST } };
    let out = Problem {
        hole_clear: rules.hole,
        hole_to_hole: rules.hole_to_hole,
        edge: Some(area),
        edge_clear: rules.edge,
        keepouts,
        fixed,
        rooms,
        nets,
        apart: far,
        shy: if role.is_empty() { 3.0 } else { 20.0 },
        max_iter: manner.rounds,
        ..Problem::new(area, step, routing.len(), via)
    };
    (out, routing)
}

// ---- the answer
/// Where a track that ends at p has to end to be joined: on a track's line, in a round pad's or via's middle. In any
/// other pad it is joined where it is.
fn snap(shape: &problem::Shape, p: Point) -> Point {
    let Some([ax, ay, bx, by]) = shape.seg else { return p };
    let (dx, dy) = (bx - ax, by - ay);
    let long = dx * dx + dy * dy;
    let t = if long > 0.0 { (((p[0] - ax) * dx + (p[1] - ay) * dy) / long).clamp(0.0, 1.0) } else { 0.0 };
    [ax + t * dx, ay + t * dy]
}

fn round(p: Point) -> Point {
    p.map(|v| (v * 1e4).round() / 1e4 + 0.0)
}

/// What tells two points apart in a set.
fn key(p: Point) -> [i64; 2] {
    p.map(|v| (v * 1e4).round() as i64)
}

/// The router's answer as tracks and vias.
pub fn tracks(
    problem: &Problem,
    answer: &Solution,
    routing: &[usize],
    layers: &[String],
    design: &Design,
) -> (Vec<Track>, Vec<Via>) {
    let ([x0, y0, ..], step) = (problem.area, problem.step);
    let (mut out, mut vias) = (vec![], vec![]);
    let (mut bored, mut drawn) = (HashSet::new(), HashSet::new());
    for (net, laid) in problem.nets.iter().zip(&answer.nets) {
        let [size, drill] = design.nets[&net.name].via.unwrap_or(design.usual.via);
        for path in &laid.paths {
            let mut runs: Vec<(usize, Vec<Point>)> = vec![];
            for &[layer, i, j] in &path.cells {
                let (layer, p) = (layer as usize, [x0 + f64::from(i) * step, y0 + f64::from(j) * step]);
                match runs.last_mut() {
                    Some(run) if run.0 == layer => run.1.push(p),
                    _ => runs.push((layer, vec![p])),
                }
            }
            // a layer changes on one cell
            for (_, run) in &runs[1.min(runs.len())..] {
                let at = round(run[0]);
                if bored.insert((&net.name, key(at))) {
                    vias.push(Via { net: net.name.clone(), at, size, drill, stitch: false });
                }
            }
            let last = runs.len().saturating_sub(1);
            for (k, (layer, mut points)) in runs.into_iter().enumerate() {
                // the end moves to where it is joined: a piece more could fold back
                if let (0, Some([piece, shape])) = (k, path.from) {
                    let q = snap(&net.pieces[piece][shape], points[0]);
                    if dist(points[0], q) > 1e-6 {
                        points.splice(..usize::from(points.len() > 1), [q]);
                    }
                }
                if let (true, Some([piece, shape])) = (k == last, path.to) {
                    let p = points[points.len() - 1];
                    let q = snap(&net.pieces[piece][shape], p);
                    if dist(p, q) > 1e-6 {
                        if points.len() > 1 + usize::from(k == 0) {
                            points.pop();
                        }
                        points.push(q);
                    }
                }
                let mut points: Vec<Point> = points.into_iter().map(round).collect();
                points.dedup();
                let there: Vec<_> = points.iter().map(|&p| key(p)).collect();
                let back = there.iter().rev().copied().collect();
                if points.len() > 1 && drawn.insert((&net.name, layer, there.min(back))) {
                    let width = (path.width * 1e6).round() / 1e6;
                    out.push(Track {
                        net: net.name.clone(),
                        layer: layers[routing[layer]].clone(),
                        width,
                        path: points,
                    });
                }
            }
        }
    }
    (out, vias)
}

/// One go at it: what was laid, the board with it, and what is still apart.
struct Laid {
    routed: Routed,
    layout: Layout,
    apart: BTreeMap<String, usize>,
}

/// A design with its footprints, and a listener.
pub struct Job<'a> {
    pub design: &'a Design,
    pub prints: &'a Footprints,
    pub say: &'a (dyn Fn(&str) + Sync),
}

impl Job<'_> {
    /// The board with its fills made.
    pub fn drawn(&self, routed: &Routed) -> Result<Layout, String> {
        Ok(filled(draw(self.design, self.prints, routed).map_err(|w| w.join("\n"))?))
    }

    /// Lay what is missing: tracks and vias are added to those there are. Returns the layout with its fills made round
    /// them, and the number of pieces of each net that stayed apart.
    pub fn route(&self, routed: &mut Routed, ways: Ways) -> Result<(Layout, BTreeMap<String, usize>), String> {
        let bare = self.drawn(routed)?;
        let mut best = None;
        if ways != Ways::Second {
            best = Some(self.passes(routed, &bare, Manner::default(), 1)?);
        }
        if best.as_ref().is_none_or(|b| ways == Ways::Both && !b.apart.is_empty()) {
            let few = planes(&bare, true) != planes(&bare, false);
            let more = self.passes(routed, &bare, Manner { narrow: true, few, rounds: 2 * ROUNDS }, RACE)?;
            if best.as_ref().is_none_or(|b| more.apart.len() < b.apart.len()) {
                best = Some(more);
            }
        }
        let best = best.expect("one of the two at least");
        *routed = best.routed;
        if !self.design.fills.iter().any(|f| f.stitch.is_some()) {
            return Ok((best.layout, best.apart));
        }
        let layout = self.stitched(routed)?;
        let apart = apart(&layout);
        Ok((layout, apart))
    }

    /// Begun from what there is.
    fn passes(&self, from: &Routed, bare: &Layout, mut manner: Manner, runs: u64) -> Result<Laid, String> {
        let name = format!(
            "planes {}, {}",
            if manner.few { "shared" } else { "whole" },
            if manner.narrow { "narrower where needed" } else { "full width" }
        );
        let say = |text: String| (self.say)(&format!("{name}: {text}"));
        let (mut now, mut layout) = (from.clone(), bare.clone());
        let lay = |now: &mut Routed, layout: &mut Layout, manner: &Manner, first: &[Group]| {
            let (problem, routing) = problem(layout, self.design, manner, first);
            if problem.nets.is_empty() {
                return Ok(None);
            }
            let answer = race(&problem, runs);
            let (new, vias) = tracks(&problem, &answer, &routing, &layout.layers, self.design);
            let counts = (problem.nets.len(), new.len(), vias.len(), answer.iterations);
            now.tracks.extend(new);
            now.vias.extend(vias);
            *layout = self.drawn(now)?;
            Ok::<_, String>(Some(counts))
        };
        let mut done = vec![];
        for short in [true, false] {
            let first = first(self.design, short);
            if first.is_empty() || first == done {
                continue;
            }
            if let Some((groups, ..)) = lay(&mut now, &mut layout, &manner, &first)? {
                say(format!("first {groups} groups of pads that ask for a short way"));
            }
            done = first;
        }
        let mut left = apart(&layout);
        for n in 0..PASSES {
            if n > 0 && left.is_empty() {
                break;
            }
            let Some((_, tracks, vias, rounds)) = lay(&mut now, &mut layout, &manner, &[])? else { break };
            let was = std::mem::replace(&mut left, apart(&layout));
            let some = left.keys().take(5).cloned().collect::<Vec<_>>().join(", ");
            let which = if left.is_empty() { some } else { format!(": {some}") };
            say(format!(
                "pass {}: {tracks} tracks, {vias} vias, {rounds} rounds; {} nets still apart{which}",
                n + 1,
                left.len()
            ));
            // it is too tight this way: more of the same does not help
            let tight = !manner.few && !manner.narrow && rounds >= manner.rounds;
            if !left.is_empty() && (manner.narrow && left == was || tight) {
                break;
            }
            manner.narrow |= !left.is_empty();
        }
        Ok(Laid { routed: now, layout, apart: left })
    }

    /// Adds the vias that join fills, and returns the board with them.
    fn stitched(&self, routed: &mut Routed) -> Result<Layout, String> {
        // a piece of a fill that is joined to nothing yet may be just what a via would join
        let mut loose = self.design.clone();
        loose.fills.iter_mut().filter(|f| f.stitch.is_some()).for_each(|f| f.islands = Some(0.0));
        let more = stitches(&Job { design: &loose, ..*self }.drawn(routed)?, self.design);
        let bare = routed.vias.len();
        routed.vias.extend(more);
        let layout = self.drawn(routed)?;
        let joins = |v: &Via| {
            let round = Shape::disc(v.at, v.size / 2.0);
            let on = layout.copper.iter().filter(|c| c.kind == CopperKind::Pour && c.net == v.net);
            on.filter(|c| c.shape.covers(&round)).map(|c| c.layer).collect::<BTreeSet<_>>().len() > 1
        };
        let good: Vec<Via> = routed.vias[bare..].iter().filter(|v| joins(v)).cloned().collect();
        (self.say)(&format!("{} vias to join fills", good.len()));
        if good.len() == routed.vias.len() - bare {
            return Ok(layout);
        }
        routed.vias.truncate(bare);
        routed.vias.extend(good);
        self.drawn(routed)
    }
}

/// Vias that join the fills of a net from layer to layer, as far apart as the fill's `stitch` says and where whole copper
/// of the net is on two layers at least: not in pads, and away from what lies on other layers.
fn stitches(layout: &Layout, design: &Design) -> Vec<Via> {
    let rules = &layout.rules;
    let mut pitches: BTreeMap<&str, f64> = BTreeMap::new();
    for f in &design.fills {
        if let Some(pitch) = f.stitch.filter(|p| *p > 0.0) {
            let least = pitches.entry(&f.net).or_insert(pitch);
            *least = least.min(pitch);
        }
    }
    let mut out = vec![];
    for (net, pitch) in pitches {
        let [size, drill] = design.nets[net].via.unwrap_or(design.usual.via);
        let r = size / 2.0;
        let whole: Vec<Shape> = (0..layout.layers.len())
            .map(|n| {
                let on = layout.copper.iter().filter(|c| c.kind == CopperKind::Pour && c.net == net && c.layer == n);
                Shape::union(on.map(|c| &c.shape)).grown(-r - 0.01)
            })
            .collect();
        let pairs = whole.iter().enumerate().flat_map(|(i, a)| whole[i + 1..].iter().map(|b| a.intersection(b)));
        let twice = Shape::union(&pairs.collect::<Vec<_>>());
        let keep = rules.clearance.max(rules.of(net));
        let mut bars = vec![];
        for c in &layout.copper {
            let foreign = c.net != net;
            if match c.kind {
                CopperKind::Pad | CopperKind::Drawing | CopperKind::Via => true,
                CopperKind::Pour => false,
                _ => foreign,
            } {
                let gap = if foreign { keep.max(rules.of(&c.net)).max(c.clearance.unwrap_or(0.0)) } else { 0.1 };
                bars.push(c.shape.grown(r + gap));
            }
        }
        let bore = drill / 2.0 + rules.hole_to_hole.max(rules.hole);
        bars.extend(layout.holes.iter().map(|h| h.shape.grown(bore)));
        bars.extend(layout.mask.iter().flatten().map(|s| s.grown(r)));
        let closed = layout.keepouts.iter().filter(|k| k.bans.contains(&CopperKind::Via));
        bars.extend(closed.map(|k| k.shape.grown(r)));
        let room = twice.difference(&Shape::union(&bars));
        let [x0, y0, x1, y1] = outline(layout).bounds();
        let count = |long: f64| (long / pitch).round_ties_even().max(1.0);
        let (nx, ny) = (count(x1 - x0), count(y1 - y0));
        let (w, h) = ((x1 - x0) / nx, (y1 - y0) / ny);
        for i in 0..nx as usize {
            for j in 0..ny as usize {
                // (the middle half of each square: two in neighbouring squares are at least half the distance apart)
                let (a, b) = (x0 + (i as f64 + 0.25) * w, y0 + (j as f64 + 0.25) * h);
                let here = room.intersection(&Shape::rect(a, b, a + w / 2.0, b + h / 2.0));
                if here.area() < 1e-4 {
                    continue;
                }
                let mid = [a + w / 4.0, b + h / 4.0];
                let near = here.edges().nearest(&Edges::along(&[mid]), f64::INFINITY);
                let at = if here.contains(mid) { mid } else { near.map_or(mid, |g| g.from) };
                let at = at.map(|v| (v * 1000.0).round() / 1000.0);
                out.push(Via { net: net.into(), at, size, drill, stitch: true });
            }
        }
    }
    out
}
