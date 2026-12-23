//! The print: outlines and marks of the parts, their references, and the texts a design asks for.
//!
//! Texts are drawn with a pen of one width, in letters made for this. Nothing is printed on an opening of the solder mask
//! or beyond the board's edge: lines of footprints are cut there, texts are put where there is room. A text the design
//! asks for and that finds no place is a fault of the board. A reference that finds none is only told, as the drawing for
//! the assembler has them all.
use crate::board::Footprints;
use crate::footprint::{Drawing, Footprint};
use crate::layout::{CopperKind, Layout};
use crate::shape::{Bounds, Point, Ring, Shape, dist, joined, turned};
use gruenspan::design::{Design, Side, Spot, Text};
use std::collections::{BTreeMap, BTreeSet};

/// Letters as lines through points "xy" on a grid: x from 0 to 4, y from 0 (top of a capital) over 6 (the line it stands
/// on) to 8.
#[rustfmt::skip]
const LETTERS: &[(char, &str)] = &[
    ('A', "06 20 46,14 34"),
    ('B', "00 06 36 45 44 33 42 41 30 00,03 33"),
    ('C', "41 30 10 01 05 16 36 45"),
    ('D', "00 06 26 44 42 20 00"),
    ('E', "40 00 06 46,03 33"),
    ('F', "40 00 06,03 33"),
    ('G', "41 30 10 01 05 16 36 45 43 23"),
    ('H', "00 06,40 46,03 43"),
    ('I', "10 30,20 26,16 36"),
    ('J', "20 40,30 35 26 16 05"),
    ('K', "00 06,40 03 46"),
    ('L', "00 06 46"),
    ('M', "06 00 23 40 46"),
    ('N', "06 00 46 40"),
    ('O', "10 01 05 16 36 45 41 30 10"),
    ('P', "06 00 30 41 42 33 03"),
    ('Q', "10 01 05 16 36 45 41 30 10,24 46"),
    ('R', "06 00 30 41 42 33 03,23 46"),
    ('S', "41 30 10 01 02 13 33 44 45 36 16 05"),
    ('T', "00 40,20 26"),
    ('U', "00 05 16 36 45 40"),
    ('V', "00 26 40"),
    ('W', "00 16 23 36 40"),
    ('X', "00 46,40 06"),
    ('Y', "00 23 40,23 26"),
    ('Z', "00 40 06 46"),
    ('a', "12 32 43 46,44 14 05 16 36 45"),
    ('b', "00 06,03 12 32 43 45 36 16 05"),
    ('c', "42 12 03 05 16 46"),
    ('d', "40 46,43 32 12 03 05 16 36 45"),
    ('e', "04 44 43 32 12 03 05 16 36"),
    ('f', "30 21 26,12 32"),
    ('g', "42 47 38 18,43 32 12 03 05 16 36 45"),
    ('h', "00 06,03 12 32 43 46"),
    ('i', "12 22 26,20 20,16 36"),
    ('j', "12 32 37 28 18,30 30"),
    ('k', "00 06,32 04 36"),
    ('l', "10 20 26,16 36"),
    ('m', "06 02,03 12 23 26,23 32 43 46"),
    ('n', "02 06,03 12 32 43 46"),
    ('o', "12 03 05 16 36 45 43 32 12"),
    ('p', "02 08,03 12 32 43 45 36 16 05"),
    ('q', "42 48,43 32 12 03 05 16 36 45"),
    ('r', "02 06,04 22 42"),
    ('s', "42 12 03 14 34 45 36 06"),
    ('t', "20 25 36,12 32"),
    ('u', "02 05 16 36 45,42 46"),
    ('v', "02 26 42"),
    ('w', "02 16 24 36 42"),
    ('x', "02 46,42 06"),
    ('y', "02 26,42 26 18"),
    ('z', "02 42 06 46"),
    ('0', "10 01 05 16 36 45 41 30 10,05 41"),
    ('1', "02 20 26,06 46"),
    ('2', "01 10 30 41 42 06 46"),
    ('3', "01 10 30 41 42 33 44 45 36 16 05,13 33"),
    ('4', "36 30 04 44"),
    ('5', "40 00 03 33 44 45 36 16 05"),
    ('6', "40 20 02 05 16 36 45 44 33 03"),
    ('7', "00 40 16"),
    ('8', "10 01 02 13 04 05 16 36 45 44 33 42 41 30 10,13 33"),
    ('9', "06 26 44 41 30 10 01 02 13 43"),
    ('.', "26 26"),
    (',', "26 17"),
    (':', "22 22,26 26"),
    (';', "22 22,26 17"),
    ('!', "20 24,26 26"),
    ('?', "01 10 30 41 42 24,26 26"),
    ('-', "03 43"),
    ('+', "03 43,21 25"),
    ('*', "03 43,11 35,31 15"),
    ('/', "06 40"),
    ('\\', "00 46"),
    ('=', "02 42,04 44"),
    ('_', "06 46"),
    ('(', "30 12 14 36"),
    (')', "10 32 34 16"),
    ('[', "30 10 16 36"),
    (']', "10 30 36 16"),
    ('<', "40 03 46"),
    ('>', "00 43 06"),
    ('|', "20 26"),
    ('\'', "20 21"),
    ('"', "10 11,30 31"),
    ('#', "11 15,31 35,02 42,04 44"),
    ('%', "06 40,00 00,46 46"),
    ('&', "46 01 10 21 04 05 16 26 44"),
    ('@', "34 14 13 33 35 45 41 30 10 01 05 16 36"),
    ('$', "41 01 03 43 45 05,20 26"),
    ('^', "02 20 42"),
    ('~', "03 12 34 43"),
    ('{', "30 21 22 13 24 25 36"),
    ('}', "10 21 22 33 24 25 16"),
    ('°', "10 01 12 21 10"),
    ('µ', "02 08,05 16 36 45,42 46"),
    ('Ω', "06 16 14 03 01 10 30 41 43 34 36 46"),
    ('±', "02 42,20 24,06 46"),
    ('Ø', "10 01 05 16 36 45 41 30 10,06 40"),
];
/// Units of the grid that make a capital.
pub const HIGH: f64 = 6.0;
/// Units from one letter to the next.
pub const STEP: f64 = 6.0;
/// Between two texts, so that they do not read as one, in mm.
const BETWEEN: f64 = 0.5;
/// What print keeps from the board's edge, in mm.
const INSET: f64 = 0.2;
/// Shorter pieces of cut lines are left out, in mm.
const LEAST: f64 = 0.3;

