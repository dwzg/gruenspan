//! From a design and what placer and router made of it to the board as geometry.
use crate::footprint::{Footprint, Margins, surround};
use crate::layout::{CopperKind, Keepout, Layout, Pour, Rules};
use crate::pour::filled;
use crate::shape::{Point, Shape, arc, closed};
use crate::silk::{print, unknown};
use gruenspan::design::{Design, Edge, Requirement, Side, Spot};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::io::Write;
use std::path::Path;

pub const FORMAT: u32 = 1;
/// Pins a symbol says are joined to nothing.
const IDLE: [&str; 2] = ["no_connect", "free"];

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Track {
    pub net: String,
    /// Of copper, by name.
    pub layer: String,
    pub width: f64,
    pub path: Vec<Point>,
}

fn is_false(v: &bool) -> bool {
    !v
}

/// A via through all layers, covered by the solder mask.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Via {
    pub net: String,
    pub at: Point,
    /// Diameter of its copper.
    pub size: f64,
    /// Diameter of its hole.
    pub drill: f64,
    /// Set only to join fills, after everything else, and set anew each time.
    #[serde(default, skip_serializing_if = "is_false")]
    pub stitch: bool,
}

/// What placer and router made of a design: `layout.json`, kept beside `design.json` like a lock file. Fills are not
/// in it, as they follow from the rest.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Routed {
    pub format: u32,
    pub name: String,
    /// Of the parts that are not fixed, or of all.
    #[serde(default)]
    pub spots: BTreeMap<String, Spot>,
    #[serde(default)]
    pub tracks: Vec<Track>,
    #[serde(default)]
    pub vias: Vec<Via>,
}

impl Routed {
    pub fn new(name: &str) -> Routed {
        Routed { format: FORMAT, name: name.into(), spots: BTreeMap::new(), tracks: vec![], vias: vec![] }
    }

    pub fn from_json(text: &str) -> Result<Routed, String> {
        let out: Routed = serde_json::from_str(text).map_err(|e| e.to_string())?;
        if out.format == FORMAT { Ok(out) } else { Err(format!("not a layout of format {FORMAT}")) }
    }

    /// As JSON, one line for each part, track and via, in an order that does not depend on how they were found: a small
    /// change shows as a small difference.
    pub fn to_json(&self) -> String {
        #[derive(Serialize)]
        struct Place {
            at: Point,
            #[serde(skip_serializing_if = "Option::is_none")]
            turn: Option<f64>,
            #[serde(skip_serializing_if = "Option::is_none")]
            side: Option<Side>,
        }
        let spots = self.spots.iter().map(|(name, s)| {
            let turn = Some(fine(s.turn)).filter(|t| *t != 0.0);
            let place = Place { at: s.at.map(fine), turn, side: Some(s.side).filter(|s| *s == Side::Back) };
            format!("  {}: {}", line(name), line(&place))
        });
        let tracks = self.tracks.iter().map(|t| {
            let path = t.path.iter().map(|p| p.map(fine)).collect();
            format!("  {}", line(&Track { width: fine(t.width), path, ..t.clone() }))
        });
        let vias = self.vias.iter().map(|v| {
            let v = Via { at: v.at.map(fine), size: fine(v.size), drill: fine(v.drill), ..v.clone() };
            format!("  {}", line(&v))
        });
        let rows = |all: Vec<String>| if all.is_empty() { String::new() } else { format!("\n{}\n ", all.join(",\n")) };
        let sorted = |all: &mut dyn Iterator<Item = String>| {
            let mut all: Vec<String> = all.collect();
            all.sort();
            rows(all)
        };
        format!(
            "{{\n \"format\": {FORMAT},\n \"name\": {},\n \"spots\": {{{}}},\n \"tracks\": [{}],\n \"vias\": [{}]\n}}\n",
            line(&self.name),
            rows(spots.collect()),
            sorted(&mut { tracks }),
            sorted(&mut { vias }),
        )
    }
}

fn fine(v: f64) -> f64 {
    (v * 1e9).round() / 1e9 + 0.0
}

