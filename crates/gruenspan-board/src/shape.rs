//! Areas made of polygons, in millimetres, x to the right, y down.
//!
//! Union, intersection and difference are made by `i_overlay` on a grid of a tenth of a nanometre that is the same for
//! every shape, so two shapes that share an edge still do afterwards. Distances are measured here. Curves are drawn as
//! polygons that lie at most [`FINE`] inside the true curve.
use i_overlay::core::{fill_rule::FillRule, overlay::Overlay, overlay::ShapeType, overlay_rule::OverlayRule};
use i_overlay::i_float::int::point::IntPoint;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::f64::consts::{FRAC_PI_2, PI, TAU};
use std::fmt;
use std::sync::{Arc, OnceLock};

pub type Point = [f64; 2];
/// The corners of a closed line, the first not repeated.
pub type Ring = Vec<Point>;
/// (x0, y0, x1, y1)
pub type Bounds = [f64; 4];

/// How far a polygon that stands for a curve may lie inside it.
pub const FINE: f64 = 0.0005;
const GRID: f64 = 1e7;

/// An area: polygons that do not overlap, each an outer ring and the holes in it. Cheap to clone.
#[derive(Clone, Default)]
pub struct Shape(Arc<Inner>);

#[derive(Default)]
struct Inner {
    polygons: Vec<Vec<Ring>>,
    edges: OnceLock<Edges>,
}

// ---- points
pub fn dist(a: Point, b: Point) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

fn sub(a: Point, b: Point) -> Point {
    [a[0] - b[0], a[1] - b[1]]
}

fn cross(a: Point, b: Point) -> f64 {
    a[0] * b[1] - a[1] * b[0]
}

pub(crate) fn between(a: Point, b: Point) -> Point {
    [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0]
}

/// The point turned about the origin, anticlockwise as seen on a sheet whose y axis points down. Degrees.
pub fn turned(p: Point, degrees: f64) -> Point {
    let (s, c) = match degrees.rem_euclid(360.0) {
        0.0 => (0.0, 1.0),
        90.0 => (1.0, 0.0),
        180.0 => (0.0, -1.0),
        270.0 => (-1.0, 0.0),
        d => d.to_radians().sin_cos(),
    };
    [p[0] * c + p[1] * s, -p[0] * s + p[1] * c]
}

/// Segments per quarter circle for a circle of radius r to be true to [`FINE`].
pub fn steps(r: f64) -> usize {
    if r <= FINE { 1 } else { ((PI / 4.0 / (1.0 - FINE / r).acos()).ceil() as usize).max(4) }
}

/// Points along the arc from a over m to b.
pub fn arc(a: Point, m: Point, b: Point) -> Vec<Point> {
    let d = 2.0 * (a[0] * (m[1] - b[1]) + m[0] * (b[1] - a[1]) + b[0] * (a[1] - m[1]));
    if d.abs() < 1e-9 {
        return vec![a, b];
    }
    let sq = [a, m, b].map(|p| p[0] * p[0] + p[1] * p[1]);
    let cx = (sq[0] * (m[1] - b[1]) + sq[1] * (b[1] - a[1]) + sq[2] * (a[1] - m[1])) / d;
    let cy = (sq[0] * (b[0] - m[0]) + sq[1] * (a[0] - b[0]) + sq[2] * (m[0] - a[0])) / d;
    let r = (a[0] - cx).hypot(a[1] - cy);
    let [t0, t1, t2] = [a, m, b].map(|p| (p[1] - cy).atan2(p[0] - cx));
    let (via, mut to) = ((t1 - t0).rem_euclid(TAU), (t2 - t0).rem_euclid(TAU));
    if via > to {
        to -= TAU; // the other way round
    }
    let n = ((to.abs() / (FRAC_PI_2 / steps(r) as f64)).ceil() as usize).max(2);
    let on = |k: usize| {
        let t = t0 + to * k as f64 / n as f64;
        [cx + r * t.cos(), cy + r * t.sin()]
    };
    std::iter::once(a).chain((1..n).map(on)).chain([b]).collect()
}

fn signed(ring: &[Point]) -> f64 {
    let Some(&o) = ring.first() else { return 0.0 };
    ring.windows(2).map(|w| cross(sub(w[0], o), sub(w[1], o))).sum::<f64>() / 2.0
}

/// Consecutive points of a closed line, the last with the first.
fn sides(ring: &[Point]) -> impl Iterator<Item = (Point, Point)> + '_ {
    (0..ring.len()).map(|i| (ring[i], ring[(i + 1) % ring.len()]))
}

// ---- the grid
type Grid = Vec<IntPoint<i64>>;

fn to_grid(ring: &[Point]) -> Grid {
    let mut out: Grid = Vec::with_capacity(ring.len());
    for p in ring {
        let q = IntPoint::new((p[0] * GRID).round() as i64, (p[1] * GRID).round() as i64);
        if out.last() != Some(&q) {
            out.push(q);
        }
    }
    out
}

/// Rings that all turn the same way where they are filled, put together.
fn overlay<'a>(
    subject: impl Iterator<Item = &'a Ring>,
    clip: impl Iterator<Item = &'a Ring>,
    rule: OverlayRule,
) -> Shape {
    overlay_as(subject, clip, rule, FillRule::NonZero)
}

