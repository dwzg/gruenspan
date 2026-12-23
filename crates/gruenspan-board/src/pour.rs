//! Fills a board's pours: copper round everything foreign, tied to the pads of its own net.
//!
//! It gives way to foreign copper, holes, the board's edge and areas where none may be; leaves no neck narrower than
//! the pour's least width; ties pads by spokes or solid; and drops pieces that reach no pad. It shares nothing but the
//! arithmetic of [`crate::shape`] with [`crate::check`], which judges the result.
use crate::layout::{Copper, CopperKind, Hole, Join, Layout, Pour, Rules};
use crate::shape::{Bounds, FINE, Point, Ring, Shape, apart, dist, steps, turned};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::f64::consts::{FRAC_PI_2, FRAC_PI_4, PI};

/// Corners that matter less than this are left out, once on the way and once in the finished copper, in mm.
const SLIM: f64 = 0.0003;
/// Kept on top of every clearance: shapes lie up to `FINE` inside their true curves, and corners are left out.
const SAFE: f64 = FINE + 2.0 * SLIM + 0.0002;
/// A gap of exactly the least width loses up to twice this to the above, and is still filled. Pours of one net overlap
/// by it.
const HAIR: f64 = 0.0025;
/// How far a spoke goes beyond the gap, on top of half the pour's least width.
const REACH: f64 = 0.005;
/// How true the copper of one pour is seen by the next, on top of the clearance.
const ROUGH: f64 = 0.002;
/// A spoke whose end is this near to the filled ground reaches it.
const NEAR: f64 = 0.01;
/// Pieces below this are nothing, in mm2.
const DUST: f64 = 1e-6;

/// How far to grow or shrink so that nowhere, not in the middle of a curve's segments either, it is less than `by`.
fn at_least(by: f64) -> f64 {
    by / (FRAC_PI_4 / steps(by) as f64).cos()
}

/// All shapes together, grown by at least `by`.
fn grow<'a>(shapes: impl IntoIterator<Item = &'a Shape>, by: f64) -> Shape {
    Shape::union(shapes).grown(at_least(by + SAFE))
}

/// The longer side of the box round it.
fn long(b: Bounds) -> f64 {
    (b[2] - b[0]).max(b[3] - b[1])
}

fn wider(b: Bounds, by: f64) -> Bounds {
    [b[0] - by, b[1] - by, b[2] + by, b[3] + by]
}

fn pieces(shape: &Shape) -> Vec<Shape> {
    shape.pieces().into_iter().filter(|p| p.area() > DUST).collect()
}

/// What of the shape a disc of the least width can reach; without crumbs unless they are asked for.
fn opened(shape: &Shape, least: f64, crumbs: bool) -> Shape {
    let r = least / 2.0 - HAIR;
    if r <= 0.0 {
        return shape.clone();
    }
    let core = pieces(&shape.grown(-at_least(r)));
    // (shrinking makes two corners of each; growing back is slow with all of them)
    Shape::union(core.iter().filter(|p| crumbs || long(p.bounds()) > least)).simpler(SLIM).grown(r)
}

