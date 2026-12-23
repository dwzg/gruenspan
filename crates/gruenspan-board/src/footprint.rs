//! The land pattern of a part as plain data: its pads, holes, courtyard and drawings, kept in the project as JSON
//! with the source it came from. [`Footprint::place`] puts it on a board as geometry.
//!
//! Millimetres, x to the right, y down, seen from the front; angles in degrees, anticlockwise.
use crate::layout::{Copper, CopperKind, Hole, Join, Keepout, Layout, PartArea, Unread};
use crate::shape::{FINE, Point, Ring, Shape, closed, steps, turned};
use gruenspan::design::{Side, Spot};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

pub const FORMAT: u32 = 1;

fn is_usual<T: Default + PartialEq>(v: &T) -> bool {
    *v == T::default()
}

fn front() -> Vec<String> {
    vec!["front".into()]
}

fn front_side() -> Vec<Side> {
    vec![Side::Front]
}

fn is_front(v: &[String]) -> bool {
    v == ["front"]
}

fn is_front_side(v: &[Side]) -> bool {
    v == [Side::Front]
}

fn right_angle() -> f64 {
    90.0
}

fn is_right_angle(v: &f64) -> bool {
    *v == 90.0
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Corner {
    TopLeft,
    TopRight,
    BottomRight,
    BottomLeft,
}

/// One pad. `at` is where its hole is, or its middle.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pad {
    pub number: String,
    pub at: Point,
    /// Across x and y before it is turned.
    pub size: Point,
    #[serde(default, skip_serializing_if = "is_usual")]
    pub turn: f64,
    /// Of its corners; half the lesser size makes it round.
    #[serde(default, skip_serializing_if = "is_usual")]
    pub radius: f64,
    /// How much is cut off the `corners` named.
    #[serde(default, skip_serializing_if = "is_usual")]
    pub cut: f64,
    #[serde(default, skip_serializing_if = "is_usual")]
    pub corners: Vec<Corner>,
    /// In place of all these: polygons as (outline, hole, ...), about `at`.
    #[serde(default, skip_serializing_if = "is_usual")]
    pub shape: Vec<Vec<Ring>>,
    /// A shape whose corners stay sharp where its opening in the mask is larger.
    #[serde(default, skip_serializing_if = "is_usual")]
    pub sharp: bool,
    /// Of the copper from the hole.
    #[serde(default, skip_serializing_if = "is_usual")]
    pub offset: Point,
    /// Across x and y; the lesser is the tool where they differ. Empty for a pad without a hole.
    #[serde(default, skip_serializing_if = "is_usual")]
    pub drill: Vec<f64>,
    #[serde(default, skip_serializing_if = "is_usual")]
    pub plated: bool,
    /// Of "front", "back", "inner" (all of them) or one inner layer's name.
    #[serde(default = "front", skip_serializing_if = "is_front")]
    pub copper: Vec<String>,
    /// Sides on which it is free of solder mask.
    #[serde(default = "front_side", skip_serializing_if = "is_front_side")]
    pub mask: Vec<Side>,
    #[serde(default = "front_side", skip_serializing_if = "is_front_side")]
    pub paste: Vec<Side>,
    /// What it asks for itself; nothing leaves this and the next to the board.
    #[serde(default, skip_serializing_if = "is_usual")]
    pub clearance: Option<f64>,
    /// How much larger the opening is, on each side.
    #[serde(default, skip_serializing_if = "is_usual")]
    pub mask_margin: Option<f64>,
    #[serde(default, skip_serializing_if = "is_usual")]
    pub paste_margin: Option<f64>,
    /// The same as a share of the pad's size, on top.
    #[serde(default, skip_serializing_if = "is_usual")]
    pub paste_ratio: Option<f64>,
    /// To a pour, as in [`Join`].
    #[serde(default, skip_serializing_if = "is_usual")]
    pub join: Option<String>,
    #[serde(default, skip_serializing_if = "is_usual")]
    pub gap: Option<f64>,
    #[serde(default, skip_serializing_if = "is_usual")]
    pub spoke: Option<f64>,
    #[serde(default = "right_angle", skip_serializing_if = "is_right_angle")]
    pub spoke_angle: f64,
    /// Meant to reach the board's edge.
    #[serde(default, skip_serializing_if = "is_usual")]
    pub edge: bool,
    #[serde(default, skip_serializing_if = "is_usual")]
    pub id: String,
}

