//! What must be true of a board, and whether it is.
//!
//! [`judge`] holds a finished layout against the requirements of its design, against its nets and parts, and against
//! the ordinary rules. A requirement is met, failed or not checked, and one that is not checked never counts as met.
use crate::check::{Finding, Report, SLACK, check, spot, walls};
use crate::layout::{Copper, CopperKind, Layout, PartArea, Rules};
use crate::shape::{Gap, Point, Shape, dist};
use crate::way::{Barrel, way};
use gruenspan::design::{Design, Requirement, Side};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum State {
    #[serde(rename = "met")]
    Met,
    #[serde(rename = "failed")]
    Failed,
    #[serde(rename = "not checked")]
    NotChecked,
}

impl fmt::Display for State {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(match self {
            State::Met => "met",
            State::Failed => "failed",
            State::NotChecked => "not checked",
        })
    }
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Answer {
    pub requirement: Requirement,
    pub state: State,
    /// As measured, in mm.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub at: Option<Point>,
    /// What was seen, or why it was not checked.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub text: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Outcome {
    /// Something is wrong.
    Failed,
    /// Nothing is, but something was not checked or could not be read.
    Open,
    /// Every requirement is met and nothing else was found.
    Passed,
}

#[derive(Clone, Debug, Serialize)]
pub struct Verdict {
    pub state: Outcome,
    /// One for each requirement.
    pub answers: Vec<Answer>,
    /// Where the layout has not the parts, nets and rules of the design.
    pub differences: Vec<Finding>,
    /// The ordinary rules.
    pub report: Report,
}

/// A number as short as it can be said.
pub(crate) fn short(v: f64) -> String {
    let v = (v * 1e6).round() / 1e6;
    format!("{}", v + 0.0)
}

/// A requirement in words.
pub fn words(r: &Requirement) -> String {
    let (a, b) = (r.of.join(", "), r.to.join(", "));
    let n = r.limit.map_or("?".into(), |v| format!("{} mm", short(v)));
    match r.kind.as_str() {
        "near" => format!("{a} within {n} of {b}"),
        "length" => format!("{a} no longer than {n}"),
        "path" if r.vias > 0 => format!("copper from {a} to {b} no longer than {n}, with {} vias at most", r.vias),
        "path" => format!("copper from {a} to {b} no longer than {n}, with no via"),
        "past" => {
            let (from, to) = r.to.split_first().map_or(("?", "?".into()), |(f, t)| (f.as_str(), t.join(", ")));
            format!("copper from {from} to {to} past {a}, with a stub of {n} at most")
        }
        "clear" => {
            let nets = if b.is_empty() { "their nets" } else { &b };
            format!("nothing but {nets} round {a} on {}", r.layers.join(", "))
        }
        "width" => format!("{a} at least {n} wide"),
        "gap" => format!("{a} at least {n} from {b}"),
        "side" => format!("{a} on the {b}"),
        "edge" => format!("{a} within {n} of the edge"),
        _ => r.text.clone(),
    }
}

impl fmt::Display for Answer {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}: {}", self.state, words(&self.requirement))?;
        if !self.text.is_empty() {
            write!(f, ": {}", self.text)?;
        }
        write!(f, " ({})", self.requirement.why)
    }
}

impl fmt::Display for Verdict {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let of = |s: State| self.answers.iter().filter(move |a| a.state == s);
        let state = match self.state {
            Outcome::Failed => "failed",
            Outcome::Open => "open",
            Outcome::Passed => "passed",
        };
        writeln!(
            f,
            "{state}: {} requirements met, {} failed, {} not checked; {} differences from the design; {} other findings",
            of(State::Met).count(),
            of(State::Failed).count(),
            of(State::NotChecked).count(),
            self.differences.len(),
            self.report.findings.len()
        )?;
        for a in of(State::Failed).chain(of(State::NotChecked)).chain(of(State::Met)) {
            writeln!(f, "{a}")?;
        }
        for x in self.differences.iter().chain(&self.report.findings) {
            let on = if x.layer.is_empty() { String::new() } else { format!(" on {}", x.layer) };
            writeln!(f, "{}: {} at {}, {}{on}", x.kind, x.text, x.at[0], x.at[1])?;
        }
        for u in &self.report.unread {
            writeln!(f, "could not be read: {u}")?;
        }
        writeln!(f, "never looked at: {}", self.report.unchecked.join(", "))
    }
}