/// The shape with its outer corners rounded or cut off; `radius` is less where an edge is too short.
fn cornered(shape: &Shape, how: &str, radius: f64) -> Shape {
    let corner = |a: Point, p: Point, b: Point| -> Vec<Point> {
        let (la, lb) = (dist(a, p), dist(b, p));
        let (u, v) = ([(a[0] - p[0]) / la, (a[1] - p[1]) / la], [(b[0] - p[0]) / lb, (b[1] - p[1]) / lb]);
        let wide = (u[0] * v[0] + u[1] * v[1]).clamp(-1.0, 1.0).acos(); // the angle between the edges
        if u[0] * v[1] - u[1] * v[0] >= 0.0 || !(0.01..=PI - 0.01).contains(&wide) {
            return vec![p]; // an inner corner, or none
        }
        let on = |u: Point, by: f64| [p[0] + u[0] * by, p[1] + u[1] * by];
        let back = if how == "cut" { radius } else { radius / (wide / 2.0).tan() }.min(la / 2.0).min(lb / 2.0);
        if how == "cut" {
            return vec![on(u, back), on(v, back)];
        }
        let r = back * (wide / 2.0).tan();
        let half = [u[0] + v[0], u[1] + v[1]];
        let mid = on(half, r / (wide / 2.0).sin() / half[0].hypot(half[1]));
        let (from, sweep) = ((on(u, back)[1] - mid[1]).atan2(on(u, back)[0] - mid[0]), PI - wide);
        let n = (sweep / (FRAC_PI_2 / steps(r) as f64)).ceil().max(1.0) as usize;
        (0..=n)
            .map(|k| from + sweep * k as f64 / n as f64)
            .map(|t| [mid[0] + r * t.cos(), mid[1] + r * t.sin()])
            .collect()
    };
    let ring = |(i, ring): (usize, &Ring)| -> Ring {
        let (mut ring, n) = (ring.clone(), ring.len());
        let area: f64 = (0..n).map(|i| (ring[i], ring[(i + 1) % n])).map(|(a, b)| a[0] * b[1] - a[1] * b[0]).sum();
        if (area > 0.0) != (i == 0) {
            ring.reverse();
        }
        (0..n).flat_map(|i| corner(ring[(i + n - 1) % n], ring[i], ring[(i + 1) % n])).collect()
    };
    let all: Vec<Vec<Ring>> = shape.parts().iter().map(|p| p.iter().enumerate().map(ring).collect()).collect();
    Shape::polygons(&all)
}

/// A pad as it lies in its own frame: the middle and half the size of the box round it.
fn own_box(pad: &Copper) -> (Point, Point, f64) {
    let turn = pad.join.as_ref().map_or(0.0, |j| j.turn);
    let b = pad.shape.moved(|p| turned(p, -turn)).bounds();
    ([(b[0] + b[2]) / 2.0, (b[1] + b[3]) / 2.0], [(b[2] - b[0]) / 2.0, (b[3] - b[1]) / 2.0], turn)
}

struct Spoke {
    bar: Shape,
    /// The middle of its outer end.
    end: Point,
}

/// The four spokes of a pad.
fn spokes(pad: &Copper, gap: f64, width: f64, reach: f64) -> Vec<Spoke> {
    let (mid, size, turn) = own_box(pad);
    let half = size.map(|s| s + gap + reach);
    let area = pad.shape.area();
    let round = (size[0] - size[1]).abs() < 2.0 * FINE && (area - PI * size[0] * size[1]).abs() < 0.01 * area;
    let angle = pad.join.as_ref().map_or(0.0, |j| j.angle).to_radians();
    let to = |p: Point| turned([mid[0] + p[0], mid[1] + p[1]], turn);
    let spoke = |k: usize| {
        let t = angle + k as f64 * FRAC_PI_2;
        let d = [t.cos(), t.sin()].map(|v| if v.abs() < 1e-9 { 0.0 } else { v });
        let (far, side) = if round {
            (half[0], [-d[1] * width / 2.0, d[0] * width / 2.0])
        } else {
            let far = [0, 1].map(|i| if d[i] == 0.0 { f64::INFINITY } else { half[i] / d[i].abs() });
            let i = usize::from(far[1] < far[0]); // the side of the box it meets
            let mut side = [0.0; 2];
            side[1 - i] = width / 2.0 / d[i].abs();
            (far[i], side)
        };
        let end = [d[0] * far, d[1] * far];
        let corners =
            [side, [-side[0], -side[1]], [end[0] - side[0], end[1] - side[1]], [end[0] + side[0], end[1] + side[1]]];
        Spoke { bar: Shape::polygon(&corners.map(to)), end: to(end) }
    };
    (0..4).map(spoke).collect()
}