/// A line along `path`, or the area in it. Curves are already points.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Drawing {
    /// "copper", "mask", "paste", "silk", "fab" and a side: "silk front".
    pub on: String,
    pub path: Vec<Point>,
    #[serde(default, skip_serializing_if = "is_usual")]
    pub width: f64,
    #[serde(default, skip_serializing_if = "is_usual")]
    pub fill: bool,
    /// By which an opening in the mask is larger.
    #[serde(default, skip_serializing_if = "is_usual")]
    pub margin: f64,
    #[serde(default, skip_serializing_if = "is_usual")]
    pub id: String,
}

/// An area where the part allows no copper of some kind.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Ban {
    pub path: Vec<Point>,
    /// As [`Pad::copper`].
    pub layers: Vec<String>,
    pub bans: Vec<CopperKind>,
    #[serde(default, skip_serializing_if = "is_usual")]
    pub name: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Footprint {
    /// library:name
    pub name: String,
    pub pads: Vec<Pad>,
    /// Closed lines, by side.
    pub courtyard: BTreeMap<String, Vec<Vec<Point>>>,
    pub drawings: Vec<Drawing>,
    pub bans: Vec<Ban>,
    /// Lines of the board's edge that come with the part.
    pub edges: Vec<Vec<Point>>,
    /// Groups of pad numbers it joins on purpose.
    pub ties: Vec<Vec<String>>,
    /// What it says it is.
    pub text: String,
    pub flags: Vec<String>,
    /// Where it is from, and the SHA-256 of that file.
    pub source: BTreeMap<String, String>,
    pub unread: Vec<Unread>,
}

/// Where a project keeps the footprint "library:name".
pub fn file_of(folder: &Path, name: &str) -> PathBuf {
    folder.join(format!("{}.json", name.replace(':', "/")))
}

impl Drawing {
    fn shape(&self, at: impl Fn(Point) -> Point) -> Shape {
        let path: Vec<Point> = self.path.iter().map(|&p| at(p)).collect();
        let line = Shape::stroke(&path, self.width);
        if self.fill && path.len() > 3 { Shape::union([&line, &Shape::polygon(&path)]) } else { line }
    }
}

/// A rectangle about the origin with round corners of radius r, or cut by `cut` where named.
fn rounded(w: f64, h: f64, r: f64, cut: f64, corners: &[Corner]) -> Shape {
    if w <= 0.0 || h <= 0.0 {
        return Shape::default();
    }
    let r = r.min(w / 2.0).min(h / 2.0);
    let mut ring: Ring = vec![];
    let around = [
        (Corner::BottomRight, 1.0, 1.0),
        (Corner::BottomLeft, -1.0, 1.0),
        (Corner::TopLeft, -1.0, -1.0),
        (Corner::TopRight, 1.0, -1.0),
    ];
    for (k, (name, sx, sy)) in around.into_iter().enumerate() {
        let (x, y) = (sx * w / 2.0, sy * h / 2.0);
        if corners.contains(&name) {
            let (along_x, along_y) = ([x - sx * cut, y], [x, y - sy * cut]);
            ring.extend(if k % 2 == 0 { [along_y, along_x] } else { [along_x, along_y] });
        } else if r > 0.0 {
            let n = steps(r);
            ring.extend((0..=n).map(|i| {
                let t = std::f64::consts::FRAC_PI_2 * (k as f64 + i as f64 / n as f64);
                [x - sx * r + r * t.cos(), y - sy * r + r * t.sin()]
            }));
        } else {
            ring.push([x, y]);
        }
    }
    Shape::polygons(&[vec![ring]])
}