// ---- measuring
/// What a measurement says: held or not, by which value, where, and in which words.
struct Seen {
    state: State,
    value: Option<f64>,
    at: Option<Point>,
    text: String,
}

fn seen(met: bool, value: f64, at: Option<Point>, text: String) -> Seen {
    let state = if met { State::Met } else { State::Failed };
    Seen { state, value: value.is_finite().then_some(value), at: at.map(spot), text }
}

fn fails(at: Option<Point>, text: String) -> Seen {
    seen(false, f64::NAN, at, text)
}

/// The reason why there is nothing to measure.
type Unmeasured = String;

struct Board<'a> {
    layout: &'a Layout,
    /// The copper of each pad.
    pads: HashMap<&'a str, Vec<&'a Copper>>,
    nets: HashMap<&'a str, Vec<&'a Copper>>,
    parts: HashMap<&'a str, &'a PartArea>,
    walls: Vec<Copper>,
}

impl<'a> Board<'a> {
    fn new(layout: &'a Layout) -> Self {
        let (mut pads, mut nets): (HashMap<_, Vec<_>>, HashMap<_, Vec<_>>) = Default::default();
        for c in &layout.copper {
            if c.kind == CopperKind::Pad {
                pads.entry(c.name.as_str()).or_default().push(c);
            }
            if !c.net.is_empty() {
                nets.entry(c.net.as_str()).or_default().push(c);
            }
        }
        let parts = layout.parts.iter().map(|p| (p.name.as_str(), p)).collect();
        Board { layout, pads, nets, parts, walls: walls(layout) }
    }

    fn pad(&self, name: &str) -> Result<&[&'a Copper], Unmeasured> {
        self.pads.get(name).map(Vec::as_slice).ok_or_else(|| format!("the board has no pad {name}"))
    }