/// The clearance a pour owes a piece of copper.
fn owed(rules: &Rules, pour: &Pour, net: &str, own: Option<f64>, is_pour: bool) -> f64 {
    let least = rules.apart(&pour.net, net).max(rules.clearance);
    match own {
        Some(own) if !is_pour => least.max(own),
        _ => least.max(rules.of(&pour.net)).max(rules.of(net)).max(pour.clearance).max(own.unwrap_or(0.0)),
    }
}

/// The copper and holes of a board but for what its pours made.
struct Items<'a> {
    layout: &'a Layout,
    copper: Vec<&'a Copper>,
    /// The copper of an object on a layer, and on any.
    at: HashMap<(&'a str, usize), &'a Copper>,
    any: HashMap<&'a str, &'a Copper>,
    /// Plated holes by object.
    bores: HashMap<&'a str, Vec<&'a Hole>>,
    /// No clearance is larger, in mm.
    far: f64,
}

impl<'a> Items<'a> {
    fn new(layout: &'a Layout) -> Items<'a> {
        let copper: Vec<&Copper> = layout.copper.iter().filter(|c| c.kind != CopperKind::Pour).collect();
        let (mut at, mut any, mut bores) = (HashMap::new(), HashMap::new(), HashMap::<_, Vec<_>>::new());
        for c in copper.iter().filter(|c| !c.id.is_empty()) {
            at.insert((c.id.as_str(), c.layer), *c);
            any.insert(c.id.as_str(), *c);
        }
        for h in layout.holes.iter().filter(|h| h.plated && !h.id.is_empty()) {
            bores.entry(h.id.as_str()).or_default().push(h);
        }
        let r = &layout.rules;
        let far = [r.clearance, r.hole, r.edge, r.default]
            .into_iter()
            .chain(r.nets.values().copied())
            .chain(r.apart.iter().map(|a| a.2))
            .chain(copper.iter().filter_map(|c| c.clearance))
            .chain(layout.holes.iter().filter_map(|h| h.clearance))
            .chain(layout.pours.iter().map(|p| p.clearance))
            .fold(0.0, f64::max);
        Items { layout, copper, at, any, bores, far: far + 0.1 }
    }

    /// Is it the drawn copper of a net tie, standing on a pad of this net?
    fn tied(&self, c: &Copper, net: &str) -> bool {
        let on =
            |p: &&&Copper| p.kind == CopperKind::Pad && (p.layer, &p.part, p.net.as_str()) == (c.layer, &c.part, net);
        !net.is_empty()
            && c.kind == CopperKind::Drawing
            && (c.tie || !c.joined.is_empty())
            && self.copper.iter().filter(on).any(|p| p.shape.touches(&c.shape))
    }
}

/// One pour on one layer: all that does not depend on the other pours.
struct Bed<'a> {
    pour: &'a Pour,
    /// Where it may be, and that with a little of the pours of its net it meets.
    area: Shape,
    wide: Shape,
    /// What it gives way to, and what is left when the gaps round its own pads are out too.
    cuts: Shape,
    bare: Shape,
    spokes: Vec<Spoke>,
    /// The holes of the pads on spokes.
    bores: Shape,
}

impl<'a> Bed<'a> {
    fn new(items: &Items<'a>, pour: &'a Pour, layer: usize) -> Bed<'a> {
        let (layout, rules) = (items.layout, &items.layout.rules);
        let kin = |p: &&Pour| {
            !std::ptr::eq(*p, pour) && p.net == pour.net && p.layers.contains(&layer) && p.shape.touches(&pour.shape)
        };
        let kin: Vec<&Shape> = layout.pours.iter().filter(kin).map(|p| &p.shape).collect();
        // no corners and no gap where pours of one net meet
        let mut whole = Shape::union(kin.iter().copied().chain([&pour.shape]));
        if let Some(board) = &layout.outline {
            whole = whole.intersection(board);
        }
        if !pour.corner.is_empty() && pour.radius > 0.0 {
            whole = cornered(&whole, &pour.corner, pour.radius);
        }
        let area = whole.intersection(&pour.shape);
        let wide = if kin.is_empty() { area.clone() } else { whole.intersection(&pour.shape.grown(pour.least)) };