/// JSON on one line, with a space after commas and colons.
fn line(v: &impl Serialize) -> String {
    struct Airy;
    impl serde_json::ser::Formatter for Airy {
        fn begin_array_value<W: ?Sized + Write>(&mut self, w: &mut W, first: bool) -> std::io::Result<()> {
            w.write_all(if first { b"" } else { b", " })
        }
        fn begin_object_key<W: ?Sized + Write>(&mut self, w: &mut W, first: bool) -> std::io::Result<()> {
            w.write_all(if first { b"" } else { b", " })
        }
        fn begin_object_value<W: ?Sized + Write>(&mut self, w: &mut W) -> std::io::Result<()> {
            w.write_all(b": ")
        }
    }
    let mut out = vec![];
    v.serialize(&mut serde_json::Serializer::with_formatter(&mut out, Airy)).expect("texts and numbers");
    String::from_utf8(out).expect("JSON is text")
}

/// The lines of the board's edge.
pub fn edge_lines(edge: &Edge) -> Vec<Vec<Point>> {
    let mut out = edge.lines.clone();
    if let Some([w, h]) = edge.size {
        let r = edge.radius.min(w / 2.0).min(h / 2.0);
        let mut path = vec![[0.0, 0.0], [w, 0.0], [w, h], [0.0, h]];
        if r > 0.0 {
            let k = r * (1.0 - 0.5f64.sqrt());
            path = [
                arc([0.0, r], [k, k], [r, 0.0]),
                arc([w - r, 0.0], [w - k, k], [w, r]),
                arc([w, h - r], [w - k, h - k], [w - r, h]),
                arc([r, h], [k, h - k], [0.0, h - r]),
            ]
            .concat();
        }
        path.push(path[0]);
        out.insert(0, path);
    }
    out
}

/// The footprints of a design by name, and what is wrong with those that are missing.
pub type Footprints = BTreeMap<String, Footprint>;

pub fn footprints(design: &Design, folder: &Path) -> (Footprints, Vec<String>) {
    let (mut out, mut wrong) = (BTreeMap::new(), vec![]);
    for name in design.parts.values().map(|p| &p.footprint).collect::<BTreeSet<_>>() {
        match Footprint::load(folder, name) {
            Ok(f) => _ = out.insert(name.clone(), f),
            Err(e) => wrong.push(format!("footprint {name}: {e}")),
        }
    }
    (out, wrong)
}

/// The board with its parts at their places, joined by tracks and vias. The parts that are fixed need no spot. Its fills
/// are asked for in [`Layout::pours`]; [`crate::pour::filled`] makes them.
pub fn draw(design: &Design, prints: &Footprints, routed: &Routed) -> Result<Layout, Vec<String>> {
    let (mut spots, mut wrong) = (routed.spots.clone(), vec![]);
    for (name, part) in &design.parts {
        match (&part.fixed, spots.get(name)) {
            (Some(at), Some(spot)) if at != spot => wrong.push(format!("{name} is fixed and cannot be elsewhere")),
            (Some(at), _) => _ = spots.insert(name.clone(), at.clone()),
            (None, None) => wrong.push(format!("{name} has no place")),
            _ => {}
        }
        if let (Some(spot), Some(side)) = (spots.get(name), part.side)
            && spot.side != side
        {
            wrong.push(format!("{name} may only be on the {}", side.name()));
        }
        if !prints.contains_key(&part.footprint) {
            wrong.push(format!("{name}: there is no footprint {}", part.footprint));
        }
    }
    wrong.extend(
        spots.keys().filter(|n| !design.parts.contains_key(*n)).map(|n| format!("there is no part {n} to be placed")),
    );
    let layer_of = |name: &str| design.layers.iter().position(|l| l == name);
    for layer in routed.tracks.iter().map(|t| &t.layer).filter(|l| layer_of(l).is_none()).collect::<BTreeSet<_>>() {
        wrong.push(format!("there is no layer {layer}"));
    }
    if !wrong.is_empty() {
        return Err(wrong);
    }

    let mut layout = Layout {
        name: design.name.clone(),
        layers: design.layers.clone(),
        rules: Rules::of_design(design),
        ..Layout::default()
    };
    let nets = nets(design);
    let o = &design.openings;
    let margins = Margins { mask: o.mask, paste: o.paste, paste_ratio: o.paste_ratio };
    let mut lines = edge_lines(&design.edge);
    for (name, part) in &design.parts {
        let net = |number: &str| nets.get(format!("{name}.{number}").as_str()).copied().unwrap_or("").to_string();
        lines.extend(prints[&part.footprint].place(&mut layout, name, &spots[name], |p| net(&p.number), margins));
    }
    surround(&mut layout, &lines);
    for (i, f) in design.fills.iter().enumerate() {
        layout.pours.push(Pour {
            net: f.net.clone(),
            // (a board whose edge does not close is told as such)
            shape: f.area.as_ref().map(|a| Shape::polygon(a)).or(layout.outline.clone()).unwrap_or_default(),
            layers: layout.layers_named(&f.layers),
            clearance: f.clearance,
            least: f.least,
            join: f.join.clone(),
            gap: f.gap,
            spoke: f.spoke,
            rank: f.rank,
            corner: f.corner.clone(),
            radius: f.radius,
            islands: f.islands,
            name: f.name.clone(),
            id: format!("fill{i}"),
        });
    }
    for (i, a) in design.areas.iter().enumerate() {
        layout.keepouts.push(Keepout {
            name: a.name.clone(),
            shape: Shape::polygon(&a.area),
            layers: layout.layers_named(&a.layers),
            bans: a.bans.iter().filter_map(|b| ban(b)).collect(),
            id: format!("area{i}"),
        });
    }
    for (i, t) in routed.tracks.iter().enumerate() {
        layout.track(&t.net, layer_of(&t.layer).expect("looked at above"), &t.path, t.width, &format!("t{i}"));
    }
    for (i, v) in routed.vias.iter().enumerate() {
        layout.via(&v.net, v.at, v.size, v.drill, &format!("v{i}"));
    }
    Ok(layout)
}