    fn part(&self, name: &str) -> Result<&'a PartArea, Unmeasured> {
        self.parts.get(name).copied().ok_or_else(|| format!("the board has no part {name}"))
    }

    /// All copper on a layer, that in the walls of holes too.
    fn on(&self, layer: usize) -> impl Iterator<Item = &Copper> {
        self.layout.copper.iter().chain(&self.walls).filter(move |c| c.layer == layer)
    }

    fn tracks(&self, net: &str) -> Vec<&'a Copper> {
        self.nets.get(net).into_iter().flatten().copied().filter(|c| c.kind == CopperKind::Track).collect()
    }

    fn has_pour(&self, net: &str) -> bool {
        self.nets.get(net).into_iter().flatten().any(|c| c.kind == CopperKind::Pour)
    }

    /// The courtyard of a part, or its pads where it has none.
    fn shape(&self, name: &str) -> Shape {
        let part = self.parts[name];
        let yards: Vec<&Shape> = part.front.iter().chain(&part.back).collect();
        if !yards.is_empty() {
            return Shape::union(yards);
        }
        let own = |c: &&Copper| c.kind == CopperKind::Pad && c.part == name;
        Shape::union(self.layout.copper.iter().filter(own).map(|c| &c.shape))
    }

    fn near(&self, r: &Requirement, limit: f64) -> Result<Seen, Unmeasured> {
        let middles = |pads: &[&Copper]| {
            let mut by: BTreeMap<String, Vec<Shape>> = BTreeMap::new();
            for c in pads {
                by.entry(c.id.clone()).or_default().push(c.shape.clone());
            }
            by.values().map(|all| Shape::union(all).centroid()).collect::<Vec<_>>()
        };
        let (a, b) = (middles(self.pad(&r.of[0])?), middles(self.pad(&r.to[0])?));
        let all = a.iter().flat_map(|&p| b.iter().map(move |&q| (dist(p, q), p)));
        let (d, p) = all.min_by(|x, y| x.0.total_cmp(&y.0)).ok_or("the pads have no copper")?;
        Ok(seen(d <= limit + 1e-9, d, Some(p), format!("{d:.2} mm")))
    }

    fn path(&self, r: &Requirement, limit: f64) -> Result<Seen, Unmeasured> {
        let (a, b) = (self.pad(&r.of[0])?, self.pad(&r.to[0])?);
        let net = a[0].net.as_str();
        if net != b[0].net || net.is_empty() {
            return Ok(fails(None, format!("{} and {} are not on one net", r.of[0], r.to[0])));
        }
        let mut layers: HashMap<usize, Vec<&Shape>> = HashMap::new();
        for c in &self.nets[net] {
            layers.entry(c.layer).or_default().push(&c.shape);
        }
        let copper: HashMap<usize, Shape> = layers.into_iter().map(|(n, all)| (n, Shape::union(all))).collect();
        let own = self.layout.holes.iter().filter(|h| h.net == net && h.plated);
        let barrels: Vec<Barrel> =
            own.map(|h| Barrel { at: h.shape.centroid(), layers: h.layers.clone(), via: h.via }).collect();
        let ends = |pads: &[&Copper]| pads.iter().map(|c| (c.layer, middle(&c.shape))).collect::<Vec<_>>();
        let (a, b) = (ends(a), ends(b));
        // first as asked; if there is no such way, any way at all, for the report
        let far = 3.0 * limit + 10.0;
        let found =
            way(&copper, &barrels, &a, &b, limit * 1.02, r.vias).or_else(|| way(&copper, &barrels, &a, &b, far, 6));
        Ok(match found {
            None => fails(Some(a[0].1), format!("no way within {} mm", short(far))),
            Some(w) => {
                let vias = if w.vias > 0 { format!(" and {} vias", w.vias) } else { String::new() };
                let met = w.mm <= limit + 0.005 && w.vias <= r.vias;
                seen(met, w.mm, Some(a[0].1), format!("{:.2} mm{vias}", w.mm))
            }
        })
    }

    /// Which pads of a net hang together, by its exact shapes, once `gone` is cut out: a number for each pad's piece.
    fn hang(&self, net: &str, gone: &HashMap<usize, Shape>, pads: &[&[&Copper]]) -> Vec<BTreeSet<usize>> {
        let mut layers: BTreeMap<usize, Vec<&Shape>> = BTreeMap::new();
        for c in &self.nets[net] {
            layers.entry(c.layer).or_default().push(&c.shape);
        }
        let mut pieces: Vec<(usize, Shape)> = vec![];
        for (n, all) in layers {
            let whole = Shape::union(all);
            let left = gone.get(&n).map_or(whole.clone(), |g| whole.difference(g));
            pieces.extend(left.pieces().into_iter().map(|p| (n, p)));
        }
        let mut one: Vec<usize> = (0..pieces.len()).collect();
        for h in self.layout.holes.iter().filter(|h| h.net == net && h.plated) {
            let wall = h.shape.grown(0.001);
            if gone.values().any(|g| g.overlaps(&h.shape, SLACK)) {
                continue;
            }
            let on = |i: &usize| h.layers.contains(&pieces[*i].0) && pieces[*i].1.touches(&wall);
            let of: BTreeSet<usize> = (0..pieces.len()).filter(on).map(|i| one[i]).collect();
            if let Some(&first) = of.first() {
                one.iter_mut().filter(|o| of.contains(o)).for_each(|o| *o = first);
            }
        }
        let of = |pad: &&[&Copper]| {
            let at = |i: &usize| pad.iter().any(|c| c.layer == pieces[*i].0 && c.shape.overlaps(&pieces[*i].1, SLACK));
            (0..pieces.len()).filter(at).map(|i| one[i]).collect()
        };
        pads.iter().map(of).collect()
    }

    fn past(&self, r: &Requirement, limit: f64) -> Result<Seen, Unmeasured> {
        if r.to.len() < 2 {
            return Err("it does not say from where to where".into());
        }
        let all: Vec<&String> = r.of.iter().take(1).chain(&r.to).collect();
        let pads = all.iter().map(|n| self.pad(n)).collect::<Result<Vec<_>, _>>()?;
        let net = pads[0][0].net.as_str();
        if net.is_empty() || pads.iter().any(|p| p[0].net != net) {
            return Ok(fails(None, "these pads are not on one net".into()));
        }
        let whole = self.hang(net, &HashMap::new(), &pads);
        if let Some(i) = (1..all.len()).find(|&i| whole[i].is_disjoint(&whole[0])) {
            return Ok(fails(None, format!("{} and {} are not joined", all[0], all[i])));
        }
        // the guard's pad goes, and what of the net hangs on it within the length of the stub
        let mut gone = HashMap::new();
        for pad in pads[0] {
            let own = Shape::union(self.nets[net].iter().filter(|c| c.layer == pad.layer).map(|c| &c.shape));
            let round = own.intersection(&pad.shape.grown(limit)).pieces();
            let cut = Shape::union(round.iter().filter(|p| p.touches(&pad.shape))).grown(0.001);
            let before = gone.remove(&pad.layer).unwrap_or_else(|| Shape::union([]));
            gone.insert(pad.layer, Shape::union([&before, &cut]));
        }
        let left = self.hang(net, &gone, &pads[1..]);
        let round = (1..left.len()).find(|&i| !left[0].is_disjoint(&left[i]));
        Ok(round.map_or(seen(true, f64::NAN, None, String::new()), |i| {
            let text = format!("there is a way to {} that does not touch {}", r.to[i], r.of[0]);
            fails(Some(middle(&pads[0][0].shape)), text)
        }))
    }

    fn clear(&self, r: &Requirement) -> Result<Seen, Unmeasured> {
        let gone: Vec<&str> = r.of.iter().map(String::as_str).filter(|n| !self.pads.contains_key(n)).collect();
        if !gone.is_empty() {
            return Err(format!("the board has no pad {}", gone.join(", ")));
        }
        let pads: Vec<&Copper> = r.of.iter().flat_map(|n| self.pads[n.as_str()].iter().copied()).collect();
        let area = Shape::union(pads.iter().map(|c| &c.shape)).hull().grown(r.limit.unwrap_or(0.0));
        let own: BTreeSet<&str> = pads.iter().map(|c| c.part.as_str()).collect();
        for n in self.layout.layers_named(&r.layers) {
            for c in self.on(n).filter(|c| !r.to.contains(&c.net) && !own.contains(c.part.as_str())) {
                let both = c.shape.intersection(&area);
                if both.area() > SLACK {
                    let text = format!("{} [{}] on {}", c.name, c.net, self.layout.layers[n]);
                    return Ok(fails(Some(both.inner_point()), text));
                }
            }
        }
        Ok(seen(true, f64::NAN, None, String::new()))
    }

    fn length(&self, r: &Requirement, limit: f64) -> Result<Seen, Unmeasured> {
        let mut worst = (-1.0, [0.0; 2], String::new());
        for net in &r.of {
            let tracks = self.tracks(net);
            if self.has_pour(net) {
                return Err(format!("{net} is joined by a pour"));
            } else if tracks.is_empty() {
                return Err(format!("{net} has no tracks"));
            }
            let total: f64 = tracks.iter().flat_map(|t| t.path.windows(2)).map(|w| dist(w[0], w[1])).sum();
            let vias = self.nets[net.as_str()].iter().filter(|c| c.kind == CopperKind::Via);
            let vias = vias.map(|c| c.id.as_str()).collect::<BTreeSet<_>>().len();
            let vias = if vias > 0 { format!(" and {vias} vias") } else { String::new() };
            if total > worst.0 {
                worst = (total, tracks[0].shape.inner_point(), format!("{net} has {total:.2} mm{vias}"));
            }
        }
        Ok(seen(worst.0 <= limit + 1e-9, worst.0, Some(worst.1), worst.2))
    }

    fn width(&self, r: &Requirement, limit: f64) -> Result<Seen, Unmeasured> {
        let mut least = (f64::INFINITY, [0.0; 2], String::new());
        for net in &r.of {
            let tracks = self.tracks(net);
            if tracks.is_empty() {
                let pour = if self.has_pour(net) { "is joined by a pour" } else { "has no tracks" };
                return Err(format!("{net} {pour}"));
            }
            for t in tracks {
                let wide = t.width.unwrap_or(0.0);
                if wide < least.0 {
                    let text = format!("{net} is {wide:.3} mm wide on {}", self.layout.layers[t.layer]);
                    least = (wide, t.shape.inner_point(), text);
                }
            }
        }
        Ok(seen(least.0 >= limit - 1e-6, least.0, Some(least.1), least.2))
    }

    fn gap(&self, r: &Requirement, limit: f64) -> Result<Seen, Unmeasured> {
        if let Some(net) = r.of.iter().chain(&r.to).find(|n| !self.nets.contains_key(n.as_str())) {
            return Err(format!("the board has no copper of {net}"));
        }
        let mut best: Option<(Gap, String)> = None;
        for (n, layer) in self.layout.layers.iter().enumerate() {
            let of = |nets: &[String]| self.on(n).filter(|c| nets.contains(&c.net)).collect::<Vec<_>>();
            let (a, b) = (of(&r.of), of(&r.to));
            for x in &a {
                for y in &b {
                    let far = best.as_ref().map_or(f64::INFINITY, |b| b.0.mm);
                    if let Some(g) = x.shape.gap(&y.shape, far) {
                        let (p, q) = (x.say(), y.say());
                        best = Some((g, format!("{:.3} mm between {p} and {q} on {layer}", g.mm)));
                    }
                }
            }
        }
        Ok(match best {
            None => seen(true, f64::NAN, None, "on no layer in common".into()),
            Some((g, text)) => seen(g.mm >= limit - SLACK, g.mm, Some(g.from), text),
        })
    }

    fn side(&self, r: &Requirement) -> Result<Seen, Unmeasured> {
        for name in &r.of {
            let p = self.part(name)?;
            let mut there: BTreeSet<&str> =
                [Side::Front, Side::Back].into_iter().filter(|s| p.on(*s).is_some()).map(Side::name).collect();
            if there.len() != 1 {
                // no courtyard, or one on each side: by the pads that are on one side only
                let on: Vec<_> =
                    self.layout.copper.iter().filter(|c| c.kind == CopperKind::Pad && c.part == *name).collect();
                let deep = |c: &&&Copper| on.iter().any(|d| d.id == c.id && d.layer != c.layer);
                let flat = on.iter().filter(|c| !deep(c));
                there = flat.map(|c| if c.layer == 0 { "front" } else { "back" }).collect();
            }
            let Some(side) = there.first().filter(|_| there.len() == 1) else {
                return Err(format!("cannot tell on which side {name} is"));
            };
            if r.to != [*side] {
                return Ok(fails(Some(self.shape(name).centroid()), format!("{name} is on the {side}")));
            }
        }
        Ok(seen(true, f64::NAN, None, String::new()))
    }

    fn edge(&self, r: &Requirement, limit: f64) -> Result<Seen, Unmeasured> {
        let board = self.layout.outline.as_ref().ok_or("the board's outline is not closed")?;
        let mut worst = (-1.0, [0.0; 2], String::new());
        for name in &r.of {
            self.part(name)?;
            let shape = self.shape(name);
            let gap = shape.edges().nearest(board.edges(), f64::INFINITY);
            let d = gap.ok_or_else(|| format!("{name} has neither courtyard nor pads"))?.mm;
            if d > worst.0 {
                worst = (d, shape.centroid(), format!("{name} is {d:.2} mm from the edge"));
            }
        }
        Ok(seen(worst.0 <= limit + 1e-9, worst.0, Some(worst.1), worst.2))
    }

    fn answer(&self, r: &Requirement) -> Result<Seen, Unmeasured> {
        let limit = || r.limit.ok_or_else(|| "it has no limit".to_string());
        if r.kind != "other" && r.of.is_empty()
            || matches!(r.kind.as_str(), "near" | "path" | "past" | "gap") && r.to.is_empty()
        {
            return Err("it does not say between what".into());
        }
        match r.kind.as_str() {
            "near" => self.near(r, limit()?),
            "path" => self.path(r, limit()?),
            "past" => self.past(r, limit()?),
            "clear" => self.clear(r),
            "length" => self.length(r, limit()?),
            "width" => self.width(r, limit()?),
            "gap" => self.gap(r, limit()?),
            "side" => self.side(r),
            "edge" => self.edge(r, limit()?),
            "other" => Err("for a person to look at".into()),
            kind => Err(format!("nobody knows how to check {kind}")),
        }
    }
}

