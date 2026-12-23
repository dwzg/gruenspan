//! Where the parts of a design go: the design as a problem for the placer, and its answer as places.
//!
//! Of the requirements `near` and `path` pull two pads together, `edge` keeps a part in a strip along the board's edge,
//! `side` says where it may be, and `length` makes a net's pads stay closer. What is fixed in the design stays. The
//! placer counts lengths and knows nothing of tracks: whether a placement can be routed, routing it shows.
use crate::cover::{cover, moved, round_two};
use crate::{side_by_side, spots_of, stub};
use gruenspan::design::{Design, Requirement, Side, Spot, Text};
use gruenspan_board::board::{Footprints, Routed, draw, edge_lines};
use gruenspan_board::check::check;
use gruenspan_board::footprint::Margins;
use gruenspan_board::layout::Layout;
use gruenspan_board::shape::{Bounds, Point, Shape, closed, turned};
use gruenspan_board::verdict::{Answer, State, answers};
use gruenspan_route::place::{Keep, Net, Part, Problem, Shape as Form, Tether, place as solve};
use std::collections::{BTreeMap, BTreeSet, HashMap};

/// A net with more pads than this is a supply rail: it is everywhere, and pulls less.
const RAIL: usize = 5;
/// mm between courtyards: room for a track's edge.
const GAP: f64 = 0.2;
/// What a millimetre between two pads that are to be near counts, against one of a net's box; beyond the limit it is
/// far more.
const PULL: f64 = 0.5;
/// mm: how much worse a move may be at the start where such limits hold. From a colder start the parts of a tight group
/// blocked each other: of 8 placements one met every limit, not six.
const WARM: f64 = 25.0;
/// Of the length a way through copper may have, this much is left for the straight line.
const WAY: f64 = 0.7;
/// mm round the pads of a part that has no courtyard.
const BARE: f64 = 0.25;
/// Share of the front that courtyards may take before parts are put on the back.
const FULL: f64 = 0.6;
/// mm that must be saved for a part to go to the back, once parts may be there.
const BACK: f64 = 2.5;
/// Height of the bands that stand for a shape that is no rectangle, mm.
const BAND: f64 = 0.25;

pub type Spots = BTreeMap<String, Spot>;

#[derive(Clone, Debug)]
pub struct Placed {
    /// Of all parts.
    pub spots: Spots,
    /// How many faults there are: parts that overlap, hang over the edge and the like.
    pub wrong: usize,
    /// Requirements about places that are not met.
    pub unmet: Vec<Answer>,
    /// The placer's, mm.
    pub cost: f64,
    pub seed: u64,
}

impl Placed {
    /// Lower is better.
    fn rank(&self) -> (usize, usize, f64) {
        (self.wrong, self.unmet.len(), self.cost)
    }
}

/// What a problem is made with beyond the design.
#[derive(Clone, Debug, Default)]
pub struct Wish {
    /// Parts that stay where they are though the design does not fix them.
    pub held: Spots,
    pub seed: u64,
    /// By the number of a requirement: how much it pulls.
    pub pulls: BTreeMap<usize, f64>,
    /// Parts that may go to the back do.
    pub back: bool,
}

fn letter(side: Side) -> &'static str {
    if side == Side::Front { "F" } else { "B" }
}

/// One part alone, about its origin.
fn alone(design: &Design, prints: &Footprints, name: &str, turn: f64, side: Side) -> Layout {
    let mut l = Layout { layers: design.layers.clone(), ..Layout::default() };
    let spot = Spot { at: [0.0, 0.0], turn, side };
    prints[&design.parts[name].footprint].place(&mut l, name, &spot, |_| String::new(), Margins::default());
    l
}

fn yards(l: &Layout) -> [Option<&Shape>; 2] {
    [Side::Front, Side::Back].map(|s| l.parts[0].on(s))
}

struct Forms {
    /// By turn and side, "90/F".
    shapes: HashMap<String, Form>,
    /// In the way on both sides.
    through: bool,
    area: f64,
    /// What the box is larger by than the part.
    more: f64,
}