impl Pad {
    /// A plain pad on the front, for footprints written by hand.
    pub fn new(number: &str, at: Point, size: Point) -> Pad {
        Pad {
            number: number.into(),
            at,
            size,
            turn: 0.0,
            radius: 0.0,
            cut: 0.0,
            corners: vec![],
            shape: vec![],
            sharp: false,
            offset: [0.0; 2],
            drill: vec![],
            plated: false,
            copper: front(),
            mask: front_side(),
            paste: front_side(),
            clearance: None,
            mask_margin: None,
            paste_margin: None,
            paste_ratio: None,
            join: None,
            gap: None,
            spoke: None,
            spoke_angle: 90.0,
            edge: false,
            id: String::new(),
        }
    }

    /// Its copper about its own middle, unturned; or larger by `grow` and `ratio` of its size. Where that is more one
    /// way than the other, corners grow with the size, as KiCad has them; else by `grow` themselves.
    fn drawn(&self, grow: f64, ratio: f64) -> Shape {
        let [w, h] = self.size;
        let [wide, high] = self.size.map(|v| grow + (ratio * v * 1e6).round() / 1e6);
        if !self.shape.is_empty() {
            let shape = Shape::polygons(&self.shape);
            return if self.sharp { shape.grown_sharp(wide) } else { shape.grown(wide) };
        }
        if wide != high || self.cut != 0.0 && wide < 0.0 {
            let (a, b) = (w + 2.0 * wide, h + 2.0 * high);
            if self.radius == 0.0 && self.cut == 0.0 {
                return rounded(a, b, wide.max(0.0), 0.0, &[]);
            }
            let k = a.min(b) / w.min(h);
            return rounded(a, b, self.radius * k, self.cut * k, &self.corners);
        }
        rounded(w, h, self.radius, self.cut, &self.corners).grown(wide)
    }

    fn put(&self, shape: &Shape, by: Point) -> Shape {
        shape.moved(|p| {
            let q = turned([p[0] + by[0], p[1] + by[1]], self.turn);
            [self.at[0] + q[0], self.at[1] + q[1]]
        })
    }

    /// Its copper where it lies in the footprint.
    pub fn outline(&self) -> Shape {
        self.put(&self.drawn(0.0, 0.0), self.offset)
    }

    /// The drilled hole where it lies in the footprint.
    pub fn hole(&self) -> Option<Shape> {
        let [w, h] = self.drill[..] else { return None };
        Some(self.put(&rounded(w, h, w.min(h) / 2.0, 0.0, &[]), [0.0; 2]))
    }

    /// The narrowest copper round a plated hole.
    fn ring(&self, shape: &Shape, bore: &Shape) -> f64 {
        let ([outer], Some(gap)) = (shape.parts(), shape.within(bore)) else { return 0.0 };
        if self.shape.is_empty() && self.corners.is_empty() && self.offset == [0.0; 2] {
            return (self.size[0] - self.drill[0]).min(self.size[1] - self.drill[1]) / 2.0;
        }
        let gap = if outer.len() == 1 {
            gap.mm
        } else {
            Shape::polygons(&[outer[..1].to_vec()]).within(bore).map_or(0.0, |g| g.mm)
        };
        gap + FINE // the outline lies inside the curve
    }
}

/// How much larger than a pad its openings are, for pads that say nothing themselves.
#[derive(Clone, Copy, Debug, Default)]
pub struct Margins {
    pub mask: f64,
    pub paste: f64,
    pub paste_ratio: f64,
}

