//! Gerber X2 and Excellon from a board's geometry. Tracks and vias are strokes and dots of a round pen, everything else is
//! the outline the checker looked at. There are no net names in the files.
use gruenspan_board::layout::{Copper, Hole, Layout};
use gruenspan_board::shape::{Point, Ring, Shape, dist};
use std::collections::BTreeMap;

/// Width of the line that draws the board's edge, in mm.
const EDGE: f64 = 0.1;
/// Vendor, program and version, as the Gerber format has them.
const MAKER: &str = concat!("gruenspan,gruenspan,", env!("CARGO_PKG_VERSION"));

type Lines = Vec<String>;

/// A point as Gerber writes it: millionths of a millimetre, y up.
fn at(p: Point) -> String {
    format!("X{}Y{}", (p[0] * 1e6).round() as i64, (-p[1] * 1e6).round() as i64)
}

/// Round a ring with the pen, or the pen that draws an area.
fn path(ring: &Ring) -> Lines {
    let mut points: Vec<String> = ring.iter().chain(ring.first()).map(|p| at(*p)).collect();
    points.dedup();
    if points.len() < 4 {
        return vec![];
    }
    let rest = points[1..].iter().map(|p| format!("{p}D01*"));
    std::iter::once(format!("{}D02*", points[0])).chain(rest).collect()
}

fn region(ring: &Ring) -> Lines {
    let path = path(ring);
    if path.is_empty() { path } else { [vec!["G36*".into()], path, vec!["G37*".into()]].concat() }
}

fn file(function: &str, body: Lines, polarity: Option<&str>) -> String {
    let mut out = vec![
        format!("%TF.GenerationSoftware,{MAKER}*%"),
        "%TF.SameCoordinates,Original*%".into(),
        format!("%TF.FileFunction,{function}*%"),
    ];
    out.extend(polarity.map(|p| format!("%TF.FilePolarity,{p}*%")));
    out.extend(["%FSLAX46Y46*%", "%MOMM*%", "%LPD*%", "G01*"].map(String::from));
    out.extend(body);
    out.push("M02*\n".into());
    out.join("\n")
}

/// Fill the shapes. Those with openings go first, as what clears an opening clears everything drawn before it.
fn regions<'a>(shapes: impl IntoIterator<Item = &'a Shape>) -> Lines {
    let (whole, plain): (Vec<Shape>, Vec<Shape>) =
        shapes.into_iter().flat_map(Shape::pieces).partition(|p| p.rings().count() > 1);
    let mut whole = Shape::union(&whole).pieces();
    let size = |s: &Shape| {
        let b = s.bounds();
        (b[2] - b[0]) * (b[3] - b[1])
    };
    whole.sort_by(|a, b| size(b).total_cmp(&size(a))); // islands after what is round them
    let mut out = vec![];
    for p in whole.iter().chain(&plain) {
        let mut rings = p.rings();
        out.extend(rings.next().map(region).unwrap_or_default());
        let openings: Lines = rings.flat_map(region).collect();
        if !openings.is_empty() {
            out.extend([vec!["%LPC*%".into()], openings, vec!["%LPD*%".into()]].concat());
        }
    }
    out
}

/// The copper of one layer.
fn copper<'a>(all: impl Iterator<Item = &'a Copper>) -> Lines {
    let (mut pens, mut areas): (Lines, Vec<&Shape>) = Default::default();
    let mut strokes: Vec<(usize, &[Point])> = vec![];
    for c in all {
        match (c.width, &c.path[..]) {
            (Some(width), path) if !path.is_empty() => {
                let width = format!("{width:.6}");
                let pen = pens.iter().position(|p| *p == width).unwrap_or(pens.len());
                if pen == pens.len() {
                    pens.push(width);
                }
                strokes.push((pen, path));
            }
            _ => areas.push(&c.shape),
        }
    }
    let mut out: Lines = pens.iter().enumerate().map(|(n, w)| format!("%ADD{}C,{w}*%", 10 + n)).collect();
    out.extend(regions(areas));
    strokes.sort_by_key(|s| s.0);
    let mut held = None;
    for (pen, path) in strokes {
        if held.replace(pen) != Some(pen) {
            out.push(format!("D{}*", 10 + pen));
        }
        let points: Lines = path.iter().map(|p| at(*p)).collect();
        if points.iter().all(|p| *p == points[0]) {
            out.push(format!("{}D03*", points[0]));
        } else {
            out.push(format!("{}D02*", points[0]));
            out.extend(points[1..].iter().map(|p| format!("{p}D01*")));
        }
    }
    out
}