fn overlay_as<'a>(
    subject: impl Iterator<Item = &'a Ring>,
    clip: impl Iterator<Item = &'a Ring>,
    rule: OverlayRule,
    fill: FillRule,
) -> Shape {
    let mut o = Overlay::<i64>::new(256);
    for r in subject {
        o.add_contour(&to_grid(r), ShapeType::Subject);
    }
    for r in clip {
        o.add_contour(&to_grid(r), ShapeType::Clip);
    }
    let back = |r: Grid| r.iter().map(|p| [p.x as f64 / GRID, p.y as f64 / GRID]).collect::<Ring>();
    let made = o.overlay(rule, fill);
    Shape::of(made.into_iter().map(|s| s.into_iter().map(back).collect()).collect())
}

impl Shape {
    /// Polygons as they are: they must not overlap, and outer rings turn one way and holes the other.
    fn of(polygons: Vec<Vec<Ring>>) -> Shape {
        Shape(Arc::new(Inner { polygons, edges: OnceLock::new() }))
    }

    /// What a closed line surrounds, however it crosses itself.
    pub fn polygon(corners: &[Point]) -> Shape {
        overlay([corners.to_vec()].iter(), [].iter(), OverlayRule::Subject)
    }

    /// Each an outer ring and the holes in it; what they cover together.
    pub fn polygons(all: &[Vec<Ring>]) -> Shape {
        let mut rings = vec![];
        for polygon in all {
            for (i, ring) in polygon.iter().enumerate() {
                let mut ring = ring.clone();
                if (signed(&ring) > 0.0) != (i == 0) {
                    ring.reverse();
                }
                rings.push(ring);
            }
        }
        overlay(rings.iter(), [].iter(), OverlayRule::Subject)
    }

    pub fn rect(x0: f64, y0: f64, x1: f64, y1: f64) -> Shape {
        if x1 <= x0 || y1 <= y0 {
            return Shape::default();
        }
        Shape::of(vec![vec![vec![[x0, y0], [x1, y0], [x1, y1], [x0, y1]]]])
    }

    /// A filled circle.
    pub fn disc(at: Point, r: f64) -> Shape {
        let n = 4 * steps(r);
        let on = |k: usize| {
            let t = TAU * k as f64 / n as f64;
            [at[0] + r * t.cos(), at[1] + r * t.sin()]
        };
        if r <= 0.0 { Shape::default() } else { Shape::of(vec![vec![(0..n).map(on).collect()]]) }
    }

    /// A line of round ends along points.
    pub fn stroke(points: &[Point], width: f64) -> Shape {
        let r = width / 2.0;
        if r <= 0.0 || points.is_empty() {
            return Shape::default();
        }
        let n = 2 * steps(r);
        let mut all: Vec<Ring> = vec![];
        for w in points.windows(2).filter(|w| w[0] != w[1]) {
            let t = (w[1][1] - w[0][1]).atan2(w[1][0] - w[0][0]) - FRAC_PI_2;
            let end = |at: Point, from: f64| {
                (0..=n).map(move |k| {
                    let t = from + PI * k as f64 / n as f64;
                    [at[0] + r * t.cos(), at[1] + r * t.sin()]
                })
            };
            all.push(end(w[1], t).chain(end(w[0], t + PI)).collect());
        }
        match all.len() {
            0 => Shape::disc(points[0], r),
            1 => Shape::of(vec![all]),
            _ => overlay(all.iter(), [].iter(), OverlayRule::Subject),
        }
    }