impl Footprint {
    pub fn from_json(text: &str) -> Result<Footprint, String> {
        #[derive(Deserialize)]
        struct Versioned {
            format: Option<u32>,
        }
        let v: Versioned = serde_json::from_str(text).map_err(|e| e.to_string())?;
        if v.format != Some(FORMAT) {
            return Err(format!("not a footprint of format {FORMAT}"));
        }
        let mut all: serde_json::Map<String, serde_json::Value> =
            serde_json::from_str(text).map_err(|e| e.to_string())?;
        all.remove("format");
        // (a key it does not know is an error: it may be a limit that would be lost)
        let out: Footprint = serde_json::from_value(all.into()).map_err(|e| e.to_string())?;
        match out.pads.iter().find(|p| !matches!(p.drill.len(), 0 | 2)) {
            Some(p) => Err(format!("pad {}: a drill has two sizes, across x and y", p.number)),
            None => Ok(out),
        }
    }

    /// As JSON, one line for each pad and drawing. What has its usual value is left out.
    pub fn to_json(&self) -> String {
        fn text(v: &impl Serialize) -> String {
            serde_json::to_string(v).expect("texts and numbers")
        }
        fn rows<T: Serialize>(all: &[T]) -> String {
            format!("[\n{}\n ]", all.iter().map(|x| format!("  {}", text(x))).collect::<Vec<_>>().join(",\n"))
        }
        let mut out = vec![format!(" \"format\": {FORMAT}"), format!(" \"name\": {}", text(&self.name))];
        let mut add = |there: bool, key: &str, v: String| {
            if there {
                out.push(format!(" \"{key}\": {v}"));
            }
        };
        add(!self.pads.is_empty(), "pads", rows(&self.pads));
        add(!self.courtyard.is_empty(), "courtyard", text(&self.courtyard));
        add(!self.drawings.is_empty(), "drawings", rows(&self.drawings));
        add(!self.bans.is_empty(), "bans", rows(&self.bans));
        add(!self.edges.is_empty(), "edges", rows(&self.edges));
        add(!self.ties.is_empty(), "ties", text(&self.ties));
        add(!self.text.is_empty(), "text", text(&self.text));
        add(!self.flags.is_empty(), "flags", text(&self.flags));
        add(!self.source.is_empty(), "source", text(&self.source));
        add(!self.unread.is_empty(), "unread", text(&self.unread));
        format!("{{\n{}\n}}\n", out.join(",\n"))
    }

    pub fn load(folder: &Path, name: &str) -> Result<Footprint, String> {
        let path = file_of(folder, name);
        let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        Footprint::from_json(&text).map_err(|e| format!("{}: {e}", path.display()))
    }

    /// The numbers of its pads, in order, each once.
    pub fn numbers(&self) -> Vec<&str> {
        let mut out: Vec<&str> = vec![];
        for p in self.pads.iter().filter(|p| !p.number.is_empty()) {
            if !out.contains(&p.number.as_str()) {
                out.push(&p.number);
            }
        }
        out
    }