        let near = wider(pour.shape.bounds(), items.far);
        let is_near = |s: &Shape| apart(near, s.bounds()) <= 0.0;
        // shapes and how far to stay away from them
        let (mut cuts, mut gaps, mut bores) = (vec![], vec![], vec![]);
        let mut spokes_ = vec![];
        for &c in items.copper.iter().filter(|c| c.layer == layer && is_near(&c.shape)) {
            if c.net != pour.net || c.net.is_empty() {
                if !items.tied(c, &pour.net) {
                    cuts.push((owed(rules, pour, &c.net, c.clearance, false), &c.shape));
                }
                continue;
            }
            if c.kind != CopperKind::Pad {
                continue;
            }
            let none = Join::default();
            let j = c.join.as_ref().unwrap_or(&none);
            let how = match j.how.as_deref().unwrap_or(&pour.join) {
                "plated" if c.ring.is_none() => "solid", // (only plated pads have a ring)
                "plated" => "spokes",
                how => how,
            };
            if how == "none" {
                gaps.push((pour.clearance.max(rules.clearance), &c.shape));
            } else if how == "spokes" && c.shape.touches(&area) {
                let gap = j.gap.filter(|g| *g > 0.0).unwrap_or(pour.gap);
                gaps.push((gap, &c.shape));
                bores.extend(items.bores.get(c.id.as_str()).into_iter().flatten().map(|h| &h.shape));
                let half = own_box(c).1;
                let width = j.width.filter(|w| *w > 0.0).map_or(pour.spoke, |w| w.max(pour.least));
                let width = width.min(2.0 * (half[0].min(half[1]) + FINE));
                if width >= pour.least - 1e-9 {
                    spokes_.extend(spokes(c, gap, width, REACH + pour.least / 2.0));
                }
            }
        }
        for h in layout.holes.iter().filter(|h| h.layers.contains(&layer) && is_near(&h.shape)) {
            let here = items.at.get(&(h.id.as_str(), layer));
            if !h.net.is_empty() && h.net == pour.net && (here.is_some() || h.via) {
                continue;
            }
            let mut limit = h.clearance.map_or(rules.hole, |c| c.max(rules.clearance).max(rules.hole));
            if h.plated {
                let own = here.or_else(|| items.any.get(h.id.as_str()));
                let (net, own) = own.map_or((&h.net, None), |c| (&c.net, c.clearance));
                limit = limit.max(owed(rules, pour, net, own, false));
            } else if h.slot {
                limit = limit.max(rules.edge);
            }
            cuts.push((limit, &h.shape));
        }
        let mut cut = by_limit(&cuts);
        if let Some(board) = &layout.outline {
            let by = at_least(rules.edge + SAFE);
            cut.push(board.grown(by).difference(&board.grown(-by)));
        }
        let banned = layout.keepouts.iter().filter(|k| k.bans.contains(&CopperKind::Pour) && k.layers.contains(&layer));
        cut.push(grow(banned.map(|k| &k.shape).filter(|s| is_near(s)), 0.0));
        Bed {
            pour,
            bare: wide.difference(&Shape::union(&by_limit(&gaps))),
            cuts: Shape::union(&cut),
            area,
            wide,
            spokes: spokes_,
            bores: Shape::union(bores),
        }
    }

    /// Its pieces beside the copper of the pours that go before it: foreign ones with the clearance owed, and its kin.
    fn fill(&self, foreign: &[(f64, &Shape)], kin: &[&Shape]) -> Vec<Shape> {
        let least = self.pour.least;
        let mut cuts = vec![self.cuts.clone()];
        for (by, shape) in foreign {
            // pours are large and full of corners: only what is near, and drawn a little coarser
            let [x0, y0, x1, y1] = wider(self.pour.shape.bounds(), by + 0.1);
            let shape = shape.intersection(&Shape::rect(x0, y0, x1, y1)).simpler(ROUGH);
            cuts.push(grow([&shape], by + ROUGH));
        }
        let cuts = Shape::union(&cuts);
        let mut rest = self.bare.difference(&cuts);
        if !self.spokes.is_empty() {
            let ground = pieces(&opened(&rest, least, true));
            let mut good = vec![false; self.spokes.len()];
            for g in &ground {
                let reach = |i: &usize| {
                    let end = self.spokes[*i].end;
                    apart(g.bounds(), [end[0], end[1], end[0], end[1]]) < NEAR && g.is_near(end, NEAR)
                };
                let here: Vec<usize> = (0..self.spokes.len()).filter(reach).collect();
                // a crumb is worth reaching where spokes meet in it
                if here.len() > 1 || long(g.bounds()) > 2.0 * least {
                    here.into_iter().for_each(|i| good[i] = true);
                }
            }
            for (i, a) in self.spokes.iter().enumerate() {
                let meets = |b: &Spoke| b.bar.contains(a.end) && a.bar.contains(b.end);
                if self.spokes.iter().enumerate().any(|(j, b)| i != j && meets(b)) {
                    good[i] = true;
                }
            }
            let bars = Shape::union(self.spokes.iter().zip(good).filter(|s| s.1).map(|s| &s.0.bar));
            rest = Shape::union([&rest, &bars.intersection(&self.wide).difference(&cuts)]);
        }
        let mut done = opened(&rest, least, false).intersection(&self.area).difference(&self.bores);
        if !kin.is_empty() {
            done = done.difference(&Shape::union(kin.iter().copied()).grown(-HAIR));
            done = Shape::union(pieces(&done).iter().filter(|p| !p.grown(HAIR - least / 2.0).is_empty()));
        }
        pieces(&done.simpler(SLIM))
    }
}