fn forms(design: &Design, prints: &Footprints, name: &str, turns: &[f64], sides: &[Side]) -> Forms {
    let mut out = Forms { shapes: HashMap::new(), through: false, area: 0.0, more: 0.0 };
    let print = &prints[&design.parts[name].footprint];
    for &side in sides {
        for &turn in turns {
            let l = alone(design, prints, name, turn, side);
            let yards: Vec<&Shape> = yards(&l).into_iter().flatten().collect();
            let layers: BTreeSet<usize> = l.copper.iter().map(|c| c.layer).collect();
            out.through |= !l.holes.is_empty() || yards.len() == 2 || layers.len() > 1;
            out.more = if yards.is_empty() { BARE } else { 0.0 };
            let solid = l.copper.iter().map(|c| &c.shape).chain(l.holes.iter().map(|h| &h.shape));
            let wide = |b: Bounds| [b[0] - out.more, b[1] - out.more, b[2] + out.more, b[3] + out.more];
            let boxes = solid.filter(|s| !s.is_empty()).map(|s| wide(s.bounds()));
            let rect = boxes.chain(yards.iter().map(|y| y.bounds())).reduce(round_two).unwrap_or_default();
            out.area = (rect[2] - rect[0]) * (rect[3] - rect[1]);
            let mut pads: HashMap<String, Point> = HashMap::new();
            for (i, p) in print.pads.iter().enumerate().filter(|(_, p)| !p.number.is_empty()) {
                let id = format!("{name}/{i}");
                let copper = l.copper.iter().find(|c| c.id == id).map(|c| &c.shape);
                if let Some(shape) = copper.or_else(|| l.holes.iter().find(|h| h.id == id).map(|h| &h.shape)) {
                    pads.entry(p.number.clone()).or_insert_with(|| shape.centroid());
                }
            }
            let turn = if turns.len() > 1 { turn } else { 0.0 };
            out.shapes.insert(format!("{turn}/{}", letter(side)), Form { rect, pads });
        }
    }
    out
}

/// The largest rectangle of a part that stays, and what else of it is in the way, about its origin. Where it stays, its
/// true form is known: others may go into a corner its courtyard leaves, or behind it.
fn held(design: &Design, prints: &Footprints, name: &str, spot: &Spot) -> (Bounds, Vec<Keep>) {
    let l = alone(design, prints, name, spot.turn, spot.side);
    let least = design.usual.clearance.max(BARE);
    let mut boxes = vec![];
    for (n, side, yard) in [(0, Side::Front, yards(&l)[0]), (design.layers.len() - 1, Side::Back, yards(&l)[1])] {
        let bare = l.copper.iter().filter(|c| c.layer == n).map(|c| &c.shape).chain(l.holes.iter().map(|h| &h.shape));
        let mut all: Vec<Shape> = yard.into_iter().cloned().collect();
        all.extend(bare.filter(|s| !yard.is_some_and(|y| y.covers(s))).map(|s| s.grown(least)));
        boxes
            .extend(cover(&Shape::union(&all), BAND).into_iter().map(|rect| Keep { rect, sides: letter(side).into() }));
    }
    let area = |k: &Keep| (k.rect[2] - k.rect[0]) * (k.rect[3] - k.rect[1]);
    let own = boxes.iter().enumerate().filter(|(_, k)| k.sides == letter(spot.side));
    match own.max_by(|a, b| area(a.1).total_cmp(&area(b.1)).then(b.0.cmp(&a.0))).map(|(i, _)| i) {
        Some(i) => (boxes.remove(i).rect, boxes),
        None => ([0.0; 4], boxes),
    }
}

/// The sides a part may be on, the front first.
fn sides(design: &Design, name: &str) -> Vec<Side> {
    let part = &design.parts[name];
    let asked = |s: Side| {
        let mut of = design.requirements.iter().filter(|r| r.kind == "side" && r.of.iter().any(|n| n == name));
        of.all(|r| r.to.iter().any(|t| t == s.name()))
    };
    [Side::Front, Side::Back].into_iter().filter(|&s| part.side.is_none_or(|own| own == s) && asked(s)).collect()
}