/// The finished board with its fills and its print, and the references there was no room to print.
pub fn finished(design: &Design, prints: &Footprints, routed: &Routed) -> Result<(Layout, Vec<String>), Vec<String>> {
    let mut layout = filled(draw(design, prints, routed)?);
    let unnamed = print(design, prints, &routed.spots, &mut layout);
    Ok((layout, unnamed))
}

fn ban(name: &str) -> Option<CopperKind> {
    match name {
        "track" => Some(CopperKind::Track),
        "via" => Some(CopperKind::Via),
        "pad" => Some(CopperKind::Pad),
        "pour" => Some(CopperKind::Pour),
        _ => None,
    }
}

/// The net of each pad.
fn nets(design: &Design) -> BTreeMap<&str, &str> {
    design.nets.iter().flat_map(|(n, net)| net.pads.iter().map(move |p| (p.as_str(), n.as_str()))).collect()
}

// ---- is it whole?
/// ", did you mean ...?" where a known word is near, for the end of a message.
fn like<'a>(word: &str, words: impl IntoIterator<Item = &'a String>) -> String {
    let far = |a: &str, b: &str| {
        // how many letters have to be changed, put in or left out; the same ones in another order count as one
        let sorted = |s: &str| {
            let mut all: Vec<char> = s.to_lowercase().chars().collect();
            all.sort_unstable();
            all
        };
        if sorted(a) == sorted(b) {
            return usize::from(a != b);
        }
        let b: Vec<char> = b.to_lowercase().chars().collect();
        let mut row: Vec<usize> = (0..=b.len()).collect();
        for (i, x) in a.to_lowercase().chars().enumerate() {
            let mut last = row[0];
            row[0] = i + 1;
            for (j, y) in b.iter().enumerate() {
                let new = (last + usize::from(x != *y)).min(row[j] + 1).min(row[j + 1] + 1);
                last = std::mem::replace(&mut row[j + 1], new);
            }
        }
        row[b.len()]
    };
    let near = words.into_iter().map(|w| (far(word, w), w)).filter(|(d, w)| d * 3 <= w.chars().count().max(3)).min();
    near.map_or(String::new(), |(_, w)| format!(", did you mean {w}?"))
}

/// A pin's name without KiCad's marks for a line above it.
fn clean(name: &str) -> String {
    name.replace("~{", "").replace('}', "")
}

