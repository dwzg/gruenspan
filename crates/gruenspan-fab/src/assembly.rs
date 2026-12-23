//! For whoever puts the parts on the board: parts list, placement file, and a drawing of each side.
//!
//! The two tables have the columns JLCPCB reads. Places are in the coordinates of the Gerber files: millimetres, y up.
use gruenspan::design::{Component, Design, Side, Spot};
use gruenspan_board::layout::{Copper, CopperKind, Layout};
use gruenspan_board::shape::{Point, Shape};
use gruenspan_board::silk::{HIGH, STEP, lines};
use std::collections::BTreeMap;

/// Pixels of the drawing for a millimetre.
const SCALE: f64 = 12.0;
/// White round the board in the drawing, in mm.
const ROUND: f64 = 1.0;
const STYLE: &str = "path{fill:none;stroke-linecap:round;stroke-linejoin:round}\
    .edge{fill:#fff;stroke:#000;stroke-width:.15}.part{stroke:#557;stroke-width:.06}.out{stroke-dasharray:.3 .3}\
    .pad{fill:#dde;stroke:#99a;stroke-width:.03}.one{fill:#99b}.name{stroke:#000}";

type Spots = BTreeMap<String, Spot>;

/// The supplier's number of a part.
fn number<'a>(design: &Design, part: &'a Component) -> Option<&'a str> {
    part.fields.get(&design.assembly.number).map(String::as_str).filter(|n| !n.is_empty())
}

/// The parts a machine should place, C2 before C10.
fn wanted(design: &Design) -> Vec<(&str, &Component)> {
    // (letters and numbers in turn; what is no number counts as 0)
    let key = |name: &str| {
        let (mut out, mut digits): (Vec<(u64, String)>, bool) = (vec![], true);
        for c in name.chars() {
            if out.is_empty() || c.is_ascii_digit() != digits {
                digits = c.is_ascii_digit();
                out.push((0, String::new()));
            }
            out.last_mut().expect("begun above").1.push(c);
        }
        out.iter_mut().for_each(|p| p.0 = p.1.parse().unwrap_or(0));
        out
    };
    let mut out: Vec<_> =
        design.parts.iter().filter(|(_, p)| p.fitted && !p.by_hand).map(|(n, p)| (n.as_str(), p)).collect();
    out.sort_by_cached_key(|(name, _)| key(name));
    out
}

/// The parts a machine places: fitted, not by hand, and with the supplier's number.
pub fn machine(design: &Design) -> Vec<&str> {
    wanted(design).into_iter().filter(|(_, p)| number(design, p).is_some()).map(|p| p.0).collect()
}

/// The parts a machine should place but that have no supplier's number, if any part has one.
pub fn numberless(design: &Design) -> Vec<&str> {
    if machine(design).is_empty() {
        return vec![];
    }
    wanted(design).into_iter().filter(|(_, p)| number(design, p).is_none()).map(|p| p.0).collect()
}

fn row(cells: &[&str]) -> String {
    let cell = |c: &&str| {
        if c.contains([',', '"', '\n', '\r']) { format!("\"{}\"", c.replace('"', "\"\"")) } else { c.to_string() }
    };
    cells.iter().map(cell).collect::<Vec<_>>().join(",") + "\n"
}

/// The parts list: one line for each supplier's number, value and footprint.
pub fn bom(design: &Design) -> String {
    let mut all: Vec<([&str; 3], Vec<&str>)> = vec![];
    for name in machine(design) {
        let p = &design.parts[name];
        let shape = p.footprint.rsplit(':').next().unwrap_or_default();
        let key = [p.value.as_str(), shape, number(design, p).unwrap_or_default()];
        match all.iter_mut().find(|l| l.0 == key) {
            Some(l) => l.1.push(name),
            None => all.push((key, vec![name])),
        }
    }
    let rows = all.iter().map(|([value, shape, number], names)| row(&[value, &names.join(","), shape, number]));
    std::iter::once(row(&["Comment", "Designator", "Footprint", "LCSC Part #"])).chain(rows).collect()
}

fn spot<'a>(design: &'a Design, spots: &'a Spots, name: &str) -> Option<&'a Spot> {
    design.parts.get(name)?.fixed.as_ref().or(spots.get(name))
}