/// The rectangles a part has to be in to be as near to the board's edge as asked.
fn strips(design: &Design, name: &str, forms: &Forms, [w, h]: [f64; 2]) -> Vec<Vec<Bounds>> {
    let of = design.requirements.iter().filter(|r| r.kind == "edge" && r.of.iter().any(|n| n == name));
    let Some(limit) = of.filter_map(|r| r.limit).reduce(f64::min) else { return vec![] };
    let thin = |f: &Form| (f.rect[2] - f.rect[0]).min(f.rect[3] - f.rect[1]);
    let deep = limit - forms.more + forms.shapes.values().map(thin).fold(f64::INFINITY, f64::min);
    vec![vec![[0.0, 0.0, deep, h], [w - deep, 0.0, w, h], [0.0, 0.0, w, deep], [0.0, h - deep, w, h]]]
}

/// The box round a text with a place of its own. (Letters are at most as wide as two thirds of their height.)
fn text_box(design: &Design, t: &Text, at: Point) -> Bounds {
    let (size, pen) = (t.size.unwrap_or(design.silk.size), t.line.unwrap_or(design.silk.line));
    // a letter is 4 wide and 6 high, 8 with what hangs below the line, and the next one begins at 6
    let unit = size / 6.0;
    let low = if t.text.contains(['g', 'j', 'p', 'q', 'y', ',', ';', 'µ']) { 5.0 } else { 3.0 } * unit;
    let wide = (6.0 * t.text.chars().count() as f64 - 2.0).max(0.0) * unit;
    let x0 = match t.align.as_str() {
        "left" => 0.0,
        "right" => -wide,
        _ => -wide / 2.0,
    };
    let x = if t.side == Side::Back { [-x0 - wide, -x0] } else { [x0, x0 + wide] };
    let corners = [[x[0], -3.0 * unit], [x[1], -3.0 * unit], [x[1], low], [x[0], low]];
    let more = pen / 2.0 + design.silk.gap;
    let corner = |c: Point| {
        let [a, b] = turned(c, t.turn);
        [at[0] + a - more, at[1] + b - more, at[0] + a + more, at[1] + b + more]
    };
    corners.into_iter().map(corner).reduce(round_two).expect("four corners")
}

/// A requirement as far as places alone can meet it: a way through copper is longer than the straight one.
fn apart(r: &Requirement) -> Requirement {
    if r.kind == "path" {
        Requirement { kind: "near".into(), limit: r.limit.map(|l| WAY * l), ..r.clone() }
    } else {
        r.clone()
    }
}