    pub fn union<'a>(all: impl IntoIterator<Item = &'a Shape>) -> Shape {
        let all: Vec<&Shape> = all.into_iter().filter(|s| !s.is_empty()).collect();
        match all[..] {
            [] => Shape::default(),
            [one] => one.clone(),
            _ => overlay(all.iter().flat_map(|s| s.rings()), [].iter(), OverlayRule::Subject),
        }
    }

    pub fn intersection(&self, other: &Shape) -> Shape {
        if self.is_empty() || other.is_empty() || apart(self.bounds(), other.bounds()) > 0.0 {
            return Shape::default();
        }
        overlay(self.rings(), other.rings(), OverlayRule::Intersect)
    }

    pub fn difference(&self, other: &Shape) -> Shape {
        if self.is_empty() || other.is_empty() || apart(self.bounds(), other.bounds()) > 0.0 {
            return self.clone();
        }
        overlay(self.rings(), other.rings(), OverlayRule::Difference)
    }

    // ---- larger and smaller
    /// Every point no farther than `by` from the shape, or with `by` below 0 what is left when so much goes all round.
    pub fn grown(&self, by: f64) -> Shape {
        self.grown_as(by, false)
    }

    /// The same with corners that stay sharp.
    pub fn grown_sharp(&self, by: f64) -> Shape {
        self.grown_as(by, true)
    }

    fn grown_as(&self, by: f64, sharp: bool) -> Shape {
        if by == 0.0 || self.is_empty() {
            return self.clone();
        }
        // The band beside a ring is a rectangle on each edge and a fan on each outer corner. The sides where they meet
        // cancel out, so ring and band together are one line: along the far sides of the rectangles, and at an inner
        // corner by the corner itself. It crosses itself; a place is in the result if the line goes round it the right
        // way more often than the wrong way.
        let (r, step) = (by.abs(), FRAC_PI_2 / steps(by.abs()) as f64);
        let mut lines: Vec<Ring> = vec![];
        for ring in self.rings() {
            let mut ring = ring.clone();
            ring.dedup();
            if by < 0.0 {
                ring.reverse();
            }
            // the side the band is on: to the right of each edge
            let out = |a: Point, b: Point| {
                let d = dist(a, b);
                [(b[1] - a[1]) / d * r, (a[0] - b[0]) / d * r]
            };
            let mut line = Ring::with_capacity(3 * ring.len());
            for i in 0..ring.len() {
                let (a, b, c) = (ring[i], ring[(i + 1) % ring.len()], ring[(i + 2) % ring.len()]);
                if a == b || b == c {
                    continue;
                }
                let on = |p: Point| [b[0] + p[0], b[1] + p[1]];
                let (n, m) = (out(a, b), out(b, c));
                let turn = cross(n, m).atan2(n[0] * m[0] + n[1] * m[1]);
                line.push(on(n));
                let far = 1.0 / (turn / 2.0).cos().powi(2);
                if turn <= 1e-12 {
                    line.push(b);
                } else if sharp && far < 25.0 {
                    line.push(on([(n[0] + m[0]) / 2.0 * far, (n[1] + m[1]) / 2.0 * far]));
                } else {
                    let (from, k) = (n[1].atan2(n[0]), (turn / step - 1e-9).ceil().max(1.0) as usize);
                    line.extend((1..k).map(|i| {
                        let t = from + turn * i as f64 / k as f64;
                        on([r * t.cos(), r * t.sin()])
                    }));
                }
                line.push(on(m));
            }
            if by < 0.0 {
                line.reverse();
            }
            lines.push(line);
        }
        overlay_as(lines.iter(), [].iter(), OverlayRule::Subject, FillRule::Positive)
    }

    /// Without the corners that matter less than `by`: no edge moves farther than that.
    pub fn simpler(&self, by: f64) -> Shape {
        let thin = |ring: &Ring| {
            let far = |p: Point| (0..ring.len()).max_by(|&i, &j| dist(ring[i], p).total_cmp(&dist(ring[j], p)));
            let mid = far(ring[0]).unwrap_or(0);
            let at = |i: usize| ring[i % ring.len()];
            let mut keep = vec![false; ring.len()];
            let mut todo = vec![(0, mid), (mid, ring.len())];
            while let Some((a, b)) = todo.pop() {
                keep[a] = true;
                let off = |i: usize| point_to_line(at(i), (at(a), at(b))).0;
                if let Some((d, i)) = (a + 1..b).map(|i| (off(i), i)).max_by(|x, y| x.0.total_cmp(&y.0))
                    && d > by
                {
                    todo.extend([(a, i), (i, b)]);
                }
            }
            let mut kept = keep.iter();
            ring.iter().filter(|_| *kept.next().expect("one for each")).copied().collect::<Ring>()
        };
        let thin = |p: &Vec<Ring>| p.iter().map(thin).collect::<Vec<Ring>>();
        // (a polygon whose outer ring is gone takes its holes with it)
        let all = self.parts().iter().map(thin).filter(|p| p[0].len() > 2);
        Shape::polygons(&all.collect::<Vec<_>>())
    }

    /// Every point put through `f`, which may turn and move but not mirror.
    pub fn moved(&self, f: impl Fn(Point) -> Point) -> Shape {
        Shape::of(
            self.0.polygons.iter().map(|p| p.iter().map(|r| r.iter().map(|&q| f(q)).collect()).collect()).collect(),
        )
    }

    /// The smallest shape round this one without a corner that points inwards.
    pub fn hull(&self) -> Shape {
        let mut all: Vec<Point> = self.rings().flatten().copied().collect();
        all.sort_by(|a, b| a[0].total_cmp(&b[0]).then(a[1].total_cmp(&b[1])));
        all.dedup();
        if all.len() < 3 {
            return self.clone();
        }
        let half = |points: &mut dyn Iterator<Item = Point>| {
            let mut out: Ring = vec![];
            for p in points {
                while out.len() > 1
                    && cross(sub(out[out.len() - 1], out[out.len() - 2]), sub(p, out[out.len() - 1])) <= 0.0
                {
                    out.pop();
                }
                out.push(p);
            }
            out.pop();
            out
        };
        let mut ring = half(&mut all.iter().copied());
        ring.extend(half(&mut all.iter().rev().copied()));
        Shape::of(vec![vec![ring]])
    }

    // ---- what it is
    /// Its polygons, each an outer ring and the holes in it.
    pub fn parts(&self) -> &[Vec<Ring>] {
        &self.0.polygons
    }

    /// Its polygons as shapes.
    pub fn pieces(&self) -> Vec<Shape> {
        self.0.polygons.iter().map(|p| Shape::of(vec![p.clone()])).collect()
    }

    pub fn rings(&self) -> impl Iterator<Item = &Ring> {
        self.0.polygons.iter().flatten()
    }

    pub fn is_empty(&self) -> bool {
        self.0.polygons.is_empty()
    }

    pub fn area(&self) -> f64 {
        self.0.polygons.iter().flat_map(|p| p.iter().enumerate()).map(|(i, r)| area_of(i, r)).sum()
    }

    /// Of an empty shape: nothing, from above infinity to below it.
    pub fn bounds(&self) -> Bounds {
        self.edges().nodes.first().map_or([f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY], |n| n.0)
    }

    /// Its centre of mass; the origin for an empty shape.
    pub fn centroid(&self) -> Point {
        let (mut sum, mut whole) = ([0.0; 2], 0.0);
        let Some(&o) = self.rings().flatten().next() else { return [0.0; 2] };
        for (i, ring) in self.0.polygons.iter().flat_map(|p| p.iter().enumerate()) {
            let sign = if (signed(ring) > 0.0) == (i == 0) { 1.0 } else { -1.0 };
            for (a, b) in sides(ring) {
                let (a, b) = (sub(a, o), sub(b, o));
                let w = cross(a, b) * sign;
                sum = [sum[0] + (a[0] + b[0]) * w, sum[1] + (a[1] + b[1]) * w];
                whole += w;
            }
        }
        if whole == 0.0 { o } else { [o[0] + sum[0] / whole / 3.0, o[1] + sum[1] / whole / 3.0] }
    }

    /// A point inside: the middle of the widest place about halfway up.
    pub fn inner_point(&self) -> Point {
        let mut best = (0.0, self.rings().flatten().next().copied().unwrap_or_default());
        for p in self.pieces() {
            let [_, y0, _, y1] = p.bounds();
            let (mid, mut low, mut high) = ((y0 + y1) / 2.0, y0, y1);
            for q in p.rings().flatten() {
                if q[1] <= mid {
                    low = low.max(q[1]);
                } else {
                    high = high.min(q[1]);
                }
            }
            let y = (low + high) / 2.0;
            for w in p.crossings(y).as_chunks::<2>().0 {
                if w[1] - w[0] > best.0 {
                    best = (w[1] - w[0], [(w[0] + w[1]) / 2.0, y]);
                }
            }
        }
        best.1
    }

    /// Where its boundary crosses the line at this height, from left to right. The shape is between the first and the
    /// second, the third and the fourth, and so on.
    pub fn crossings(&self, y: f64) -> Vec<f64> {
        let mut out = vec![];
        let e = self.edges();
        e.visit(
            |b| b[1] <= y && b[3] >= y,
            |&(a, b)| {
                if (a[1] > y) != (b[1] > y) {
                    out.push(a[0] + (y - a[1]) / (b[1] - a[1]) * (b[0] - a[0]));
                }
            },
        );
        out.sort_by(f64::total_cmp);
        out
    }

    pub fn contains(&self, p: Point) -> bool {
        let mut odd = false;
        self.edges().visit(
            |b| b[1] <= p[1] && b[3] >= p[1] && b[2] >= p[0],
            |&(a, b)| {
                if (a[1] > p[1]) != (b[1] > p[1]) && a[0] + (p[1] - a[1]) / (b[1] - a[1]) * (b[0] - a[0]) > p[0] {
                    odd = !odd;
                }
            },
        );
        odd
    }

    /// Does a straight line between two points stay inside?
    pub fn covers_line(&self, a: Point, b: Point) -> bool {
        let line = Edges::new(vec![(a, b)]);
        self.contains(a) && self.contains(b) && self.edges().nearest(&line, 1e-12).is_none()
    }

    /// Does the other shape lie inside this one without touching its edge?
    pub fn covers(&self, other: &Shape) -> bool {
        self.within(other).is_some()
    }

    /// How far the other shape lies inside this one's edge, and where; nothing if it does not lie inside.
    pub fn within(&self, other: &Shape) -> Option<Gap> {
        let gap = self.edges().nearest(other.edges(), f64::INFINITY)?;
        let inside =
            other.parts().iter().all(|p| self.contains(p[0][0])) && !self.rings().any(|r| other.contains(r[0]));
        (gap.mm > 0.0 && inside).then_some(gap)
    }

    /// The boundary, to be measured from.
    pub fn edges(&self) -> &Edges {
        self.0.edges.get_or_init(|| Edges::new(self.rings().flat_map(|r| sides(r)).collect()))
    }

    /// The distance between two shapes and where it is; nothing if it is not less than `far`. 0 where they overlap.
    pub fn gap(&self, other: &Shape, far: f64) -> Option<Gap> {
        if self.is_empty() || other.is_empty() || apart(self.bounds(), other.bounds()) >= far {
            return None;
        }
        let found = self.edges().nearest(other.edges(), far);
        if found.is_some_and(|g| g.mm == 0.0) {
            return found;
        }
        let at = other.parts().iter().map(|p| p[0][0]).find(|&p| self.contains(p));
        let at = at.or_else(|| self.parts().iter().map(|p| p[0][0]).find(|&p| other.contains(p)));
        at.map(|at| Gap { mm: 0.0, from: at, to: at }).or(found)
    }

    pub fn distance(&self, other: &Shape) -> f64 {
        self.gap(other, f64::INFINITY).map_or(f64::INFINITY, |g| g.mm)
    }

    /// Is the point in the shape or no farther than that from it?
    pub fn is_near(&self, p: Point, by: f64) -> bool {
        self.contains(p) || self.edges().nearest(&Edges::along(&[p]), by).is_some()
    }

    /// Do they overlap or share an edge?
    pub fn touches(&self, other: &Shape) -> bool {
        self.gap(other, 1e-9).is_some()
    }

    /// Do they share more than an edge?
    pub fn overlaps(&self, other: &Shape, more_than: f64) -> bool {
        self.touches(other) && self.intersection(other).area() > more_than
    }
}

