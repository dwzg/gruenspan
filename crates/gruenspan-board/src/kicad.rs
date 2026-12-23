//! Footprints out of KiCad's libraries: `.kicad_mod` files read once, then kept in the project as JSON.
//!
//! What is in the file and cannot be read ends up in [`Footprint::unread`], never silently nowhere.
use crate::footprint::{Ban, Corner, Drawing, Footprint, Pad, file_of};
use crate::layout::{CopperKind, Unread};
use crate::sexp::{Sexp, parse};
use crate::shape::{Point, Shape, arc, dist, steps, turned};
use gruenspan::design::Side;
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

fn num(node: &Sexp, key: &str) -> Option<f64> {
    node.find(key)?.num(1)
}

fn text<'a>(node: &'a Sexp, key: &str) -> &'a str {
    node.find(key).and_then(|n| n.text(1)).unwrap_or("")
}

fn point(node: &Sexp) -> Option<Point> {
    Some([node.num(1)?, node.num(2)?])
}

fn point_at(node: &Sexp, key: &str) -> Option<Point> {
    point(node.find(key)?)
}

/// The points of a (pts ...) list, arcs in it walked.
fn points(node: &Sexp) -> Vec<Point> {
    let mut out = vec![];
    for p in node.find("pts").map_or(&[][..], |p| p.items()) {
        match p.head() {
            Some("xy") => out.extend(point(p)),
            Some("arc") => {
                if let (Some(a), Some(m), Some(b)) = (point_at(p, "start"), point_at(p, "mid"), point_at(p, "end")) {
                    out.extend(arc(a, m, b));
                }
            }
            _ => {}
        }
    }
    out
}

/// Without digits that only come from drawing a curve.
fn tidy(path: Vec<Point>) -> Vec<Point> {
    path.into_iter().map(|p| p.map(|v| (v * 1e9).round() / 1e9 + 0.0)).collect()
}

/// The line of a drawn shape as points, or nothing for what is not a line (texts).
fn path(item: &Sexp) -> Option<Vec<Point>> {
    line(item).map(tidy)
}

fn line(item: &Sexp) -> Option<Vec<Point>> {
    let get = |k: &str| point_at(item, k);
    match item.head()?.split_once('_')?.1 {
        "line" => Some(vec![get("start")?, get("end")?]),
        "arc" => match get("mid") {
            Some(m) => Some(arc(get("start")?, m, get("end")?)),
            None => {
                // until KiCad 5: middle, one end, angle
                let (c, a, turn) = (get("start")?, get("end")?, num(item, "angle")?);
                let on = |k: f64| {
                    let q = turned([a[0] - c[0], a[1] - c[1]], -turn * k);
                    [c[0] + q[0], c[1] + q[1]]
                };
                Some(arc(a, on(0.5), on(1.0)))
            }
        },
        "rect" => {
            let ([a, b], [c, d]) = (get("start")?, get("end")?);
            Some(vec![[a, b], [c, b], [c, d], [a, d], [a, b]])
        }
        "circle" => {
            let ([x, y], end) = (get("center")?, get("end")?);
            let r = dist([x, y], end);
            let n = 4 * steps(r);
            let on = |k: usize| {
                let t = std::f64::consts::TAU * k as f64 / n as f64;
                [x + r * t.cos(), y + r * t.sin()]
            };
            Some((0..=n).map(on).collect())
        }
        "poly" => {
            let mut out = points(item);
            out.extend(out.first().copied());
            Some(out)
        }
        "curve" => {
            let [a, b, c, d] = points(item)[..] else { return None };
            let on = |t: f64| {
                [0, 1].map(|i| {
                    let s = 1.0 - t;
                    a[i] * s.powi(3) + 3.0 * b[i] * t * s * s + 3.0 * c[i] * t * t * s + d[i] * t.powi(3)
                })
            };
            Some((0..=64).map(|k| on(k as f64 / 64.0)).collect())
        }
        _ => None,
    }
}