/// The problem, and where its origin is on the board.
pub fn problem(design: &Design, prints: &Footprints, wish: &Wish) -> Result<(Problem, Point), String> {
    let mut stay = wish.held.clone();
    stay.extend(spots_of(design));
    let mut lines = edge_lines(&design.edge);
    for (name, spot) in &stay {
        let mut l = Layout { layers: design.layers.clone(), ..Layout::default() };
        let print = &prints[&design.parts[name].footprint];
        lines.extend(print.place(&mut l, name, spot, |_| String::new(), Margins::default()));
    }
    let board = closed(&lines).ok_or("the board's edge is not closed")?;
    let [x0, y0, x1, y1] = board.bounds();
    let size @ [w, h] = [x1 - x0, y1 - y0];

    let mut out = Problem { edge: design.limits.edge, gap: GAP, back_cost: BACK, spread: true, ..Problem::new(size) };
    out.seed = wish.seed;
    let mut free: Vec<(f64, usize, bool)> = vec![];
    for name in design.parts.keys() {
        if let Some(spot) = stay.get(name) {
            let mut shapes = forms(design, prints, name, &[spot.turn], &[spot.side]).shapes;
            let (rect, more) = held(design, prints, name, spot);
            shapes.values_mut().for_each(|f| f.rect = rect);
            out.keeps.extend(more.into_iter().map(|k| Keep { rect: moved(k.rect, spot.at), ..k }));
            let at = (spot.at[0] - x0, spot.at[1] - y0, 0, spot.side == Side::Back);
            out.parts.push(Part { name: name.clone(), at, fixed: true, shapes, ..Part::default() });
            continue;
        }
        let may = sides(design, name);
        let first = *may.first().ok_or_else(|| format!("{name} may be on neither side"))?;
        let f = forms(design, prints, name, &[0.0, 90.0, 180.0, 270.0], &may);
        free.push((f.area, out.parts.len(), may.len() == 2 && !f.through));
        out.parts.push(Part {
            name: name.clone(),
            at: (0.0, 0.0, 0, first == Side::Back),
            through: f.through,
            inside: strips(design, name, &f, size),
            shapes: f.shapes,
            ..Part::default()
        });
    }
    // the smallest ones go to the back, until the front has room
    let (mut area, room) = (free.iter().map(|f| f.0).sum::<f64>(), FULL * board.area());
    let mut small: Vec<_> = free.iter().filter(|f| f.2).collect();
    small.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    for &&(size, part, _) in &small {
        if !wish.back {
            out.parts[part].shapes.retain(|key, _| key.ends_with('F'));
        } else if area > room {
            out.parts[part].at.3 = true;
            area -= size;
        }
    }
    // a start on a raster: the forces need somewhere to begin, and parts on one spot do not come apart
    let across = ((free.len() as f64 * w / h).sqrt().round_ties_even() as usize).max(1);
    let down = free.len().div_ceil(across).max(1);
    for (k, f) in free.iter().enumerate() {
        let at = &mut out.parts[f.1].at;
        at.0 = w * ((k % across) as f64 + 0.5) / across as f64;
        at.1 = h * ((k / across) as f64 + 0.5) / down as f64;
    }

    let index: BTreeMap<&str, usize> = design.parts.keys().enumerate().map(|(i, n)| (n.as_str(), i)).collect();
    let pin = |pad: &String| {
        let (name, number) = pad.split_once('.')?;
        let i = *index.get(name)?;
        out.parts[i].shapes.values().next()?.pads.contains_key(number).then(|| (i, number.to_string()))
    };
    let poured = |net: &str| {
        let whole = |a: &Vec<Point>| Shape::polygon(a).area() > 0.5 * board.area();
        design.fills.iter().any(|f| f.net == net && f.area.as_ref().is_none_or(whole))
    };
    let short = |net: &String| design.requirements.iter().any(|r| r.kind == "length" && r.of.contains(net));
    for (name, net) in &design.nets {
        let pins: Vec<_> = net.pads.iter().filter_map(pin).collect();
        if pins.len() > 1 && !poured(name) {
            let weight = if short(name) { 3.0 } else { 1.0 } * if pins.len() > RAIL { 0.25 } else { 1.0 };
            out.nets.push(Net { name: name.clone(), pins, weight });
        }
    }
    let on = |pad: &String| design.nets.iter().find(|(_, n)| n.pads.contains(pad)).map(|(n, _)| n.clone());
    for (i, r) in design.requirements.iter().enumerate().filter(|(_, r)| matches!(r.kind.as_str(), "near" | "path")) {
        if let (Some(from), Some(to), Some(limit)) = (pin(&r.of[0]), pin(&r.to[0]), apart(r).limit) {
            let flat = (r.kind == "path" && r.vias == 0).then(|| on(&r.of[0])).flatten().unwrap_or_default();
            let weight = wish.pulls.get(&i).copied().unwrap_or(PULL);
            out.tethers.push(Tether { from, to, weight, limit: Some(0.98 * limit), flat });
        }
    }

    let mut keep = |rect: Bounds, sides: &str| out.keeps.push(Keep { rect, sides: sides.into() });
    cover(&Shape::rect(x0, y0, x1, y1).difference(&board.grown(1e-6)), BAND).into_iter().for_each(|b| keep(b, "FB"));
    let layers = Layout { layers: design.layers.clone(), ..Layout::default() };
    for a in design.areas.iter().filter(|a| a.bans.iter().any(|b| b == "pad")) {
        let on = layers.layers_named(&a.layers);
        let of = |n: usize, side: &'static str| if on.contains(&n) { side } else { "" };
        let sides = format!("{}{}", of(0, "F"), of(design.layers.len() - 1, "B"));
        if !sides.is_empty() {
            cover(&Shape::polygon(&a.area), BAND).into_iter().for_each(|b| keep(b, &sides));
        }
    }
    for t in &design.texts {
        if let Some(at) = t.at {
            keep(text_box(design, t, at), letter(t.side));
        }
    }
    out.keeps.iter_mut().for_each(|k| k.rect = moved(k.rect, [-x0, -y0]));
    if !out.tethers.is_empty() {
        out.moves = out.moves * 5 / 2;
        out.warm = WARM;
    }
    Ok((out, [x0, y0]))
}