/// Everything that is wrong with a design by itself, held against its footprints.
pub fn problems(design: &Design, prints: &Footprints) -> Vec<String> {
    let mut wrong = vec![];
    // the type of the pin at each pad, for the parts that can be judged
    let (mut pads, mut known): (BTreeMap<String, &str>, BTreeSet<&str>) = Default::default();
    for (name, part) in &design.parts {
        let (at, kind) = (format!("parts.{name}"), design.kinds.get(&part.kind));
        if name.is_empty() || name.contains(|c: char| c == '.' || c.is_whitespace()) {
            wrong.push(format!("{at}: a reference has neither dots nor spaces"));
        }
        wrong.extend(letters(&at, name));
        let no_kind = !part.kind.is_empty() && kind.is_none();
        if no_kind {
            wrong.push(format!("{at}.kind: there is no kind {}{}", part.kind, like(&part.kind, design.kinds.keys())));
        }
        if let (Some(fixed), Some(side)) = (&part.fixed, part.side)
            && fixed.side != side
        {
            wrong.push(format!("{at} is fixed on the {} but may only be on the {}", fixed.side.name(), side.name()));
        }
        let Some(print) = prints.get(&part.footprint).filter(|_| !no_kind) else { continue };
        known.insert(name);
        let there = print.numbers();
        for (n, (pin, kind)) in kind.iter().flat_map(|k| &k.pins) {
            if there.contains(&n.as_str()) {
                pads.insert(format!("{name}.{n}"), kind);
            } else if !IDLE.contains(&kind.as_str()) {
                let pin = if pin.is_empty() { kind.clone() } else { clean(pin) };
                let has = if there.is_empty() { "none".into() } else { there.join(", ") };
                wrong.push(format!("{at}: its pin {n} ({pin}) has no pad in {}, which has {has}", part.footprint));
            }
        }
        for n in there {
            pads.entry(format!("{name}.{n}")).or_insert("");
        }
    }
    let exists = |pad: &str, at: &str| -> Result<(), String> {
        let (name, number) = pad.split_once('.').unwrap_or((pad, ""));
        let Some(part) = design.parts.get(name) else {
            return Err(format!("{at}: {pad}: there is no part {name}{}", like(name, design.parts.keys())));
        };
        if !known.contains(name) || pads.contains_key(pad) {
            return Ok(());
        }
        let pins = design.kinds.get(&part.kind).map(|k| &k.pins);
        let named: Vec<String> = pins
            .into_iter()
            .flatten()
            .filter(|(_, (pin, _))| !number.is_empty() && clean(pin) == number)
            .map(|(n, _)| format!("{name}.{n}"))
            .collect();
        let hint = if named.is_empty() {
            format!("it has {}", prints[&part.footprint].numbers().join(", "))
        } else {
            format!("{number} is the name of {}", named.join(" and "))
        };
        let number = if number.is_empty() { "\"\"" } else { number };
        Err(format!("{at}: {name} has no pad {number}; {hint}"))
    };

    let mut on: BTreeMap<&str, &str> = BTreeMap::new();
    for (name, net) in &design.nets {
        let at = format!("nets.{name}");
        for pad in &net.pads {
            wrong.extend(exists(pad, &at).err());
            if let Some(before) = on.insert(pad, name) {
                let there = if before == name { "there twice".into() } else { format!("on {before} too") };
                wrong.push(format!("{at}: {pad} is {there}"));
            }
        }
        if net.pads.len() < 2 {
            let has = net.pads.first().map_or("no pads".into(), |p| format!("only {p}"));
            wrong.push(format!("{at} joins nothing: it has {has}"));
        }
        let l = &design.limits;
        for (what, value, least) in [
            ("track", net.track, l.track),
            ("via", net.via.map(|v| v[0]), l.via),
            ("via's hole", net.via.map(|v| v[1]), l.drill),
            ("clearance", net.clearance, l.clearance),
        ] {
            if let Some(value) = value.filter(|v| *v < least) {
                wrong.push(format!("{at}: its {what} of {value} is below the limit of {least}"));
            }
        }
    }
    for pad in &design.open {
        match (exists(pad, "open"), on.get(pad.as_str())) {
            (Err(e), _) => wrong.push(e),
            (_, Some(net)) => wrong.push(format!("open: {pad} is on {net}")),
            _ => {}
        }
    }
    for (pad, kind) in &pads {
        if !on.contains_key(pad.as_str()) && !design.open.contains(pad) && !IDLE.contains(kind) {
            let (name, number) = pad.split_once('.').expect("made of two");
            let pin = design.kinds.get(&design.parts[name].kind).and_then(|k| k.pins.get(number));
            let pin = pin.filter(|p| !p.0.is_empty()).map_or(String::new(), |p| format!(" ({})", clean(&p.0)));
            wrong.push(format!("{pad}{pin} is in no net; if that is meant, list it in `open`"));
        }
    }
    limits(design, &mut wrong);
    for (i, t) in design.texts.iter().enumerate() {
        let at = format!("texts[{i}] ({})", t.text);
        if t.at.is_none() == t.by.is_empty() {
            wrong.push(format!("{at} needs either a place or a part or pad to stand by"));
        }
        if !t.by.is_empty() && !design.parts.contains_key(&t.by) {
            wrong.extend(exists(&t.by, &at).err());
        }
        if t.text.trim().is_empty() {
            wrong.push(format!("{at}: it says nothing"));
        }
        wrong.extend(letters(&at, &t.text));
    }
    for name in design.assembly.turns.keys().filter(|n| !design.parts.values().any(|p| p.footprint == **n)) {
        wrong.push(format!("assembly.turns: no part has the footprint {name}"));
    }
    shapes(design, &mut wrong);
    for (i, r) in design.requirements.iter().enumerate() {
        let at = format!("requirements[{i}]");
        asked(design, r, &on, &mut |text| wrong.push(format!("{at} ({}): {text}", crate::verdict::words(r))));
        let pads = match r.kind.as_str() {
            "near" | "path" | "past" => [&r.of[..], &r.to[..]].concat(),
            "clear" => r.of.clone(),
            _ => vec![],
        };
        wrong.extend(pads.iter().filter_map(|p| exists(p, &at).err()));
    }
    wrong
}