/// The shapes grown, those with the same limit together.
fn by_limit(all: &[(f64, &Shape)]) -> Vec<Shape> {
    let mut by: BTreeMap<u64, Vec<&Shape>> = BTreeMap::new();
    for (limit, shape) in all {
        by.entry(limit.to_bits()).or_default().push(shape);
    }
    by.into_iter().map(|(limit, shapes)| grow(shapes, f64::from_bits(limit))).collect()
}

/// Which things hang together.
#[derive(Clone, Default)]
struct Groups(Vec<usize>);

impl Groups {
    fn root(&mut self, mut i: usize) -> usize {
        while self.0.len() <= i {
            self.0.push(self.0.len());
        }
        while self.0[i] != i {
            self.0[i] = self.0[self.0[i]];
            i = self.0[i];
        }
        i
    }

    fn tie(&mut self, a: usize, b: usize) {
        let (a, b) = (self.root(a), self.root(b));
        self.0[a] = b;
    }
}

/// The copper of one net without its pours, and what of it hangs together.
struct Net<'a> {
    copper: Vec<&'a Copper>,
    groups: Groups,
}

/// A pour, a layer, and which of the pieces there.
type Piece = (usize, usize, usize);

impl<'a> Net<'a> {
    fn new(items: &Items<'a>, net: &str) -> Net<'a> {
        let copper: Vec<&Copper> = items.copper.iter().filter(|c| c.net == net).copied().collect();
        let (mut groups, mut first) = (Groups::default(), HashMap::new());
        for (i, c) in copper.iter().enumerate() {
            if matches!(c.kind, CopperKind::Pad | CopperKind::Via) && items.bores.contains_key(c.id.as_str()) {
                groups.tie(*first.entry(&c.id).or_insert(i), i);
            }
            for (j, d) in copper[..i].iter().enumerate() {
                if c.layer == d.layer && c.shape.touches(&d.shape) {
                    groups.tie(i, j);
                }
            }
        }
        Net { copper, groups }
    }

    /// The pieces that reach no pad, over tracks, vias and each other.
    fn loose(&self, pieces: &[(Piece, &Shape)]) -> BTreeSet<Piece> {
        let (mut groups, n) = (self.groups.clone(), self.copper.len());
        for (i, ((_, layer, _), shape)) in pieces.iter().enumerate() {
            for (j, c) in self.copper.iter().enumerate() {
                if c.layer == *layer && shape.touches(&c.shape) {
                    groups.tie(n + i, j);
                }
            }
            for (j, ((_, other, _), s)) in pieces[..i].iter().enumerate() {
                if other == layer && shape.touches(s) {
                    groups.tie(n + i, n + j);
                }
            }
        }
        let pads = self.copper.iter().enumerate().filter(|(_, c)| c.kind == CopperKind::Pad);
        let real: BTreeSet<usize> = pads.map(|(i, _)| groups.root(i)).collect();
        (0..pieces.len()).filter(|i| !real.contains(&groups.root(n + i))).map(|i| pieces[i].0).collect()
    }
}

/// Everything that is being filled: the pieces of each pour on each layer.
struct Work<'a> {
    items: Items<'a>,
    beds: BTreeMap<(usize, usize), Bed<'a>>,
    /// The pours, those that go first first.
    order: Vec<usize>,
    done: BTreeMap<(usize, usize), Vec<Shape>>,
}