/// The middle of a shape, or if that is outside a point inside.
fn middle(shape: &Shape) -> Point {
    let p = shape.centroid();
    if shape.contains(p) { p } else { shape.inner_point() }
}

/// An answer for each requirement.
pub fn answers(layout: &Layout, requirements: &[Requirement]) -> Vec<Answer> {
    let b = Board::new(layout);
    let one = |r: &Requirement| {
        let s = b.answer(r).unwrap_or_else(|why| Seen { state: State::NotChecked, value: None, at: None, text: why });
        Answer { requirement: r.clone(), state: s.state, value: s.value, at: s.at, text: s.text }
    };
    // each on its own, four at a time: a way through a large pour takes a while
    let next = std::sync::atomic::AtomicUsize::new(0);
    let mut out: Vec<(usize, Answer)> = std::thread::scope(|s| {
        let work = || {
            let mut done = vec![];
            loop {
                let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                match requirements.get(i) {
                    Some(r) => done.push((i, one(r))),
                    None => return done,
                }
            }
        };
        let runs: Vec<_> = (0..4).map(|_| s.spawn(work)).collect();
        runs.into_iter().flat_map(|r| r.join().expect("a measurement that does not panic")).collect()
    });
    out.sort_by_key(|a| a.0);
    out.into_iter().map(|a| a.1).collect()
}