fn area_of(i: usize, ring: &Ring) -> f64 {
    let a = signed(ring).abs();
    if i == 0 { a } else { -a }
}

impl PartialEq for Shape {
    fn eq(&self, other: &Shape) -> bool {
        self.0.polygons == other.0.polygons
    }
}

impl fmt::Debug for Shape {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "Shape({} polygons, {:.4} mm2, {:?})", self.parts().len(), self.area(), self.bounds())
    }
}

impl Serialize for Shape {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        self.0.polygons.serialize(s)
    }
}

impl<'de> Deserialize<'de> for Shape {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Shape, D::Error> {
        Ok(Shape::polygons(&Vec::<Vec<Ring>>::deserialize(d)?))
    }
}

// ---- distance
/// A distance and the two points it is between.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Gap {
    pub mm: f64,
    pub from: Point,
    pub to: Point,
}

/// Lines, sorted into boxes in boxes so that the nearest is found without looking at all.
pub struct Edges {
    lines: Vec<(Point, Point)>,
    /// A box, and its two halves or the lines in it.
    nodes: Vec<(Bounds, Content)>,
}

#[derive(Clone, Copy)]
enum Content {
    Halves(u32, u32),
    Lines(u32, u32),
}

/// The distance between two boxes.
pub(crate) fn apart(a: Bounds, b: Bounds) -> f64 {
    let x = (a[0] - b[2]).max(b[0] - a[2]).max(0.0);
    let y = (a[1] - b[3]).max(b[1] - a[3]).max(0.0);
    if x == 0.0 {
        y
    } else if y == 0.0 {
        x
    } else {
        x.hypot(y)
    }
}