/// The placement file: where each part of the parts list goes and how it is turned.
pub fn placement(design: &Design, spots: &Spots) -> String {
    let mut out = row(&["Designator", "Mid X", "Mid Y", "Layer", "Rotation"]);
    for name in machine(design) {
        let Some(s) = spot(design, spots, name) else { continue };
        let more = design.assembly.turns.get(&design.parts[name].footprint).unwrap_or(&0.0);
        let turn = ((s.turn + more).rem_euclid(360.0) * 1000.0).round() / 1000.0 % 360.0;
        let side = if s.side == Side::Front { "Top" } else { "Bottom" };
        let at = [s.at[0], 0.0 - s.at[1]].map(|v| format!("{v:.4}mm"));
        out += &row(&[name, &at[0], &at[1], side, &turn.to_string()]);
    }
    out
}

/// One side of the board as it is seen, as SVG: every part with its reference. Pin 1 is filled; parts that are not
/// fitted are dashed.
pub fn drawing(design: &Design, spots: &Spots, layout: &Layout, side: Side) -> String {
    let back = side == Side::Back;
    let layer = if back { layout.layers.len() - 1 } else { 0 };
    let none = Shape::default();
    let outline = layout.outline.as_ref().unwrap_or(&none);
    let [x0, _, x1, _] = outline.bounds();
    let way = |points: &[Point], close: &str| {
        let point = |p: &Point| format!("{:.3} {:.3}", if back { x0 + x1 - p[0] } else { p[0] }, p[1]);
        format!("M{}{close}", points.iter().map(point).collect::<Vec<_>>().join("L"))
    };
    let shape = |s: &Shape| s.rings().map(|r| way(r, "Z")).collect::<String>();
    // what is to be seen: the board and what hangs over its edge
    let mut seen = outline.bounds();
    let mut out = vec![format!("<path class=\"edge\" d=\"{}\"/>", shape(outline))];
    let mut pads: BTreeMap<&str, Vec<&Copper>> = BTreeMap::new();
    for c in layout.copper.iter().filter(|c| c.kind == CopperKind::Pad && c.layer == layer) {
        pads.entry(&c.part).or_default().push(c);
    }
    for (name, part) in &design.parts {
        if spot(design, spots, name).is_none_or(|s| s.side != side) {
            continue;
        }
        let mine = pads.get(name.as_str()).map(Vec::as_slice).unwrap_or_default();
        let yard = layout.parts.iter().find(|p| p.name == *name).and_then(|p| p.on(side)).cloned();
        // (a part without a courtyard is where its pads are)
        let yard = yard.unwrap_or_else(|| Shape::union(mine.iter().map(|c| &c.shape)).hull());
        if yard.is_empty() {
            continue;
        }
        out.push(format!("<path class=\"part{}\" d=\"{}\"/>", if part.fitted { "" } else { " out" }, shape(&yard)));
        for c in mine {
            let one = if c.name == format!("{name}.1") { " one" } else { "" };
            out.push(format!("<path class=\"pad{one}\" d=\"{}\"/>", shape(&c.shape)));
        }
        let [a, b, c, d] = yard.bounds();
        seen = [seen[0].min(a), seen[1].min(b), seen[2].max(c), seen[3].max(d)];
        let long = name.chars().count() as f64 * STEP - 2.0;
        let turn = if d - b > 1.3 * (c - a) { 90.0 } else { 0.0 };
        let (w, h) = if turn != 0.0 { (d - b, c - a) } else { (c - a, d - b) };
        let size = (0.8 * h).min(0.86 * w * HIGH / long).min(1.6);
        for line in lines(name, size, turn, "center", back) {
            let line: Vec<Point> = line.iter().map(|p| [p[0] + (a + c) / 2.0, p[1] + (b + d) / 2.0]).collect();
            out.push(format!("<path class=\"name\" stroke-width=\"{:.3}\" d=\"{}\"/>", size * 0.13, way(&line, "")));
        }
    }
    let [a, b, c, d] = seen;
    let (left, top) = (if back { x0 + x1 - c } else { a } - ROUND, b - ROUND);
    let (w, h) = (c - a + 2.0 * ROUND, d - b + 2.0 * ROUND);
    let n = |v: f64| ((v * 1000.0).round() / 1000.0 + 0.0).to_string();
    let title: String = design.name.chars().filter(|c| !"<>&".contains(*c)).collect();
    let [wide, high, left, top, w, h] = [w * SCALE, h * SCALE, left, top, w, h].map(n);
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{wide}\" height=\"{high}\" viewBox=\"{left} {top} {w} {h}\">\n\
         <title>{title}, {}</title>\n<style>{STYLE}</style>\n{}\n</svg>\n",
        side.name(),
        out.join("\n")
    )
}
