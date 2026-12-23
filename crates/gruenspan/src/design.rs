//! The board as it is meant to be: parts, nets, rules and requirements, and no geometry but what is fixed. One JSON
//! file, the same as Leiterbahn's designs of format 1, so its placer, router and checker can take it.
//!
//! Lengths are millimetres. The board's top left corner is (0, 0), x to the right, y down, seen from the front.
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

pub const FORMAT: u32 = 1;
pub type Point = [f64; 2];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Side {
    #[default]
    Front,
    Back,
}

impl Side {
    pub fn name(self) -> &'static str {
        match self {
            Side::Front => "front",
            Side::Back => "back",
        }
    }
}

macro_rules! tables {
    ($($(#[$doc:meta])* struct $name:ident { $($(#[$field_doc:meta])* $field:ident : $type:ty = $default:expr),+ $(,)? })*) => {$(
        $(#[$doc])*
        #[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
        #[serde(default, deny_unknown_fields)]
        pub struct $name { $($(#[$field_doc])* pub $field: $type),+ }
        impl Default for $name {
            fn default() -> Self { $name { $($field: $default),+ } }
        }
    )*};
}

fn all_layers() -> Vec<String> {
    vec!["front".into(), "inner".into(), "back".into()]
}

tables! {
    /// The board's edge: a rectangle, or lines, or both.
    struct Edge {
        /// Width and height of a rectangle whose top left corner is (0, 0).
        size: Option<Point> = None,
        /// Of its corners.
        radius: f64 = 0.0,
        /// Further lines of the edge. Closed ones inside another are cut out.
        lines: Vec<Vec<Point>> = vec![],
    }

    /// What the manufacturer can make. Nothing on the board may be less; 0 asks for nothing.
    struct Limits {
        clearance: f64 = 0.0,
        track: f64 = 0.0,
        /// Diameter.
        via: f64 = 0.0,
        /// Copper round a plated hole.
        ring: f64 = 0.0,
        drill: f64 = 0.0,
        /// Copper to the board's edge.
        edge: f64 = 0.0,
        /// Copper to a hole of another net.
        hole: f64 = 0.0,
        hole_to_hole: f64 = 0.0,
    }

    /// What holds for every net that says nothing else.
    struct Usual {
        clearance: f64 = 0.2,
        track: f64 = 0.2,
        /// Diameter and hole.
        via: Point = [0.6, 0.3],
    }

    /// How much larger than a pad its opening is, on each side, where its footprint says nothing.
    struct Openings {
        mask: f64 = 0.0,
        paste: f64 = 0.0,
        paste_ratio: f64 = 0.0,
    }

    /// What the pins of a part are, by their numbers: name and type.
    struct Kind {
        pins: BTreeMap<String, (String, String)> = BTreeMap::new(),
        footprint: String = String::new(),
        text: String = String::new(),
        source: BTreeMap<String, String> = BTreeMap::new(),
    }

    /// Where a part is: its footprint's origin, degrees anticlockwise seen from the front.
    struct Spot {
        at: Point = [0.0, 0.0],
        turn: f64 = 0.0,
        side: Side = Side::Front,
    }

    /// One part on the board.
    struct Component {
        /// library:name
        footprint: String = String::new(),
        /// In `kinds`; a part without pins has none.
        kind: String = String::new(),
        value: String = String::new(),
        /// Only where something outside the board demands it.
        fixed: Option<Spot> = None,
        /// Where it may be; nothing: on either side.
        side: Option<Side> = None,
        fitted: bool = true,
        by_hand: bool = false,
        fields: BTreeMap<String, String> = BTreeMap::new(),
    }

    /// Pads that are joined, as "U1.3".
    struct Net {
        pads: Vec<String> = vec![],
        track: Option<f64> = None,
        clearance: Option<f64> = None,
        via: Option<Point> = None,
    }

    /// Two nets that run side by side and may come nearer to each other than to the rest.
    struct Pair {
        nets: (String, String) = Default::default(),
        gap: f64 = 0.0,
    }

    /// An area filled with the copper of a net, round everything else in it.
    struct Fill {
        net: String = String::new(),
        layers: Vec<String> = all_layers(),
        /// Its corners; nothing: the whole board.
        area: Option<Vec<Point>> = None,
        clearance: f64 = 0.0,
        /// No neck of it is narrower.
        least: f64 = 0.2,
        /// To pads of its net: spokes, solid, none, or plated (spokes to plated holes, solid to the rest).
        join: String = "spokes".into(),
        gap: f64 = 0.3,
        spoke: f64 = 0.3,
        rank: i32 = 0,
        corner: String = String::new(),
        radius: f64 = 0.0,
        /// Keep pieces joined to no pad from this size on, in mm2.
        islands: Option<f64> = None,
        name: String = String::new(),
        /// Vias that join the net's fills on several layers, about this far apart.
        stitch: Option<f64> = None,
    }

    /// An area that stays free of some kinds of copper: track, via, pad, pour.
    struct Area {
        area: Vec<Point> = vec![],
        layers: Vec<String> = all_layers(),
        bans: Vec<String> = vec!["track".into(), "via".into(), "pour".into()],
        name: String = String::new(),
    }

    /// How the print looks.
    struct Silk {
        size: f64 = 1.0,
        line: f64 = 0.15,
        gap: f64 = 0.15,
        references: bool = true,
    }

    /// A text on the board: at a place, or beside a part or pad.
    struct Text {
        text: String = String::new(),
        by: String = String::new(),
        at: Option<Point> = None,
        side: Side = Side::Front,
        turn: f64 = 0.0,
        align: String = "center".into(),
        size: Option<f64> = None,
        line: Option<f64> = None,
    }

    /// What the files for the assembler need beyond the board.
    struct Assembly {
        /// The field of a part that has the supplier's number.
        number: String = "LCSC".into(),
        /// By footprint: degrees by which the assembler's model of it is turned from ours.
        turns: BTreeMap<String, f64> = BTreeMap::new(),
    }

    /// Something that must be true of the finished board. [`rule`](crate::rule) says what the kinds mean.
    struct Requirement {
        kind: String = String::new(),
        why: String = String::new(),
        of: Vec<String> = vec![],
        to: Vec<String> = vec![],
        limit: Option<f64> = None,
        vias: u32 = 0,
        layers: Vec<String> = vec!["front".into()],
        text: String = String::new(),
    }

    /// A board as it is meant to be.
    struct Design {
        format: u32 = FORMAT,
        name: String = String::new(),
        edge: Edge = Edge::default(),
        layers: Vec<String> = vec!["F.Cu".into(), "B.Cu".into()],
        limits: Limits = Limits::default(),
        usual: Usual = Usual::default(),
        openings: Openings = Openings::default(),
        kinds: BTreeMap<String, Kind> = BTreeMap::new(),
        parts: BTreeMap<String, Component> = BTreeMap::new(),
        nets: BTreeMap<String, Net> = BTreeMap::new(),
        /// Pads that are joined to nothing on purpose.
        open: Vec<String> = vec![],
        pairs: Vec<Pair> = vec![],
        fills: Vec<Fill> = vec![],
        areas: Vec<Area> = vec![],
        silk: Silk = Silk::default(),
        texts: Vec<Text> = vec![],
        assembly: Assembly = Assembly::default(),
        requirements: Vec<Requirement> = vec![],
    }
}

/// The corners of a rectangle.
pub fn rectangle(x0: f64, y0: f64, x1: f64, y1: f64) -> Vec<Point> {
    vec![[x0, y0], [x1, y0], [x1, y1], [x0, y1]]
}

/// Without what says no more than the default.
fn bare(value: Value, usual: &Value) -> Value {
    match (value, usual) {
        (Value::Object(all), Value::Object(usual)) => {
            Value::Object(all.into_iter().filter(|(k, v)| usual.get(k) != Some(v)).collect())
        }
        (value, _) => value,
    }
}

impl Design {
    pub fn new(name: &str) -> Self {
        Design { name: name.into(), ..Design::default() }
    }

    /// As JSON, one line for each part, net and requirement, without what says no more than the default.
    pub fn to_json(&self) -> String {
        fn value<T: Serialize>(v: &T) -> Value {
            serde_json::to_value(v).expect("tables of texts and numbers")
        }
        let Value::Object(all) = value(self) else { unreachable!("a struct is an object") };
        let usual = value(&Design::default());
        let of = |key: &str| match key {
            "edge" => value(&Edge::default()),
            "limits" => value(&Limits::default()),
            "usual" => value(&Usual::default()),
            "openings" => value(&Openings::default()),
            "kinds" => value(&Kind::default()),
            "parts" => value(&Component::default()),
            "nets" => value(&Net::default()),
            "fills" => value(&Fill::default()),
            "areas" => value(&Area::default()),
            "silk" => value(&Silk::default()),
            "texts" => value(&Text::default()),
            "assembly" => value(&Assembly::default()),
            "requirements" => value(&Requirement::default()),
            _ => Value::Null,
        };
        let mut lines = vec![];
        for (key, v) in all {
            if key != "format" && usual.get(&key) == Some(&v) {
                continue;
            }
            let own = of(&key);
            let text = match v {
                Value::Object(m) if ["kinds", "parts", "nets"].contains(&key.as_str()) => {
                    let rows: Vec<_> =
                        m.into_iter().map(|(n, x)| format!("  {}: {}", Value::from(n), bare(x, &own))).collect();
                    format!("{{\n{}\n }}", rows.join(",\n"))
                }
                Value::Array(a) if a.iter().all(Value::is_object) => {
                    let rows: Vec<_> = a.into_iter().map(|x| format!("  {}", bare(x, &own))).collect();
                    format!("[\n{}\n ]", rows.join(",\n"))
                }
                v => bare(v, &own).to_string(),
            };
            lines.push(format!(" {}: {text}", Value::from(key)));
        }
        format!("{{\n{}\n}}\n", lines.join(",\n"))
    }

    pub fn from_json(text: &str) -> Result<Self, String> {
        let design: Design = serde_json::from_str(text).map_err(|e| e.to_string())?;
        if design.format == FORMAT { Ok(design) } else { Err(format!("format {}, not {FORMAT}", design.format)) }
    }
}