/// What cannot be printed of a text.
fn letters(at: &str, text: &str) -> Option<String> {
    let none: Vec<String> = unknown(text).into_iter().map(String::from).collect();
    (!none.is_empty()).then(|| format!("{at}: there are no letters for {}", none.join(" ")))
}

fn limits(d: &Design, wrong: &mut Vec<String>) {
    let (l, u) = (&d.limits, &d.usual);
    for (name, value) in [
        ("clearance", l.clearance),
        ("track", l.track),
        ("via", l.via),
        ("ring", l.ring),
        ("drill", l.drill),
        ("edge", l.edge),
        ("hole", l.hole),
        ("hole_to_hole", l.hole_to_hole),
    ] {
        if value.is_nan() || value <= 0.0 {
            let what = "nothing would be checked; see the manufacturer's table";
            wrong.push(format!("limits.{name} is {value}: {what}"));
        }
    }
    for (what, value, least) in [
        ("clearance", u.clearance, l.clearance),
        ("track", u.track, l.track),
        ("via", u.via[0], l.via),
        ("via's hole", u.via[1], l.drill),
        ("via's ring", (u.via[0] - u.via[1]) / 2.0, l.ring),
    ] {
        if value < least - 1e-9 {
            wrong.push(format!("usual: the {what} of {value} is below the limit of {least}"));
        }
    }
    for (i, p) in d.pairs.iter().enumerate() {
        for n in [&p.nets.0, &p.nets.1].into_iter().filter(|n| !d.nets.contains_key(*n)) {
            wrong.push(format!("pairs[{i}]: there is no net {n}{}", like(n, d.nets.keys())));
        }
    }
}