impl Work<'_> {
    /// Fills these anew, each beside those that go before it. They are in order; layers do not matter to each other.
    fn lay(&mut self, jobs: &[(usize, usize)]) {
        let work = &*self;
        let layer = |n: usize| {
            let mut done: BTreeMap<usize, Vec<Shape>> =
                work.done.iter().filter(|(k, _)| k.1 == n).map(|(k, made)| (k.0, made.clone())).collect();
            for &(i, _) in jobs.iter().filter(|j| j.1 == n) {
                let made = work.beside(i, n, &done);
                done.insert(i, made);
            }
            done.into_iter().map(move |(i, made)| ((i, n), made))
        };
        let layers: BTreeSet<usize> = jobs.iter().map(|j| j.1).collect();
        let made: Vec<_> = std::thread::scope(|s| {
            let runs: Vec<_> = layers.into_iter().map(|n| s.spawn(move || layer(n))).collect();
            runs.into_iter().flat_map(|r| r.join().expect("no filling fails")).collect()
        });
        self.done.extend(made);
    }

    /// One pour on one layer, beside what is done there of those that go before it.
    fn beside(&self, i: usize, layer: usize, done: &BTreeMap<usize, Vec<Shape>>) -> Vec<Shape> {
        let (pours, rules) = (&self.items.layout.pours, &self.items.layout.rules);
        let pour = &pours[i];
        let (mut foreign, mut kin) = (vec![], vec![]);
        for &j in self.order.iter().take_while(|j| **j != i) {
            let (other, Some(made)) = (&pours[j], done.get(&j)) else { continue };
            if apart(other.shape.bounds(), pour.shape.bounds()) > self.items.far {
                continue;
            }
            if other.net != pour.net || pour.net.is_empty() {
                let limit = owed(rules, pour, &other.net, Some(other.clearance), true);
                foreign.extend(made.iter().map(|s| (limit, s)));
            } else if other.rank > pour.rank {
                kin.extend(made);
            }
        }
        self.beds[&(i, layer)].fill(&foreign, &kin)
    }

    /// Takes out the pieces of one net that reach no pad: what is gone, by pour and layer.
    fn drop_loose(&mut self, net: &Net, name: &str) -> BTreeMap<(usize, usize), Shape> {
        let pours = &self.items.layout.pours;
        let mine = self.done.iter().filter(|(k, _)| pours[k.0].net == name);
        let all: Vec<(Piece, &Shape)> =
            mine.flat_map(|(k, made)| made.iter().enumerate().map(|(m, s)| ((k.0, k.1, m), s))).collect();
        let loose = net.loose(&all);
        let mut gone = BTreeMap::new();
        for i in all.iter().map(|p| p.0.0).collect::<BTreeSet<_>>() {
            let own: Vec<_> = all.iter().filter(|p| p.0.0 == i).collect();
            if own.iter().all(|p| loose.contains(&p.0)) {
                continue; // it reaches nothing at all: that is meant
            }
            let small = |s: &Shape| {
                pours[i].islands.is_none_or(|least| Shape::polygons(&[vec![s.parts()[0][0].clone()]]).area() < least)
            };
            let mut by: BTreeMap<usize, Vec<&Shape>> = BTreeMap::new();
            for ((_, layer, _), s) in own.into_iter().filter(|(k, s)| loose.contains(k) && small(s)) {
                by.entry(*layer).or_default().push(s);
            }
            gone.extend(
                by.into_iter().map(|(layer, shapes)| ((i, layer), shapes.into_iter().cloned().collect::<Vec<_>>())),
            );
        }
        for (k, out) in &gone {
            self.done.get_mut(k).expect("they came from there").retain(|s| !out.contains(s));
        }
        gone.into_iter().map(|(k, out)| (k, Shape::union(&out))).collect()
    }
}