/// Line width of a drawn shape, and whether it is filled.
fn pen(item: &Sexp) -> (f64, bool) {
    let width = item.find("stroke").map_or(num(item, "width"), |s| num(s, "width")).unwrap_or(0.0);
    let fill = item.find("fill").and_then(|f| match f.items().get(1)? {
        inner @ Sexp::List(_) => inner.text(1),
        _ => f.text(1),
    });
    (width, matches!(fill, Some("yes" | "solid")))
}

/// Copper layers as [`Pad::copper`] has them, and the names of the other layers of an item.
fn on(item: &Sexp) -> (Vec<String>, BTreeSet<String>) {
    let (mut cu, mut rest) = (BTreeSet::new(), BTreeSet::new());
    for n in item.find("layers").or(item.find("layer")).map_or(vec![], |l| l.words()) {
        match n {
            "*.Cu" => cu.extend(["front", "inner", "back"].map(String::from)),
            "F&B.Cu" => cu.extend(["front", "back"].map(String::from)),
            "F.Cu" => _ = cu.insert("front".into()),
            "B.Cu" => _ = cu.insert("back".into()),
            n if n.ends_with(".Cu") => _ = cu.insert(n.into()),
            n if n.starts_with("*.") => rest.extend([format!("F{}", &n[1..]), format!("B{}", &n[1..])]),
            n => _ = rest.insert(n.into()),
        }
    }
    if (1..=30).all(|k| cu.contains(&format!("In{k}.Cu"))) {
        // a library lists all there can be
        cu.retain(|n| !n.starts_with("In"));
        cu.insert("inner".into());
    }
    let mut cu: Vec<String> = cu.into_iter().collect();
    cu.sort_by_key(|n| (n != "front", n == "back", n.clone()));
    (cu, rest)
}

fn sides(names: &BTreeSet<String>, kind: &str) -> Vec<Side> {
    let there = |s: &str| names.contains(&format!("{s}.{kind}"));
    [("F", Side::Front), ("B", Side::Back)].into_iter().filter(|(s, _)| there(s)).map(|(_, side)| side).collect()
}

fn id(item: &Sexp) -> String {
    let id = text(item, "uuid");
    if id.is_empty() { text(item, "tstamp") } else { id }.into()
}