/// Places that are so nearly as good count as the same, and the first of them is taken, in mm.
const TIE: f64 = 1e-6;

type Line = Vec<Point>;

fn letter(c: char) -> Option<&'static str> {
    LETTERS.iter().find(|l| l.0 == c).map(|l| l.1)
}

/// The characters of a text for which there are no letters.
pub fn unknown(text: &str) -> BTreeSet<char> {
    text.chars().filter(|&c| c != ' ' && letter(c).is_none()).collect()
}

/// The lines of a text whose capitals are `size` mm high, about its middle (or its left or right end). What there is no
/// letter for is left out: ask [`unknown`] first.
pub fn lines(text: &str, size: f64, turn: f64, align: &str, mirror: bool) -> Vec<Line> {
    let k = size / HIGH;
    let wide = (STEP * text.chars().count() as f64 - (STEP - 4.0)).max(0.0) * k;
    let x0 = match align {
        "left" => 0.0,
        "right" => -wide,
        _ => -wide / 2.0,
    };
    let point = |n: usize, p: &str| {
        let [x, y] = [p.as_bytes()[0], p.as_bytes()[1]].map(|b| f64::from(b - b'0'));
        let x = x0 + (STEP * n as f64 + x) * k;
        turned([if mirror { -x } else { x }, (y - HIGH / 2.0) * k], turn)
    };
    let strokes = text.chars().enumerate().filter_map(|(n, c)| Some((n, letter(c)?)));
    strokes.flat_map(|(n, all)| all.split(',').map(move |l| l.split(' ').map(|p| point(n, p)).collect())).collect()
}

/// Lines as printed.
pub fn ink(lines: &[Line], width: f64) -> Shape {
    Shape::union(&lines.iter().map(|l| Shape::stroke(l, width)).collect::<Vec<_>>())
}

fn shifted(shape: &Shape, by: Point) -> Shape {
    shape.moved(|p| [p[0] + by[0], p[1] + by[1]])
}

fn rect(b: Bounds) -> Shape {
    Shape::rect(b[0], b[1], b[2], b[3])
}

fn pen(design: &Design, t: &Text) -> (f64, f64) {
    (t.size.unwrap_or(design.silk.size), t.line.unwrap_or(design.silk.line))
}