/// The copper of every pour of a layout. What an earlier filling left there is not looked at.
pub fn fill(layout: &Layout) -> Vec<Copper> {
    let items = Items::new(layout);
    let mut order: Vec<usize> = (0..layout.pours.len()).collect();
    order.sort_by_key(|&i| std::cmp::Reverse(layout.pours[i].rank)); // (keeps equals in order)
    let jobs: Vec<(usize, usize)> =
        order.iter().flat_map(|&i| layout.pours[i].layers.iter().map(move |&n| (i, n))).collect();
    let beds = std::thread::scope(|s| {
        let made = jobs.iter().map(|&(i, n)| {
            s.spawn({
                let items = &items;
                move || ((i, n), Bed::new(items, &layout.pours[i], n))
            })
        });
        made.collect::<Vec<_>>().into_iter().map(|t| t.join().expect("no bed fails")).collect()
    });
    let names: BTreeSet<&str> = layout.pours.iter().map(|p| p.net.as_str()).filter(|n| !n.is_empty()).collect();
    let nets: Vec<(&str, Net)> = names.into_iter().map(|n| (n, Net::new(&items, n))).collect();
    let mut work = Work { items, beds, order, done: BTreeMap::new() };
    work.lay(&jobs);

    // pieces that reach no pad go; what lay below them fills their place, and may reach no pad in its turn
    let mut todo: BTreeSet<(usize, usize)> = jobs.iter().copied().collect();
    let mut dropped: BTreeMap<(usize, usize), Shape> = BTreeMap::new();
    while !todo.is_empty() {
        let mut gone = vec![];
        for (name, net) in &nets {
            if todo.iter().any(|k| layout.pours[k.0].net == *name) {
                for (k, was) in work.drop_loose(net, name) {
                    // (the same again and again: two that wait for each other)
                    if !dropped.get(&k).is_some_and(|d| d.grown(HAIR).covers(&was)) {
                        dropped.insert(k, was.clone());
                        gone.push((k, was));
                    }
                }
            }
        }
        let place = |i: usize| work.order.iter().position(|&j| j == i);
        let below = |&(j, n): &(usize, usize)| {
            let near = |s: &Shape| layout.pours[j].shape.gap(s, work.items.far).is_some();
            gone.iter().any(|((i, m), was)| *m == n && place(j) > place(*i) && near(was))
        };
        let next: Vec<(usize, usize)> = jobs.iter().copied().filter(below).collect();
        work.lay(&next);
        todo = next.into_iter().collect();
    }
    let mut out = vec![];
    for (i, n) in jobs {
        let pour = &layout.pours[i];
        let name = if pour.name.is_empty() { "pour" } else { &pour.name };
        for shape in &work.done[&(i, n)] {
            let copper = Copper::new(CopperKind::Pour, &pour.net, n, shape.clone(), name, &pour.id);
            out.push(Copper { clearance: Some(pour.clearance).filter(|c| *c > 0.0), ..copper });
        }
    }
    out
}

/// The layout with its pours filled anew.
pub fn filled(mut layout: Layout) -> Layout {
    let made = fill(&layout);
    layout.copper.retain(|c| c.kind != CopperKind::Pour);
    layout.copper.extend(made);
    layout
}