fn shapes(d: &Design, wrong: &mut Vec<String>) {
    if d.layers.is_empty() || d.layers.iter().collect::<BTreeSet<_>>().len() < d.layers.len() {
        wrong.push("layers: names of the copper layers, each once".into());
    }
    if closed(&edge_lines(&d.edge)).is_none() {
        wrong.push("edge: a size, or lines that close, are needed".into());
    }
    let mut area = |at: String, layers: &[String], area: Option<&Vec<Point>>| {
        for l in layers.iter().filter(|l| !["front", "inner", "back"].contains(&l.as_str()) && !d.layers.contains(l)) {
            wrong.push(format!("{at}: there is no layer {l}; there are front, inner, back, {}", d.layers.join(", ")));
        }
        if area.is_some_and(|a| Shape::polygon(a).is_empty()) {
            wrong.push(format!("{at}: its corners do not make an area"));
        }
    };
    for (i, f) in d.fills.iter().enumerate() {
        area(format!("fills[{i}]"), &f.layers, f.area.as_ref());
    }
    for (i, a) in d.areas.iter().enumerate() {
        area(format!("areas[{i}]"), &a.layers, Some(&a.area));
    }
    for (i, f) in d.fills.iter().enumerate().filter(|(_, f)| !d.nets.contains_key(&f.net)) {
        wrong.push(format!("fills[{i}]: there is no net {}{}", f.net, like(&f.net, d.nets.keys())));
    }
    let mut one_of = |at: String, word: &str, words: &[&str]| {
        if !words.contains(&word) {
            wrong.push(format!("{at}: {word} is not one of {}", words.join(", ")));
        }
    };
    for (i, f) in d.fills.iter().enumerate() {
        one_of(format!("fills[{i}].join"), &f.join, &["spokes", "solid", "none", "plated"]);
        one_of(format!("fills[{i}].corner"), &f.corner, &["", "round", "cut"]);
    }
    for (i, t) in d.texts.iter().enumerate() {
        one_of(format!("texts[{i}].align"), &t.align, &["left", "center", "right"]);
    }
    for (i, a) in d.areas.iter().enumerate() {
        for b in a.bans.iter().filter(|b| ban(b).is_none()) {
            wrong.push(format!("areas[{i}]: there is no kind of copper called {b}; there are track, via, pad, pour"));
        }
    }
}

/// What is wrong with the form of a requirement.
fn asked(d: &Design, r: &Requirement, on: &BTreeMap<&str, &str>, say: &mut dyn FnMut(String)) {
    let kind = r.kind.as_str();
    if r.why.trim().is_empty() {
        say("says no why: without a reason nobody can tell later whether it may be loosened".into());
    }
    if kind == "other" {
        if r.text.trim().is_empty() {
            say("says nothing in `text`".into());
        }
        return;
    }
    if !["near", "path", "past", "clear", "length", "width", "gap", "side", "edge"].contains(&kind) {
        return say(format!("nobody knows how to check {kind}"));
    }
    if r.of.is_empty() {
        say("names nothing in `of`".into());
    }
    if !matches!(kind, "side" | "clear") && r.limit.is_none_or(|l| l.is_nan() || l <= 0.0) {
        say("needs a limit above 0".into());
    }
    if kind == "past" {
        let nets: BTreeSet<_> =
            r.of.iter().chain(&r.to).map(|p| on.get(p.as_str()).copied().unwrap_or("none")).collect();
        if r.of.len() != 1 || r.to.len() < 2 {
            say("needs one pad in `of`, and in `to` one and those it is to be apart from".into());
        } else if nets.len() > 1 {
            say(format!("is about several nets: {}", nets.into_iter().collect::<Vec<_>>().join(", ")));
        }
    } else if let ("near" | "path", false) = (kind, r.of.len() == 1 && r.to.len() == 1) {
        say("is between one pad and one other; a pin's name may stand for several".into());
    } else if kind == "path" {
        let net = |pad: &String| on.get(pad.as_str()).copied().unwrap_or("none");
        let (a, b) = (net(&r.of[0]), net(&r.to[0]));
        if a != b {
            say(format!("is between two nets: {} is on {a} and {} on {b}", r.of[0], r.to[0]));
        }
    }
    if kind == "side" && !matches!(&r.to[..], [s] if [Side::Front, Side::Back].iter().any(|x| x.name() == s)) {
        say("needs front or back in `to`".into());
    }
    if kind == "gap" && r.to.is_empty() {
        say("names nothing in `to`".into());
    }
    if kind == "gap" {
        let both: Vec<&str> = r.of.iter().filter(|n| r.to.contains(n)).map(String::as_str).collect();
        if !both.is_empty() {
            say(format!("has {} on both sides", both.join(", ")));
        }
    }
    let nets: &[String] = match kind {
        "length" | "width" => &r.of,
        "gap" => &[&r.of[..], &r.to[..]].concat(),
        "clear" => &r.to,
        _ => &[],
    };
    for n in nets.iter().filter(|n| !d.nets.contains_key(*n)) {
        say(format!("there is no net {n}{}", like(n, d.nets.keys())));
    }
    if matches!(kind, "side" | "edge") {
        for n in r.of.iter().filter(|n| !d.parts.contains_key(*n)) {
            say(format!("there is no part {n}{}", like(n, d.parts.keys())));
        }
    }
}