    /// As it lies on the back: mirrored top to bottom, front and back exchanged. A single inner layer has its
    /// counterpart only among the board's copper `layers`.
    pub fn flipped(&self, layers: &[String]) -> Footprint {
        let other = |n: &str| -> String {
            match n {
                "front" => "back".into(),
                "back" => "front".into(),
                n => match layers.iter().position(|l| l == n) {
                    Some(i) if i > 0 && i + 1 < layers.len() => layers[layers.len() - 1 - i].clone(),
                    _ => n.into(),
                },
            }
        };
        let side = |s: &Side| if *s == Side::Front { Side::Back } else { Side::Front };
        let point = |p: &Point| [p[0], 0.0 - p[1]];
        let points = |path: &Vec<Point>| path.iter().map(point).collect::<Vec<_>>();
        let corner = |c: &Corner| match c {
            Corner::TopLeft => Corner::BottomLeft,
            Corner::TopRight => Corner::BottomRight,
            Corner::BottomLeft => Corner::TopLeft,
            Corner::BottomRight => Corner::TopRight,
        };
        let mut out = self.clone();
        for p in &mut out.pads {
            (p.at, p.offset, p.turn, p.spoke_angle) =
                (point(&p.at), point(&p.offset), 0.0 - p.turn, 0.0 - p.spoke_angle);
            p.corners = p.corners.iter().map(corner).collect();
            p.shape = p.shape.iter().map(|rings| rings.iter().map(points).collect()).collect();
            p.copper = p.copper.iter().map(|n| other(n)).collect();
            p.mask = p.mask.iter().map(side).collect();
            p.paste = p.paste.iter().map(side).collect();
        }
        out.courtyard = self.courtyard.iter().map(|(k, v)| (other(k), v.iter().map(points).collect())).collect();
        for d in &mut out.drawings {
            let (what, on) = d.on.split_once(' ').unwrap_or((&d.on, ""));
            (d.on, d.path) = (format!("{what} {}", other(on)), points(&d.path));
        }
        for b in &mut out.bans {
            (b.path, b.layers) = (points(&b.path), b.layers.iter().map(|n| other(n)).collect());
        }
        out.edges = self.edges.iter().map(points).collect();
        out.unread.iter_mut().for_each(|u| u.2 = 0.0 - u.2);
        out
    }