fn pad(p: &Sexp, footprint: &Sexp) -> Result<Pad, String> {
    let number = p.text(1).unwrap_or("");
    let lacks = |what: &str| format!("pad {number}: no {what}");
    let (kind, form) = (p.text(2).unwrap_or(""), p.text(3).unwrap_or(""));
    let at = p.find("at").ok_or_else(|| lacks("place"))?;
    let mut size = point_at(p, "size").ok_or_else(|| lacks("size"))?;
    if form == "circle" {
        size[1] = size[0];
    }
    let (cu, rest) = on(p);
    let mut out = Pad::new(number, point(at).ok_or_else(|| lacks("place"))?, size);
    (out.turn, out.copper, out.id) = (at.num(3).unwrap_or(0.0), cu, id(p));
    (out.mask, out.paste) = (sides(&rest, "Mask"), sides(&rest, "Paste"));
    if let Some(drill) = p.find("drill") {
        let sizes: Vec<f64> = (1..drill.items().len()).filter_map(|i| drill.num(i)).collect();
        if let Some(&first) = sizes.first() {
            let oval = drill.text(1) == Some("oval") && sizes.len() > 1;
            out.drill = vec![first, if oval { sizes[1] } else { first }];
            out.plated = kind != "np_thru_hole";
        }
        out.offset = point_at(drill, "offset").unwrap_or_default();
    }
    let ([w, h], least) = (size, size[0].min(size[1]));
    let square = p.find("options").is_some_and(|o| text(o, "anchor") == "rect");
    match form {
        "circle" | "oval" => out.radius = least / 2.0,
        "roundrect" => {
            out.radius = num(p, "roundrect_rratio").unwrap_or(0.0) * least;
            for c in p.find("chamfer").map_or(vec![], |c| c.words()) {
                out.corners.push(match c {
                    "top_left" => Corner::TopLeft,
                    "top_right" => Corner::TopRight,
                    "bottom_left" => Corner::BottomLeft,
                    "bottom_right" => Corner::BottomRight,
                    c => return Err(format!("pad {number}: no corner is called {c}")),
                });
            }
            if !out.corners.is_empty() {
                out.cut = num(p, "chamfer_ratio").unwrap_or(0.0) * least;
            }
        }
        "trapezoid" => {
            let [dy, dx] = point_at(p, "rect_delta").unwrap_or_default().map(|v| v / 2.0);
            let (w, h) = (w / 2.0, h / 2.0);
            out.sharp = true; // it rounds other shapes
            out.shape = vec![vec![vec![[-w - dx, h + dy], [w + dx, h - dy], [w - dx, -h + dy], [-w + dx, -h - dy]]]];
        }
        "custom" => {
            let anchor =
                if square { Shape::rect(-w / 2.0, -h / 2.0, w / 2.0, h / 2.0) } else { Shape::disc([0.0; 2], w / 2.0) };
            let mut parts = vec![anchor];
            for d in p.find("primitives").map_or(&[][..], |p| p.items()) {
                if let Some(path) = path(d) {
                    let (width, fill) = pen(d);
                    parts.push(Shape::stroke(&path, width));
                    if fill && path.len() > 3 {
                        parts.push(Shape::polygon(&path));
                    }
                }
            }
            out.shape = Shape::union(&parts).parts().to_vec();
        }
        "rect" => {}
        form => return Err(format!("pad {number}: its shape {form} is not known")),
    }
    let either = |key: &str| num(p, key).or(num(footprint, key));
    out.clearance = either("clearance");
    out.mask_margin = either("solder_mask_margin");
    out.paste_margin = either("solder_paste_margin");
    out.paste_ratio = either("solder_paste_margin_ratio").or(num(footprint, "solder_paste_ratio"));
    let how = either("zone_connect").map(|n| ["none", "spokes", "solid", "plated"].get(n as usize).copied());
    out.join = how.flatten().map(String::from);
    out.gap = num(p, "thermal_gap");
    out.spoke = num(p, "thermal_bridge_width").or(num(p, "thermal_width"));
    let round = form == "circle" || form == "custom" && !square;
    let angle = num(p, "thermal_bridge_angle").unwrap_or(if round { 45.0 } else { 90.0 });
    // (it turns these the other way)
    out.spoke_angle = if form == "circle" || form == "oval" && w == h { -angle } else { angle };
    out.edge = text(p, "property") == "pad_prop_castellated";
    Ok(out)
}