pub(crate) fn joined(a: Bounds, b: Bounds) -> Bounds {
    [a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])]
}

impl Edges {
    /// Neighbours in the list should be neighbours on the board, as they are along a line.
    pub fn new(lines: Vec<(Point, Point)>) -> Edges {
        let mut out = Edges { nodes: Vec::with_capacity(lines.len() / 2 + 1), lines };
        if !out.lines.is_empty() {
            out.build(0, out.lines.len());
        }
        out
    }

    /// A line along points, or a single point.
    pub fn along(points: &[Point]) -> Edges {
        match points {
            [one] => Edges::new(vec![(*one, *one)]),
            _ => Edges::new(points.windows(2).map(|w| (w[0], w[1])).collect()),
        }
    }

    fn build(&mut self, from: usize, to: usize) -> usize {
        let at = self.nodes.len();
        if to - from <= 4 {
            let one = |&(a, b): &(Point, Point)| [a[0].min(b[0]), a[1].min(b[1]), a[0].max(b[0]), a[1].max(b[1])];
            let all = self.lines[from..to].iter().map(one).reduce(joined).expect("at least one line");
            self.nodes.push((all, Content::Lines(from as u32, to as u32)));
        } else {
            self.nodes.push(([0.0; 4], Content::Lines(0, 0)));
            let mid = (from + to) / 2;
            let (a, b) = (self.build(from, mid), self.build(mid, to));
            self.nodes[at] = (joined(self.nodes[a].0, self.nodes[b].0), Content::Halves(a as u32, b as u32));
        }
        at
    }

    fn visit(&self, look: impl Fn(&Bounds) -> bool, mut each: impl FnMut(&(Point, Point))) {
        let mut todo = if self.nodes.is_empty() { vec![] } else { vec![0u32] };
        while let Some(i) = todo.pop() {
            let (b, content) = &self.nodes[i as usize];
            if look(b) {
                match *content {
                    Content::Halves(a, b) => todo.extend([a, b]),
                    Content::Lines(a, b) => self.lines[a as usize..b as usize].iter().for_each(&mut each),
                }
            }
        }
    }

    /// Where these lines and those come nearest, if that is nearer than `far`.
    pub fn nearest(&self, other: &Edges, far: f64) -> Option<Gap> {
        if self.nodes.is_empty() || other.nodes.is_empty() {
            return None;
        }
        let mut best = Gap { mm: far, from: [0.0; 2], to: [0.0; 2] };
        let mut found = false;
        let mut todo = vec![(apart(self.nodes[0].0, other.nodes[0].0), 0u32, 0u32)];
        while let Some((d, i, j)) = todo.pop() {
            if d >= best.mm {
                continue;
            }
            let ((p, a), (q, b)) = (self.nodes[i as usize], other.nodes[j as usize]);
            let large = |b: Bounds| (b[2] - b[0]).max(b[3] - b[1]);
            let mut next = |pairs: [(u32, u32); 2]| {
                let mut pairs = pairs.map(|(i, j)| (apart(self.nodes[i as usize].0, other.nodes[j as usize].0), i, j));
                if pairs[0].0 < pairs[1].0 {
                    pairs.swap(0, 1); // the nearer one is looked at first
                }
                todo.extend(pairs);
            };
            match (a, b) {
                (Content::Halves(k, l), Content::Lines(..)) => next([(k, j), (l, j)]),
                (Content::Halves(k, l), Content::Halves(..)) if large(p) >= large(q) => next([(k, j), (l, j)]),
                (_, Content::Halves(k, l)) => next([(i, k), (i, l)]),
                (Content::Lines(k, l), Content::Lines(m, n)) => {
                    for &a in &self.lines[k as usize..l as usize] {
                        for &b in &other.lines[m as usize..n as usize] {
                            let g = line_to_line(a, b);
                            if g.mm < best.mm {
                                (best, found) = (g, true);
                            }
                        }
                    }
                }
            }
            if found && best.mm == 0.0 {
                break;
            }
        }
        found.then_some(best)
    }
}