/// Where the drill goes down, and for a slot where it comes up again.
fn ends(hole: &Hole) -> Vec<Point> {
    let b = hole.shape.bounds();
    let middle = [(b[0] + b[2]) / 2.0, (b[1] + b[3]) / 2.0];
    if !hole.slot {
        return vec![middle];
    }
    // a slot is longest between its two tips, and the drill's middle keeps its radius from them
    let points: Vec<Point> = hole.shape.rings().flatten().copied().collect();
    let pairs = points.iter().enumerate().flat_map(|(i, p)| points[i + 1..].iter().map(move |q| (*p, *q)));
    let Some((p, q)) = pairs.max_by(|a, b| dist(a.0, a.1).total_cmp(&dist(b.0, b.1))) else { return vec![middle] };
    let k = hole.size / 2.0 / dist(p, q);
    [(p, q), (q, p)].map(|(s, t)| [s[0] + (t[0] - s[0]) * k, s[1] + (t[1] - s[1]) * k]).to_vec()
}

/// An Excellon file for these holes.
fn drills(holes: &[&Hole], function: &str) -> String {
    let mut tools: BTreeMap<i64, Vec<&Hole>> = BTreeMap::new();
    for h in holes {
        tools.entry((h.size * 1e4).round() as i64).or_default().push(h);
    }
    let mut head: Lines = vec!["M48".into(), format!("; #@! TF.GenerationSoftware,{MAKER}")];
    head.extend([format!("; #@! TF.FileFunction,{function}"), "FMAT,2".into(), "METRIC,TZ".into()]);
    let mut body: Lines = ["%", "G90", "G05"].map(String::from).into();
    for (n, (size, holes)) in tools.iter().enumerate() {
        head.push(format!("T{}C{:.4}", n + 1, *size as f64 / 1e4));
        body.push(format!("T{}", n + 1));
        for h in holes {
            let ends: Lines = ends(h).iter().map(|p| format!("X{:.4}Y{:.4}", p[0] + 0.0, 0.0 - p[1])).collect();
            body.push(ends.join("G85"));
        }
    }
    [head, body, vec!["M30\n".into()]].concat().join("\n")
}

/// The files by the end of their names; none for a board without a closed outline.
pub fn files(layout: &Layout) -> Option<BTreeMap<String, String>> {
    let outline = layout.outline.as_ref()?;
    let (last, mut out) = (layout.layers.len() - 1, BTreeMap::new());
    for (n, layer) in layout.layers.iter().enumerate() {
        let side = match n {
            0 => "Top",
            n if n == last => "Bot",
            _ => "Inr",
        };
        let body = copper(layout.copper.iter().filter(|c| c.layer == n));
        let function = format!("Copper,L{},{side}", n + 1);
        out.insert(format!("{}.gbr", layer.replace('.', "_")), file(&function, body, Some("Positive")));
    }
    for (n, (s, word)) in [("F", "Top"), ("B", "Bot")].into_iter().enumerate() {
        let mut add = |name: &str, function: &str, shapes: &[Shape], polarity: &str| {
            let text = file(&format!("{function},{word}"), regions(shapes), Some(polarity));
            out.insert(format!("{s}_{name}.gbr"), text);
        };
        add("Mask", "Soldermask", &layout.mask[n], "Negative");
        add("Paste", "Paste", &layout.paste[n], "Positive");
        if let Some(silk) = layout.silk.as_ref().map(|s| &s[n]).filter(|s| !s.is_empty()) {
            add("Silkscreen", "Legend", silk, "Positive");
        }
    }
    let mut edge = vec![format!("%ADD10C,{EDGE:.6}*%"), "D10*".into()];
    edge.extend(outline.rings().flat_map(path));
    out.insert("Edge_Cuts.gbr".into(), file("Profile,NP", edge, None));

    let mut spans: BTreeMap<(bool, usize, usize), Vec<&Hole>> = BTreeMap::new();
    for h in &layout.holes {
        let (a, b) = (h.layers.iter().min().unwrap_or(&0), h.layers.iter().max().unwrap_or(&last));
        spans.entry((h.plated, *a, *b)).or_default().push(h);
    }
    for ((plated, a, b), holes) in spans {
        let kind = match (a == 0, b == last) {
            (true, true) => "PTH",
            (false, false) => "Buried",
            _ => "Blind",
        };
        let (word, short, kind) = if plated { ("Plated", "PTH", kind) } else { ("NonPlated", "NPTH", "NPTH") };
        let span = if a == 0 && b == last { String::new() } else { format!("-L{}-L{}", a + 1, b + 1) };
        let text = drills(&holes, &format!("{word},{},{},{kind}", a + 1, b + 1));
        out.insert(format!("{short}{span}.drl"), text);
    }
    Some(out)
}