    /// Put it on a layout. `net` gives the net of a pad. Lines of the board's edge that come with it are not joined to
    /// the layout's outline but returned.
    pub fn place(
        &self,
        layout: &mut Layout,
        name: &str,
        spot: &Spot,
        net: impl Fn(&Pad) -> String,
        margins: Margins,
    ) -> Vec<Vec<Point>> {
        let mirrored;
        let f = if spot.side == Side::Back {
            mirrored = self.flipped(&layout.layers);
            &mirrored
        } else {
            self
        };
        let to = |p: Point| {
            let q = turned(p, spot.turn);
            [spot.at[0] + q[0], spot.at[1] + q[1]]
        };
        let path = |p: &Vec<Point>| p.iter().map(|&p| to(p)).collect::<Vec<_>>();
        let id = |i: usize| format!("{name}/{i}");
        let with = |number: &str| {
            let of = f.pads.iter().enumerate().filter(|(_, p)| p.number == number);
            of.map(|(i, _)| id(i)).collect::<Vec<_>>()
        };
        let drawings: BTreeSet<String> = f
            .drawings
            .iter()
            .enumerate()
            .filter(|(_, d)| d.on.starts_with("copper"))
            .map(|(i, _)| format!("{name}/d{i}"))
            .collect();
        let tied: BTreeSet<String> = f.ties.iter().flatten().flat_map(|n| with(n)).collect();
        for (i, p) in f.pads.iter().enumerate() {
            let mut mates: BTreeSet<String> =
                f.ties.iter().filter(|g| g.contains(&p.number)).flatten().flat_map(|n| with(n)).collect();
            if !mates.is_empty() {
                mates.extend(drawings.iter().cloned());
            }
            if !p.number.is_empty() {
                mates.extend(with(&p.number));
            }
            let here = Pad { at: to(p.at), turn: p.turn + spot.turn, ..p.clone() };
            let (pad, net, shape, bore) = (format!("{name}.{}", p.number), net(p), here.outline(), here.hole());
            if let Some(bore) = &bore {
                layout.holes.push(Hole {
                    net: net.clone(),
                    shape: bore.clone(),
                    size: p.drill[0].min(p.drill[1]),
                    plated: p.plated,
                    name: pad.clone(),
                    id: id(i),
                    layers: (0..layout.layers.len()).collect(),
                    via: false,
                    slot: p.drill[0] != p.drill[1],
                    clearance: p.clearance,
                });
            }
            // (unless the drill takes all of it)
            if !bore.as_ref().is_some_and(|b| b.grown(1e-4).covers(&shape)) {
                let copper = Copper {
                    part: name.into(),
                    clearance: p.clearance,
                    joined: mates,
                    ring: bore.as_ref().filter(|_| p.plated).map(|b| here.ring(&shape, b)),
                    edge: p.edge,
                    join: Some(Join {
                        how: p.join.clone(),
                        gap: p.gap,
                        width: p.spoke,
                        angle: p.spoke_angle,
                        turn: here.turn,
                    }),
                    ..Copper::new(CopperKind::Pad, &net, 0, shape, &pad, &id(i))
                };
                for n in layout.layers_named(&p.copper) {
                    layout.copper.push(Copper { layer: n, ..copper.clone() });
                }
            }
            // (an opening of its own is drawn at the size it has)
            let own = p.copper.is_empty();
            let or = |v: Option<f64>, board: f64| if own { 0.0 } else { v.unwrap_or(board) };
            let mask = or(p.mask_margin, margins.mask);
            let (paste, ratio) = (or(p.paste_margin, margins.paste), or(p.paste_ratio, margins.paste_ratio));
            for (n, side) in [Side::Front, Side::Back].iter().enumerate() {
                if p.mask.contains(side) {
                    layout.mask[n].push(here.put(&here.drawn(mask, 0.0), p.offset));
                }
                if p.paste.contains(side) {
                    layout.paste[n].push(here.put(&here.drawn(paste, ratio), p.offset));
                }
            }
        }
        for (i, d) in f.drawings.iter().enumerate() {
            let (what, on) = d.on.split_once(' ').unwrap_or((&d.on, ""));
            if !["copper", "mask", "paste"].contains(&what) {
                continue;
            }
            let shape = d.shape(to);
            if shape.is_empty() {
                continue;
            }
            if what == "copper" {
                let copper = Copper {
                    part: name.into(),
                    joined: if tied.is_empty() { BTreeSet::new() } else { &tied | &drawings },
                    tie: !tied.is_empty(),
                    ..Copper::new(
                        CopperKind::Drawing,
                        "",
                        0,
                        shape,
                        format!("{name} drawing").trim(),
                        &format!("{name}/d{i}"),
                    )
                };
                for n in layout.layers_named(&[on]) {
                    layout.copper.push(Copper { layer: n, ..copper.clone() });
                }
            } else {
                let sheet = if what == "mask" { &mut layout.mask } else { &mut layout.paste };
                sheet[usize::from(on == "back")].push(shape.grown(d.margin));
            }
        }
        for b in &f.bans {
            layout.keepouts.push(Keepout {
                name: b.name.clone(),
                shape: Shape::polygon(&path(&b.path)),
                layers: layout.layers_named(&b.layers),
                bans: b.bans.clone(),
                id: name.into(),
            });
        }
        let yard = |side: &str| closed(&f.courtyard.get(side)?.iter().map(path).collect::<Vec<_>>());
        layout.parts.push(PartArea { name: name.into(), front: yard("front"), back: yard("back") });
        layout.unread.extend(f.unread.iter().map(|u| {
            let [x, y] = to([u.1, u.2]);
            Unread(u.0.clone(), x, y)
        }));
        f.edges.iter().map(path).collect()
    }
}

/// Give a layout the edge that the lines enclose, and note those that enclose nothing.
pub fn surround(layout: &mut Layout, lines: &[Vec<Point>]) {
    layout.outline = closed(lines);
    let strokes: Vec<Shape> = lines.iter().filter(|l| l.len() > 1).map(|l| Shape::stroke(l, 0.02)).collect();
    let mut left = Shape::union(&strokes);
    if let Some(board) = &layout.outline {
        let round = |r: &Ring| Shape::stroke(&r.iter().chain(r.first()).copied().collect::<Vec<_>>(), 0.08);
        left = left.difference(&Shape::union(&board.rings().map(round).collect::<Vec<_>>()));
    }
    for piece in left.pieces() {
        let [x, y] = piece.inner_point();
        layout.unread.push(Unread("a line of the board's edge that closes nothing".into(), x, y));
    }
}