fn point_to_line(p: Point, (a, b): (Point, Point)) -> (f64, Point) {
    let (d, e) = (sub(b, a), sub(p, a));
    let long = d[0] * d[0] + d[1] * d[1];
    let t = if long > 0.0 { ((d[0] * e[0] + d[1] * e[1]) / long).clamp(0.0, 1.0) } else { 0.0 };
    let q = if t == 1.0 { b } else { [a[0] + d[0] * t, a[1] + d[1] * t] };
    (dist(p, q), q)
}

fn line_to_line(a: (Point, Point), b: (Point, Point)) -> Gap {
    let side = |l: (Point, Point), p: Point| cross(sub(l.1, l.0), sub(p, l.0));
    let (s0, s1, t0, t1) = (side(a, b.0), side(a, b.1), side(b, a.0), side(b, a.1));
    if (s0 > 0.0 && s1 < 0.0 || s0 < 0.0 && s1 > 0.0) && (t0 > 0.0 && t1 < 0.0 || t0 < 0.0 && t1 > 0.0) {
        let k = s0 / (s0 - s1);
        let at = [b.0[0] + (b.1[0] - b.0[0]) * k, b.0[1] + (b.1[1] - b.0[1]) * k];
        return Gap { mm: 0.0, from: at, to: at };
    }
    let mut best = Gap { mm: f64::INFINITY, from: a.0, to: b.0 };
    for p in [a.0, a.1] {
        let (mm, q) = point_to_line(p, b);
        if mm < best.mm {
            best = Gap { mm, from: p, to: q };
        }
    }
    for p in [b.0, b.1] {
        let (mm, q) = point_to_line(p, a);
        if mm < best.mm {
            best = Gap { mm, from: q, to: p };
        }
    }
    best
}

/// (i, j, gap) for the shapes a[i], b[j] nearer to each other than `far`; with b None among a, each pair once, i < j.
pub fn near(a: &[&Shape], b: Option<&[&Shape]>, far: f64) -> Vec<(usize, usize, Gap)> {
    let order = |all: &[&Shape]| {
        let mut out: Vec<(Bounds, usize)> =
            all.iter().enumerate().filter(|(_, s)| !s.is_empty()).map(|(i, s)| (s.bounds(), i)).collect();
        out.sort_by(|p, q| p.0[0].total_cmp(&q.0[0]).then(p.1.cmp(&q.1)));
        out
    };
    let mut out = vec![];
    let mut look = |i: usize, j: usize, p: &Shape, q: &Shape| {
        if let Some(gap) = p.gap(q, far) {
            out.push((i, j, gap));
        }
    };
    // from left to right: each with those that begin before it ends
    let first = order(a);
    match b {
        None => {
            for (k, (p, i)) in first.iter().enumerate() {
                for (q, j) in first[k + 1..].iter().take_while(|(q, _)| q[0] < p[2] + far) {
                    if apart(*p, *q) < far {
                        look(*i.min(j), *i.max(j), a[*i.min(j)], a[*i.max(j)]);
                    }
                }
            }
        }
        Some(b) => {
            let second = order(b);
            let widest = second.iter().map(|(q, _)| q[2] - q[0]).fold(0.0, f64::max);
            for (p, i) in &first {
                let from = second.partition_point(|(q, _)| q[0] < p[0] - far - widest);
                for (q, j) in second[from..].iter().take_while(|(q, _)| q[0] < p[2] + far) {
                    if apart(*p, *q) < far {
                        look(*i, *j, a[*i], b[*j]);
                    }
                }
            }
        }
    }
    out.sort_by_key(|&(i, j, _)| (i, j));
    out
}

// ---- lines that close
/// What closed lines enclose, those inside others cut out of them; None where nothing is closed. Loose ends up to
/// 0.02 mm apart are joined.
pub fn closed(paths: &[Vec<Point>]) -> Option<Shape> {
    let mut spots: Vec<Point> = vec![];
    let mut spot = |p: Point| match spots.iter().find(|&&q| dist(p, q) < 1e-4) {
        Some(&q) => q, // the same point, but for rounding
        None => {
            spots.push(p);
            p
        }
    };
    let mut paths: Vec<Vec<Point>> = paths.iter().filter(|p| p.len() > 1).cloned().collect();
    for path in &mut paths {
        let last = path.len() - 1;
        (path[0], path[last]) = (spot(path[0]), spot(path[last]));
    }
    let met = |p: Point| paths.iter().flat_map(|q| [q[0], q[q.len() - 1]]).filter(|&q| q == p).count();
    let loose: Vec<Point> = spots.iter().copied().filter(|&p| met(p) == 1).collect();
    let mut pairs = vec![];
    for i in 0..loose.len() {
        for j in 0..i {
            let d = dist(loose[i], loose[j]);
            if d <= 0.02 {
                pairs.push(((d * 1e6).round() as i64, i, j));
            }
        }
    }
    pairs.sort();
    let mut to: Vec<(Point, Point)> = vec![];
    for (_, i, j) in pairs {
        let (p, q) = (loose[i], loose[j]);
        if !to.iter().any(|t| t.0 == p || t.0 == q) {
            let one = if p < q { p } else { q }; // whatever the order of the lines
            to.extend([(p, one), (q, one)]);
        }
    }
    let put = |p: Point| to.iter().find(|t| t.0 == p).map_or(p, |t| t.1);
    let mut lines = vec![];
    for path in &mut paths {
        let last = path.len() - 1;
        (path[0], path[last]) = (put(path[0]), put(path[last]));
        lines.extend(path.windows(2).map(|w| (w[0], w[1])));
    }
    let mut faces: Vec<Shape> = faces(&lines).iter().map(|r| Shape::polygon(r)).filter(|s| !s.is_empty()).collect();
    faces.sort_by(|a, b| b.area().total_cmp(&a.area()));
    let mut out = Shape::default();
    for f in faces {
        out = if out.contains(f.inner_point()) { out.difference(&f) } else { Shape::union([&out, &f]) };
    }
    (!out.is_empty()).then_some(out)
}