/// Where a layout has not the parts and nets of a design, or milder rules, as findings of kind "design".
pub fn differences(layout: &Layout, design: &Design, rules: &Rules) -> Vec<Finding> {
    let mut found = vec![];
    let mut say = |text: String, shape: Option<&Shape>| {
        found.push(Finding::new("design", text, shape.map_or([0.0; 2], Shape::inner_point)));
    };
    let want: BTreeMap<&str, &str> =
        design.nets.iter().flat_map(|(n, net)| net.pads.iter().map(move |p| (p.as_str(), n.as_str()))).collect();
    let mut has: BTreeMap<&str, usize> = BTreeMap::new();
    for p in layout.parts.iter().filter(|p| !p.name.is_empty()) {
        *has.entry(&p.name).or_default() += 1;
    }
    for name in design.parts.keys().filter(|n| !has.contains_key(n.as_str())) {
        say(format!("the board has no {name}"), None);
    }
    for (name, times) in &has {
        if !design.parts.contains_key(*name) {
            say(format!("{name} is on the board but not in the design"), None);
        } else if *times > 1 {
            say(format!("{name} is on the board {times} times"), None);
        }
    }
    let mut pads: Vec<&Copper> = vec![];
    let (mut there, mut foreign) = (BTreeSet::new(), BTreeMap::new());
    let mut members: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    for c in &layout.copper {
        if c.kind == CopperKind::Pad {
            if there.insert((c.name.as_str(), c.net.as_str())) {
                pads.push(c);
                members.entry(&c.net).or_default().insert(&c.name);
            }
        } else if !c.net.is_empty() && !design.nets.contains_key(&c.net) {
            foreign.entry(c.net.as_str()).or_insert(c);
        }
    }
    // a net of one pad that the design does not have is none
    let alone = |net: &str| members.get(net).is_some_and(|m| m.len() == 1) && !design.nets.contains_key(net);
    let or_none = |net: &str| if net.is_empty() { "no net".to_string() } else { net.to_string() };
    for c in pads {
        let net = if alone(&c.net) { "" } else { &c.net };
        let asked = want.get(c.name.as_str()).copied().unwrap_or("");
        if net != asked && design.parts.contains_key(&c.part) {
            let text = format!("{} is on {}, the design has it on {}", c.name, or_none(net), or_none(asked));
            say(text, Some(&c.shape));
        }
    }
    for (pad, net) in &want {
        let part = pad.split_once('.').map_or(*pad, |p| p.0);
        if has.contains_key(part) && !there.iter().any(|t| t.0 == *pad) {
            say(format!("{pad} has no copper on the board, the design has it on {net}"), None);
        }
    }
    for (net, c) in foreign.iter().filter(|(net, _)| !alone(net)) {
        say(format!("{} on {net}, a net the design does not have", c.name), Some(&c.shape));
    }
    let (on, of) = (&layout.rules, rules);
    let mut pairs = vec![
        ("clearance".to_string(), on.clearance, of.clearance),
        ("track".into(), on.track, of.track),
        ("via".into(), on.via, of.via),
        ("ring".into(), on.ring, of.ring),
        ("drill".into(), on.drill, of.drill),
        ("edge".into(), on.edge, of.edge),
        ("hole".into(), on.hole, of.hole),
        ("hole_to_hole".into(), on.hole_to_hole, of.hole_to_hole),
        ("default".into(), on.default, of.default),
    ];
    pairs.extend(design.nets.keys().map(|n| (format!("clearance of {n}"), on.of(n), of.of(n))));
    for (a, b, gap) in &on.pairs {
        let asked = of.pair(a, b).unwrap_or(of.of(a).max(of.of(b)));
        pairs.push((format!("gap of the pair {a} and {b}"), *gap, asked));
    }
    pairs.extend(of.apart.iter().map(|(a, b, gap)| (format!("gap between {a} and {b}"), on.apart(a, b), *gap)));
    for (what, there, asked) in pairs {
        if there < asked - 1e-9 {
            say(
                format!("the rule {what} is {} on the board, the design asks for {}", short(there), short(asked)),
                None,
            );
        }
    }
    found
}