/// The texts with a place of their own, as printed.
pub fn placed(design: &Design) -> impl Iterator<Item = (&Text, Shape)> {
    design.texts.iter().filter_map(|t| {
        let (size, line) = pen(design, t);
        let shape = ink(&lines(&t.text, size, t.turn, &t.align, t.side == Side::Back), line);
        Some((t, shifted(&shape, t.at?)))
    })
}

/// One side of the board.
struct Sheet<'a> {
    gap: f64,
    /// Where print may be.
    board: Shape,
    /// Openings of the mask and holes, and what is kept from them.
    bare: Shape,
    vias: Vec<&'a Shape>,
    parts: BTreeMap<&'a str, Shape>,
    /// Openings grown by half a pen, by its width in nm.
    grown: BTreeMap<u64, Shape>,
    /// The boxes of the texts that are there.
    done: Vec<Shape>,
    texts: Vec<Shape>,
}

/// What a text wants of its place.
struct Wish<'a> {
    text: &'a str,
    size: f64,
    line: f64,
    turns: &'a [f64],
    /// The farthest it may be from what it stands by.
    far: f64,
    /// The part it may lie on.
    own: &'a str,
    /// The part it names: no other may be as near.
    names: &'a str,
}

/// Are the boxes round two shapes less than that apart? (Only then is it worth to measure.)
fn close(a: &Shape, b: &Shape, far: f64) -> bool {
    let (a, b) = (a.bounds(), b.bounds());
    a[0] - b[2] < far && b[0] - a[2] < far && a[1] - b[3] < far && b[1] - a[3] < far
}

fn touches(a: &Shape, b: &Shape) -> bool {
    close(a, b, 1e-9) && a.touches(b)
}