/// The footprint in the text of a `.kicad_mod` file.
pub fn footprint(source: &str, name: &str) -> Result<Footprint, String> {
    let root = parse(source)?;
    if !matches!(root.head(), Some("footprint" | "module")) {
        return Err("not a footprint".into());
    }
    let mut f = Footprint { name: name.into(), text: text(&root, "descr").into(), ..Footprint::default() };
    let words = |key: &str| root.find(key).map_or(vec![], |a| a.words());
    f.flags = words("attr").into_iter().map(String::from).collect();
    f.ties =
        words("net_tie_pad_groups").iter().map(|g| g.replace(' ', "").split(',').map(String::from).collect()).collect();
    let mut lost = |what: String, d: &Sexp| {
        let [x, y] = point_at(d, "at").or(point_at(d, "start")).unwrap_or_default();
        f.unread.push(Unread(what, x, y));
    };
    for p in root.all("pad") {
        if p.find("padstack").is_some() {
            lost(format!("a pad with a shape of its own per layer ({})", p.text(1).unwrap_or("")), p);
        }
        f.pads.push(pad(p, &root)?);
    }
    for d in root.items() {
        let Some(head) = d.head().filter(|h| ["fp_", "property", "image", "barcode"].iter().any(|k| h.starts_with(k)))
        else {
            continue;
        };
        let (cu, rest) = on(d);
        let line = head.starts_with("fp_") && !head.starts_with("fp_text");
        let Some(path) = path(d).filter(|_| line) else {
            if text(d, "hide") != "yes" {
                let reached = [
                    (!cu.is_empty(), "copper"),
                    (!sides(&rest, "Mask").is_empty(), "the mask"),
                    (!sides(&rest, "Paste").is_empty(), "the paste"),
                ];
                for (_, what) in reached.iter().filter(|r| r.0) {
                    lost(format!("text or picture on {what}"), d);
                }
            }
            continue;
        };
        if rest.contains("Margin") {
            lost("a line on the Margin layer".into(), d);
        }
        if rest.contains("Edge.Cuts") {
            f.edges.push(path.clone());
        }
        for side in sides(&rest, "CrtYd") {
            f.courtyard.entry(side.name().into()).or_default().push(path.clone());
        }
        let (width, fill) = pen(d);
        let mut places: Vec<String> = cu.iter().map(|n| format!("copper {n}")).collect();
        for (what, layer) in [("mask", "Mask"), ("paste", "Paste"), ("silk", "SilkS"), ("fab", "Fab")] {
            places.extend(sides(&rest, layer).iter().map(|s| format!("{what} {}", s.name())));
        }
        for on in places {
            let margin = if on.starts_with("mask") { num(d, "solder_mask_margin").unwrap_or(0.0) } else { 0.0 };
            f.drawings.push(Drawing { on, path: path.clone(), width, fill, margin, id: id(d) });
        }
    }
    for z in root.all("zone") {
        let Some(keepout) = z.find("keepout") else {
            f.unread.push(Unread("a pour that comes with the part".into(), 0.0, 0.0));
            continue;
        };
        let bans: Vec<CopperKind> = [
            ("tracks", CopperKind::Track),
            ("vias", CopperKind::Via),
            ("pads", CopperKind::Pad),
            ("copperpour", CopperKind::Pour),
        ]
        .into_iter()
        .filter(|(k, _)| text(keepout, k) == "not_allowed")
        .map(|(_, v)| v)
        .collect();
        for area in z.all("polygon") {
            f.bans.push(Ban { path: points(area), layers: on(z).0, bans: bans.clone(), name: text(z, "name").into() });
        }
    }
    let trimmed = |p: &Sexp| text(p, "remove_unused_layers") == "yes" || p.words().contains(&"remove_unused_layers");
    if root.all("pad").any(trimmed) {
        f.unread.push(Unread("pads to be without rings where nothing joins them: the rings stay".into(), 0.0, 0.0));
    }
    let sum: String = Sha256::digest(source.as_bytes()).iter().map(|b| format!("{b:02x}")).collect();
    f.source.extend([("from".into(), name.into()), ("sha256".into(), sum)]);
    let made: Vec<&str> =
        [text(&root, "generator"), text(&root, "generator_version")].into_iter().filter(|t| !t.is_empty()).collect();
    if !made.is_empty() {
        f.source.insert("made by".into(), made.join(" "));
    }
    Ok(f)
}

/// The footprint "library:name" from the project's folder. If it is not there yet it is read from the first of the
/// `libraries` (folders of .pretty folders) that has it, and written there. What is in the project stays as it is,
/// whatever becomes of the library.
pub fn take(folder: &Path, name: &str, libraries: &[PathBuf]) -> Result<Footprint, String> {
    let path = file_of(folder, name);
    if !path.exists() {
        let (library, own) =
            name.split_once(':').ok_or_else(|| format!("{name}: not a name like library:footprint"))?;
        let places: Vec<PathBuf> =
            libraries.iter().map(|l| l.join(format!("{library}.pretty")).join(format!("{own}.kicad_mod"))).collect();
        let source = places.iter().find(|p| p.exists()).ok_or_else(|| {
            let all: Vec<_> = libraries.iter().map(|l| l.display().to_string()).collect();
            format!(
                "{name}: not in {}",
                if all.is_empty() { "any library: none was given".into() } else { all.join(", ") }
            )
        })?;
        let say = |e: String| format!("{}: {e}", source.display());
        let made = footprint(&std::fs::read_to_string(source).map_err(|e| say(e.to_string()))?, name).map_err(say)?;
        let say = |e: std::io::Error| format!("{}: {e}", path.display());
        std::fs::create_dir_all(path.parent().expect("the file is in a folder")).map_err(say)?;
        std::fs::write(&path, made.to_json()).map_err(say)?;
    }
    Footprint::load(folder, name)
}