/// The one verdict on a finished board. Without a design it is held against the ordinary rules only.
pub fn judge(layout: &Layout, design: Option<&Design>) -> Verdict {
    let differences = design.map_or(vec![], |d| differences(layout, d, &Rules::of_design(d)));
    let answers = design.map_or(vec![], |d| answers(layout, &d.requirements));
    let report = check(layout);
    let failed = answers.iter().any(|a| a.state == State::Failed);
    let state = if !differences.is_empty() || !report.findings.is_empty() || failed {
        Outcome::Failed
    } else if !report.unread.is_empty() || answers.iter().any(|a| a.state != State::Met) {
        Outcome::Open
    } else {
        Outcome::Passed
    };
    Verdict { state, answers, differences, report }
}

impl Rules {
    /// As a design has them.
    pub fn of_design(d: &Design) -> Rules {
        let mut apart: BTreeMap<(String, String), f64> = BTreeMap::new();
        for r in d.requirements.iter().filter(|r| r.kind == "gap") {
            for (a, b) in r.of.iter().flat_map(|a| r.to.iter().map(move |b| (a, b))).filter(|(a, b)| a != b) {
                let pair = (a.min(b).clone(), a.max(b).clone());
                let gap = apart.entry(pair).or_default();
                *gap = gap.max(r.limit.unwrap_or(0.0));
            }
        }
        let l = &d.limits;
        Rules {
            clearance: l.clearance,
            track: l.track,
            via: l.via,
            ring: l.ring,
            drill: l.drill,
            edge: l.edge,
            hole: l.hole,
            hole_to_hole: l.hole_to_hole,
            default: d.usual.clearance,
            nets: d.nets.iter().filter_map(|(n, net)| Some((n.clone(), net.clearance?))).collect(),
            pairs: d.pairs.iter().map(|p| (p.nets.0.clone(), p.nets.1.clone(), p.gap)).collect(),
            apart: apart.into_iter().filter(|a| a.1 > 0.0).map(|((a, b), gap)| (a, b, gap)).collect(),
        }
    }
}