/// The outer rings of the areas that lines divide the plane into.
fn faces(lines: &[(Point, Point)]) -> Vec<Ring> {
    use std::collections::{BTreeMap, BTreeSet};
    type Node = (i64, i64);
    let node = |p: Point| ((p[0] * GRID).round() as i64, (p[1] * GRID).round() as i64);
    let back = |n: Node| [n.0 as f64 / GRID, n.1 as f64 / GRID];
    // cut where they cross or touch
    let mut order: Vec<usize> = (0..lines.len()).collect();
    let span = |i: usize| (lines[i].0[0].min(lines[i].1[0]), lines[i].0[0].max(lines[i].1[0]));
    order.sort_by(|&a, &b| span(a).0.total_cmp(&span(b).0));
    let mut cuts: Vec<Vec<Point>> = lines.iter().map(|l| vec![l.0, l.1]).collect();
    for (k, &i) in order.iter().enumerate() {
        for &j in order[k + 1..].iter().take_while(|&&j| span(j).0 <= span(i).1 + 1e-6) {
            let (a, b) = (lines[i], lines[j]);
            let g = line_to_line(a, b);
            if g.mm <= 1.5 / GRID {
                cuts[i].push(g.to);
                cuts[j].push(g.to);
                for p in [b.0, b.1] {
                    if point_to_line(p, a).0 <= 1.5 / GRID {
                        cuts[i].push(p);
                    }
                }
                for p in [a.0, a.1] {
                    if point_to_line(p, b).0 <= 1.5 / GRID {
                        cuts[j].push(p);
                    }
                }
            }
        }
    }
    let mut ways: BTreeSet<(Node, Node)> = BTreeSet::new();
    for (i, mut on) in cuts.into_iter().enumerate() {
        let from = lines[i].0;
        on.sort_by(|p, q| dist(from, *p).total_cmp(&dist(from, *q)));
        for w in on.windows(2).map(|w| (node(w[0]), node(w[1]))).filter(|w| w.0 != w.1) {
            ways.extend([w, (w.1, w.0)]);
        }
    }
    loop {
        let mut out_of: BTreeMap<Node, Vec<Node>> = BTreeMap::new();
        for &(a, b) in &ways {
            out_of.entry(a).or_default().push(b);
        }
        for (a, to) in &mut out_of {
            to.sort_by(|p, q| {
                let t = |n: &Node| ((n.1 - a.1) as f64).atan2((n.0 - a.0) as f64);
                t(p).total_cmp(&t(q))
            });
        }
        // round each area: always the next way to the one side
        let mut left = ways.clone();
        let (mut rings, mut bridges) = (vec![], vec![]);
        while let Some(&first) = left.iter().next() {
            let (mut ring, mut at) = (vec![], first);
            while left.remove(&at) {
                ring.push(at);
                let to = &out_of[&at.1];
                let k = to.iter().position(|&n| n == at.0).expect("each way is there in both directions");
                at = (at.1, to[(k + to.len() - 1) % to.len()]);
            }
            let own: BTreeSet<_> = ring.iter().copied().collect();
            bridges.extend(ring.iter().copied().filter(|&(a, b)| own.contains(&(b, a))));
            rings.push(ring.iter().map(|w| back(w.0)).collect::<Ring>());
        }
        if bridges.is_empty() {
            return rings.into_iter().filter(|r| signed(r) > 0.0).collect();
        }
        for b in bridges {
            ways.remove(&b); // it has the same area on both sides and closes nothing
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn is(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-6
    }

    #[test]
    fn areas_add_up() {
        let (a, b) = (Shape::rect(0.0, 0.0, 4.0, 4.0), Shape::rect(2.0, 2.0, 6.0, 6.0));
        assert!(is(Shape::union([&a, &b]).area(), 28.0));
        assert!(is(a.intersection(&b).area(), 4.0));
        assert!(is(a.difference(&b).area(), 12.0));
        let ring = a.difference(&Shape::rect(1.0, 1.0, 3.0, 3.0));
        assert!(is(ring.area(), 12.0) && ring.parts()[0].len() == 2);
        assert_eq!(ring.centroid().map(|v| (v * 1e6).round()), [2e6, 2e6]);
        assert!(!ring.contains([2.0, 2.0]) && ring.contains([0.5, 2.0]) && ring.contains(ring.inner_point()));
    }

    #[test]
    fn larger_and_smaller() {
        let a = Shape::rect(0.0, 0.0, 4.0, 2.0);
        assert!((a.grown(1.0).area() - (8.0 + 12.0 + PI)).abs() < 0.005);
        assert!(is(a.grown_sharp(1.0).area(), 24.0));
        assert!(is(a.grown(-0.5).area(), 3.0) && a.grown(-1.001).is_empty());
        let ring = a.grown(1.0).difference(&Shape::rect(1.0, 0.5, 3.0, 1.5));
        assert!(ring.grown(0.51).parts()[0].len() == 1, "the hole closes");
        // back where it came from, corners rounded
        assert!((ring.grown(-0.2).grown(0.2).area() - ring.area()).abs() < 0.01);
    }

    #[test]
    fn distances() {
        let (a, b) = (Shape::disc([0.0, 0.0], 1.0), Shape::disc([4.0, 0.0], 1.0));
        assert!(is(a.distance(&b), 2.0));
        assert!(a.gap(&b, 2.0).is_none() && a.gap(&b, 2.001).is_some());
        assert_eq!(Shape::disc([0.0, 0.0], 9.0).distance(&b), 0.0, "one inside the other");
        let ring = Shape::disc([0.0, 0.0], 9.0).difference(&Shape::disc([0.0, 0.0], 8.0));
        assert!((ring.distance(&a) - 7.0).abs() < FINE && ring.within(&a).is_none());
        assert!((Shape::disc([0.0, 0.0], 9.0).within(&b).unwrap().mm - 4.0).abs() < FINE);
        assert!(!Shape::disc([0.0, 0.0], 0.5).covers(&a) && !ring.covers(&a) && !a.covers(&ring));
    }

    #[test]
    fn a_line_stays_inside_or_not() {
        let l = Shape::polygon(&[[0.0, 0.0], [4.0, 0.0], [4.0, 1.0], [1.0, 1.0], [1.0, 4.0], [0.0, 4.0]]);
        assert!(l.covers_line([0.5, 3.5], [0.5, 0.5]) && !l.covers_line([0.5, 3.5], [3.5, 0.5]));
    }

    #[test]
    fn corners_that_do_not_matter_go() {
        let ring = Shape::disc([0.0, 0.0], 5.0).difference(&Shape::disc([1.0, 0.0], 2.0));
        let thin = ring.simpler(0.01);
        let corners = |s: &Shape| s.rings().map(Vec::len).sum::<usize>();
        assert!(corners(&thin) * 3 < corners(&ring) && thin.rings().count() == 2);
        assert!(ring.grown(0.0101).covers(&thin) && thin.grown(0.0101).covers(&ring));
        assert!(Shape::rect(0.0, 0.0, 5.0, 0.005).simpler(0.01).is_empty(), "thinner than that");
    }

    #[test]
    fn shrinking_past_nothing_leaves_nothing() {
        let l = Shape::polygon(&[[0.0, 0.0], [4.0, 0.0], [4.0, 1.0], [1.0, 1.0], [1.0, 4.0], [0.0, 4.0]]);
        // in the corner, round the inner corner, the place for a disc is larger than in the arms
        assert!(l.grown(-0.49).parts().len() == 1 && l.grown(-0.7).is_empty());
        assert!([0.6, 1.0, 3.0].iter().all(|by| Shape::rect(0.0, 0.0, 1.0, 1.0).grown(-by).is_empty()));
        // a hole that is grown shut, and one that eats all round it
        let frame = Shape::rect(0.0, 0.0, 9.0, 9.0).difference(&Shape::rect(4.0, 4.0, 5.0, 5.0));
        assert!(frame.grown(0.6).rings().count() == 1 && !frame.grown(-2.3).is_empty() && frame.grown(-2.4).is_empty());
    }

    #[test]
    fn lines_that_close() {
        let rect = |x0: f64, y0: f64, x1: f64, y1: f64| vec![[x0, y0], [x1, y0], [x1, y1], [x0, y1], [x0, y0]];
        let area = |paths: &[Vec<Point>]| closed(paths).map_or(0.0, |s| s.area());
        assert!(is(
            area(&[rect(0.0, 0.0, 9.0, 9.0), rect(2.0, 2.0, 4.0, 4.0), rect(3.0, 3.0, 3.5, 3.5)]),
            81.0 - 4.0 + 0.25
        ));
        assert!(is(area(&[rect(0.0, 0.0, 4.0, 4.0), rect(2.0, 2.0, 6.0, 6.0)]), 28.0), "two that overlap");
        assert!(is(area(&[rect(0.0, 0.0, 4.0, 4.0), rect(4.0, 0.0, 6.0, 4.0)]), 24.0), "two that share an edge");
        let mut torn = rect(0.0, 0.0, 9.0, 9.0);
        torn[4] = [0.0, 0.015];
        assert!((area(&[torn.clone()]) - 81.0).abs() < 0.1);
        torn[4] = [0.0, 0.05];
        assert!(closed(&[torn]).is_none());
        // a line from the edge to a hole, and one that ends in the open, enclose nothing
        let more = [
            rect(0.0, 0.0, 9.0, 9.0),
            rect(2.0, 2.0, 4.0, 4.0),
            vec![[0.0, 0.0], [2.0, 2.0]],
            vec![[9.0, 9.0], [7.0, 7.0]],
        ];
        assert!(is(area(&more), 77.0));
    }
}