impl<'a> Sheet<'a> {
    fn new(layout: &'a Layout, side: Side, gap: f64) -> Sheet<'a> {
        let (n, layer) = match side {
            Side::Front => (0, 0),
            Side::Back => (1, layout.layers.len() - 1),
        };
        let holes = layout.holes.iter().filter(|h| !h.via).map(|h| &h.shape);
        let bare: Vec<Shape> = layout.mask[n].iter().chain(holes).map(|s| s.grown(gap)).collect();
        let yards = layout.parts.iter().filter_map(|p| Some((p.name.as_str(), p.on(side)?.clone())));
        let mut parts: BTreeMap<&str, Shape> = yards.collect();
        // a part without a courtyard is where its pads are
        let mut pads: BTreeMap<&str, Vec<Shape>> = BTreeMap::new();
        for c in layout.copper.iter().filter(|c| c.kind == CopperKind::Pad && c.layer == layer) {
            if !parts.contains_key(c.part.as_str()) {
                pads.entry(&c.part).or_default().push(c.shape.grown(gap));
            }
        }
        parts.extend(pads.into_iter().map(|(name, all)| (name, Shape::union(&all))));
        Sheet {
            gap,
            board: layout.outline.as_ref().map(|o| o.grown(-INSET)).unwrap_or_default(),
            bare: Shape::union(&bare),
            vias: layout.holes.iter().filter(|h| h.via).map(|h| &h.shape).collect(),
            parts,
            grown: BTreeMap::new(),
            done: vec![],
            texts: vec![],
        }
    }

    fn print(&mut self, text: Shape) {
        self.done.push(rect(text.bounds()));
        self.texts.push(text);
    }

    /// May this be printed here, and is it seen when the parts are on the board?
    fn free(&self, shape: &Shape, own: &str, apart: f64) -> bool {
        self.board.covers(shape)
            && !touches(&self.bare, shape)
            && !self.parts.iter().any(|(name, s)| *name != own && touches(s, shape))
            && !self.done.iter().any(|s| s.gap(shape, apart - TIE).is_some())
    }

    /// Is another part as near to this name of a part as the part itself?
    fn mistaken(&self, shape: &Shape, name: &str) -> bool {
        let Some(own) = self.parts.get(name) else { return false };
        let off = shape.distance(own) + 1e-9;
        self.parts.iter().any(|(other, s)| *other != name && close(shape, s, off) && shape.gap(s, off).is_some())
    }

    /// The text as near to a box as there is room: beside it first, then farther along and away.
    fn near(&self, wish: &Wish, [x0, y0, x1, y1]: Bounds, mirror: bool) -> Option<Shape> {
        let middle = [(x0 + x1) / 2.0, (y0 + y1) / 2.0];
        let mut best: Option<(f64, Shape)> = None;
        for &turn in wish.turns {
            let shape = ink(&lines(wish.text, wish.size, turn, "center", mirror), wish.line);
            let [a, b, c, d] = shape.bounds();
            let (w, h, own) = ((c - a) / 2.0, (d - b) / 2.0, [(a + c) / 2.0, (b + d) / 2.0]);
            for off in [self.gap, 0.4, 0.7, 1.0, wish.far] {
                let spots = (-4..=4).flat_map(|t| {
                    let t = f64::from(t) / 4.0;
                    let along = [middle[0] + t * ((x1 - x0) / 2.0 + w), middle[1] + t * ((y1 - y0) / 2.0 + h)];
                    [
                        [along[0], y0 - off - h],
                        [along[0], y1 + off + h],
                        [x0 - off - w, along[1]],
                        [x1 + off + w, along[1]],
                    ]
                });
                for at in spots {
                    let mut cost = dist(at, middle) + if turn != 0.0 { 0.5 } else { 0.0 };
                    let worse = |cost: f64| best.as_ref().is_some_and(|b| cost > b.0 - TIE);
                    if worse(cost) {
                        continue;
                    }
                    let room = Shape::rect(at[0] - w, at[1] - h, at[0] + w, at[1] + h);
                    if !self.free(&room, wish.own, BETWEEN) || self.mistaken(&room, wish.names) {
                        continue;
                    }
                    let put = shifted(&shape, [at[0] - own[0], at[1] - own[1]]);
                    cost += if self.vias.iter().any(|v| touches(v, &put)) { 2.0 } else { 0.0 };
                    if !worse(cost) {
                        best = Some((cost, put));
                    }
                }
            }
        }
        best.map(|b| b.1)
    }

    /// The drawing of a footprint without what lies on openings or beyond the edge.
    fn cut(&mut self, path: &[Point], d: &Drawing) -> Vec<Shape> {
        let mut out = vec![];
        if d.width > 0.0 && path.len() > 1 {
            let half = d.width / 2.0;
            let bare = self.grown.entry((d.width * 1e6).round() as u64).or_insert_with(|| self.bare.grown(half - TIE));
            let long = |l: &Line| l.windows(2).map(|p| dist(p[0], p[1])).sum::<f64>() >= LEAST - TIE;
            out.extend(clipped(path, &self.board, bare).iter().filter(|l| long(l)).map(|l| Shape::stroke(l, d.width)));
        }
        if d.fill && path.len() > 3 {
            let left = Shape::polygon(path).intersection(&self.board).difference(&self.bare);
            out.extend(left.pieces().into_iter().filter(|p| p.area() > 0.02));
        }
        out
    }
}

/// The pieces of a line that lie in one shape and not in the other.
fn clipped(path: &[Point], within: &Shape, without: &Shape) -> Vec<Line> {
    let sides = |r: &Ring| r.iter().copied().zip(r.iter().copied().cycle().skip(1)).collect::<Vec<_>>();
    let around = path.iter().map(|p| [p[0], p[1], p[0], p[1]]).reduce(joined).expect("a line has points");
    let near = |(p, q): &(Point, Point)| (0..2).all(|i| p[i].max(q[i]) >= around[i] && p[i].min(q[i]) <= around[i + 2]);
    let edges: Vec<_> = within.rings().chain(without.rings()).flat_map(sides).filter(near).collect();
    let mut out: Vec<Line> = vec![];
    let mut open = false; // does the last piece go on?
    for w in path.windows(2) {
        let (a, b) = (w[0], w[1]);
        let at = |t: f64| [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
        let cross = |u: Point, v: Point| u[0] * v[1] - u[1] * v[0];
        let mut cuts = vec![0.0, 1.0];
        for (p, q) in &edges {
            let (along, edge, to) =
                ([b[0] - a[0], b[1] - a[1]], [q[0] - p[0], q[1] - p[1]], [p[0] - a[0], p[1] - a[1]]);
            let k = cross(along, edge);
            let (t, s) = (cross(to, edge) / k, cross(to, along) / k);
            if k != 0.0 && t > 0.0 && t < 1.0 && (0.0..=1.0).contains(&s) {
                cuts.push(t);
            }
        }
        cuts.sort_by(f64::total_cmp);
        for t in cuts.windows(2).filter(|t| t[1] - t[0] > 1e-12) {
            let middle = at((t[0] + t[1]) / 2.0);
            if !within.contains(middle) || without.contains(middle) {
                open = false;
                continue;
            }
            if !open {
                out.push(vec![at(t[0])]);
            }
            out.last_mut().expect("begun above").push(at(t[1]));
            open = true;
        }
    }
    out
}

/// Put the print on the board that `layout` is, and return the references that found no place. `spots`: where the parts
/// are that the design does not fix.
pub fn print(design: &Design, prints: &Footprints, spots: &BTreeMap<String, Spot>, layout: &mut Layout) -> Vec<String> {
    let silk = &design.silk;
    let there = layout.clone();
    let mut sheets = [Side::Front, Side::Back].map(|s| Sheet::new(&there, s, silk.gap));
    let index = |s: Side| usize::from(s == Side::Back);
    let spot = |name: &str| design.parts[name].fixed.as_ref().or(spots.get(name));
    let mut out = [vec![], vec![]];

    let mut behind: BTreeMap<&str, Footprint> = BTreeMap::new();
    for (name, part) in &design.parts {
        let (Some(spot), Some(print)) = (spot(name), prints.get(&part.footprint)) else { continue };
        let print = match spot.side {
            Side::Front => print,
            Side::Back => behind.entry(&part.footprint).or_insert_with(|| print.flipped(&layout.layers)),
        };
        for d in &print.drawings {
            let n = match d.on.as_str() {
                "silk front" => 0,
                "silk back" => 1,
                _ => continue,
            };
            let to = |p: &Point| {
                let q = turned(*p, spot.turn);
                [spot.at[0] + q[0], spot.at[1] + q[1]]
            };
            out[n].extend(sheets[n].cut(&d.path.iter().map(to).collect::<Vec<_>>(), d));
        }
    }

    // the texts asked for: those with a place first
    let pads = there.copper.iter().filter(|c| c.kind == CopperKind::Pad).map(|c| (c.name.as_str(), c.shape.bounds()));
    let pads: BTreeMap<&str, Bounds> = pads.collect();
    layout.unprinted = vec![];
    let mut put = |t: &Text, shape: Option<Shape>, sheet: &mut Sheet| match shape {
        Some(shape) if unknown(&t.text).is_empty() => sheet.print(shape),
        _ => {
            let by = if t.by.is_empty() { String::new() } else { format!(", by {}", t.by) };
            layout.unprinted.push(format!("{}, {}{by}", t.text, t.side.name()));
        }
    };
    for (t, shape) in placed(design) {
        let sheet = &mut sheets[index(t.side)];
        let free = sheet.free(&shape, "", silk.gap);
        put(t, free.then_some(shape), sheet);
    }
    let of = |pad: &'_ str| pad.split_once('.').map_or(pad.to_string(), |p| p.0.to_string());
    for t in design.texts.iter().filter(|t| t.at.is_none()) {
        let sheet = &mut sheets[index(t.side)];
        let pad = pads.get(t.by.as_str()).copied();
        let around = pad.or_else(|| sheet.parts.get(t.by.as_str()).map(Shape::bounds));
        let own = if pad.is_some() { of(&t.by) } else { String::new() };
        let (size, line) = pen(design, t);
        let wish = Wish { text: &t.text, size, line, turns: &[t.turn], far: 1.5, own: &own, names: "" };
        put(t, around.and_then(|b| sheet.near(&wish, b, t.side == Side::Back)), sheet);
    }

    // the references, those of small parts first: they have the least room
    let mut unnamed = vec![];
    if silk.references {
        let named: BTreeSet<String> = design.texts.iter().map(|t| of(&t.by)).collect();
        let mut todo: Vec<(f64, &str, Side)> = vec![];
        for (name, _) in design.parts.iter().filter(|(n, p)| p.fitted && !p.kind.is_empty() && !named.contains(*n)) {
            let Some(side) = spot(name).map(|s| s.side) else { continue };
            todo.extend(
                sheets[index(side)].parts.get(name.as_str()).map(|s| ((s.area() / TIE).round(), name.as_str(), side)),
            );
        }
        todo.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(b.1)));
        for (_, name, side) in todo {
            let sheet = &mut sheets[index(side)];
            let wish = Wish {
                text: name,
                size: silk.size,
                line: silk.line,
                turns: &[0.0, 90.0],
                far: 1.0,
                own: "",
                names: name,
            };
            match sheet.near(&wish, sheet.parts[name].bounds(), side == Side::Back) {
                Some(shape) if unknown(name).is_empty() => sheet.print(shape),
                _ => unnamed.push(name.to_string()),
            }
        }
    }
    for (all, sheet) in out.iter_mut().zip(sheets) {
        all.extend(sheet.texts);
    }
    layout.silk = Some(out);
    unnamed
}