/// One placement. A requirement that is not met pulls three times as hard in the next go.
fn attempt(design: &Design, prints: &Footprints, held: &Spots, seed: u64, back: bool) -> Result<Placed, String> {
    let all = design.requirements.iter().enumerate();
    let asked = all.filter(|(_, r)| ["near", "path", "side", "edge"].contains(&r.kind.as_str()));
    let (index, asked): (Vec<usize>, Vec<Requirement>) = asked.map(|(i, r)| (i, apart(r))).unzip();
    let mut wish = Wish { held: held.clone(), seed, back, ..Wish::default() };
    let mut best: Option<Placed> = None;
    for go in 0..4 {
        let (problem, [x0, y0]) = problem(design, prints, &wish)?;
        let answer = solve(&problem, &mut |_| {})?;
        let round = |v: f64| (v * 1e4).round() / 1e4;
        let mut spots = held.clone();
        for (name, x, y, turn, behind) in &answer.parts {
            let side = if *behind { Side::Back } else { Side::Front };
            spots.insert(name.clone(), Spot { at: [round(x + x0), round(y + y0)], turn: f64::from(*turn), side });
        }
        spots.extend(spots_of(design));
        let layout = draw(design, prints, &Routed { spots: spots.clone(), ..Routed::new(&design.name) })
            .map_err(|w| w.join("\n"))?;
        // (what lies between parts that stay is not its fault)
        let moved: BTreeSet<&str> = answer.parts.iter().map(|p| p.0.as_str()).collect();
        let found = check(&layout).findings;
        let own = found.iter().filter(|f| !["open", "loose"].contains(&f.kind.as_str()));
        let wrong = own.filter(|f| f.items.iter().any(|i| moved.contains(stub(i, '/')))).count();
        let answers = answers(&layout, &asked);
        let of = answers.iter().zip(&index).filter(|(a, _)| a.state != State::Met && a.requirement.kind == "near");
        let far: Vec<usize> = of.map(|(_, i)| *i).collect();
        let unmet = answers.into_iter().filter(|a| a.state != State::Met).collect();
        let new = Placed { spots, wrong, unmet, cost: answer.after.total(), seed };
        if best.as_ref().is_none_or(|b| new.rank() < b.rank()) {
            best = Some(new);
        }
        if far.is_empty() || go > 0 && wrong > 0 {
            break;
        }
        for i in far {
            *wish.pulls.entry(i).or_insert(PULL) *= 3.0;
        }
    }
    Ok(best.expect("at least one go"))
}

/// Several placements, each from another of the seeds, the best first. Parts whose side is left open are put on the
/// front as long as they have room there: a second side to solder costs more than a short track saves.
pub fn place(
    design: &Design,
    prints: &Footprints,
    held: &Spots,
    seeds: impl IntoIterator<Item = u64>,
) -> Result<Vec<Placed>, String> {
    let seeds: Vec<u64> = seeds.into_iter().collect();
    let all_of = |back: bool| -> Result<Vec<Placed>, String> {
        side_by_side(&seeds, |&s| attempt(design, prints, held, s, back)).into_iter().collect()
    };
    let sorted = |mut all: Vec<Placed>| {
        all.sort_by(|a, b| a.rank().partial_cmp(&b.rank()).expect("costs are numbers"));
        all
    };
    let mut found = sorted(all_of(false)?);
    let either = |(name, part): (&String, &gruenspan::design::Component)| {
        part.fixed.is_none() && !held.contains_key(name) && sides(design, name).len() == 2
    };
    if found.first().is_some_and(|p| p.wrong > 0) && design.parts.iter().any(either) {
        found.extend(all_of(true)?);
        found = sorted(found);
    }
    Ok(found)
}
