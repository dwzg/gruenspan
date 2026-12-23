//! The files: that they hold what was checked, and what a machine needs to place the parts.
use gruenspan::design::{Component, Design, Fill, Net, Side, Spot, Text};
use gruenspan_board::board::{Footprints, Routed, Track, Via, finished};
use gruenspan_board::footprint::{Footprint, Pad};
use gruenspan_board::layout::Layout;
use gruenspan_board::shape::{Point, Shape};
use gruenspan_fab::{assembly, clear, files, gerber, write};
use std::collections::BTreeMap;
use std::path::Path;

fn prints() -> Footprints {
    let two = vec![Pad::new("1", [-1.0, 0.0], [1.0, 1.0]), Pad::new("2", [1.0, 0.0], [1.0, 1.0])];
    let yard = vec![[-1.8, -0.8], [1.8, -0.8], [1.8, 0.8], [-1.8, 0.8], [-1.8, -0.8]];
    let courtyard = BTreeMap::from([("front".into(), vec![yard])]);
    let hole = |number: &str, x: f64, drill: [f64; 2], plated: bool| Pad {
        radius: 0.5,
        drill: drill.into(),
        plated,
        copper: if plated { vec!["front".into(), "inner".into(), "back".into()] } else { vec![] },
        mask: vec![Side::Front, Side::Back],
        paste: vec![],
        ..Pad::new(number, [x, 0.0], [1.2, 2.0])
    };
    let pins = vec![hole("1", 0.0, [0.6, 1.4], true), hole("", 3.0, [0.9, 0.9], false)];
    let print =
        |name: &str, pads| Footprint { name: name.into(), pads, courtyard: courtyard.clone(), ..Footprint::default() };
    BTreeMap::from([("Lib:Two".into(), print("Lib:Two", two)), ("Lib:Pin".into(), print("Lib:Pin", pins))])
}

fn part(d: &mut Design, name: &str, at: Point, turn: f64, number: &str) {
    let fields = if number.is_empty() { BTreeMap::new() } else { BTreeMap::from([("LCSC".into(), number.into())]) };
    let fixed = Some(Spot { at, turn, ..Spot::default() });
    let new = Component { footprint: "Lib:Two".into(), value: "1k".into(), fixed, fields, ..Component::default() };
    d.parts.insert(name.into(), new);
}

/// Four layers with a fill, tracks, vias, a slot, a hole without copper and a text.
fn board() -> (Design, Layout) {
    let mut d = Design::new("t");
    d.edge.size = Some([20.0, 10.0]);
    d.edge.radius = 1.0;
    d.layers = ["F.Cu", "In1.Cu", "In2.Cu", "B.Cu"].map(String::from).into();
    d.limits.edge = 0.3;
    part(&mut d, "A", [4.0, 2.0], 0.0, "C1");
    part(&mut d, "J", [10.0, 6.0], 30.0, "");
    d.parts.get_mut("J").unwrap().footprint = "Lib:Pin".into();
    d.nets.insert("G".into(), Net { pads: vec!["A.1".into()], ..Net::default() });
    d.nets.insert("X".into(), Net { pads: vec!["A.2".into(), "J.1".into()], ..Net::default() });
    d.fills.push(Fill { net: "G".into(), islands: Some(0.1), ..Fill::default() });
    d.texts.push(Text { text: "8%".into(), at: Some([16.0, 3.0]), side: Side::Back, ..Text::default() });
    let mut r = Routed::new("t");
    let track =
        |layer: &str, width, path: &[Point]| Track { net: "X".into(), layer: layer.into(), width, path: path.into() };
    r.tracks = vec![
        track("F.Cu", 0.2, &[[5.0, 2.0], [7.0, 2.0]]),
        track("B.Cu", 0.35, &[[7.0, 2.0], [8.0, 6.0], [10.0, 6.0]]),
    ];
    r.vias = vec![Via { net: "X".into(), at: [7.0, 2.0], size: 0.6, drill: 0.3, stitch: false }];
    let layout = finished(&d, &prints(), &r).unwrap().0;
    (d, layout)
}

/// What a Gerber file draws, y down again: read as the format says, by nothing the writer uses.
fn drawn(text: &str) -> Shape {
    let (mut got, mut pens, mut pen) = (Shape::default(), BTreeMap::new(), 0.0);
    let (mut dark, mut region, mut at): (bool, Option<Vec<Point>>, Point) = (true, None, [0.0; 2]);
    for line in text.lines() {
        let mut add = |s: Shape| got = if dark { Shape::union([&got, &s]) } else { got.difference(&s) };
        if let Some((n, width)) = line.strip_prefix("%ADD").and_then(|l| l.strip_suffix("*%")?.split_once("C,")) {
            pens.insert(n.to_string(), width.parse::<f64>().unwrap());
        } else if line == "%LPD*%" || line == "%LPC*%" {
            dark = line == "%LPD*%";
        } else if line == "G36*" {
            region = Some(vec![]);
        } else if line == "G37*" {
            add(Shape::polygon(&region.take().unwrap()));
        } else if let Some(n) = line.strip_prefix('D') {
            pen = pens[n.trim_end_matches('*')];
        } else if let Some(l) = line.strip_prefix('X') {
            let (xy, how) = l.trim_end_matches('*').split_at(l.len() - 4);
            let (x, y) = xy.split_once('Y').unwrap();
            let to = [x.parse::<f64>().unwrap() / 1e6, -y.parse::<f64>().unwrap() / 1e6];
            match (&mut region, how) {
                (Some(ring), _) => ring.push(to),
                (None, "D01") => add(Shape::stroke(&[at, to], pen)),
                (None, "D03") => add(Shape::disc(to, pen / 2.0)),
                (None, how) => assert_eq!(how, "D02"),
            }
            at = to;
        } else {
            assert!(["%TF", "%FS", "%MO", "G01", "M02"].contains(&&line[..3]), "{line}");
        }
    }
    got
}

/// Nowhere more than about a micrometre apart?
fn same(a: &Shape, b: &Shape) -> bool {
    a.difference(&b.grown(0.0015)).is_empty() && b.difference(&a.grown(0.0015)).is_empty()
}

#[test]
fn gerbers_draw_what_was_checked() {
    let (_, l) = board();
    let made = gerber::files(&l).unwrap();
    for (n, name) in ["F_Cu", "In1_Cu", "In2_Cu", "B_Cu"].iter().enumerate() {
        let there = Shape::union(l.copper.iter().filter(|c| c.layer == n).map(|c| &c.shape));
        let text = &made[&format!("{name}.gbr")];
        assert!(there.area() > 100.0 && there.rings().count() > 1);
        assert!(same(&drawn(text), &there), "{name}");
        let side = ["Top", "Inr", "Inr", "Bot"][n];
        assert!(text.contains(&format!("%TF.FileFunction,Copper,L{},{side}*%", n + 1)));
    }
    for (n, side) in ["F", "B"].iter().enumerate() {
        for (what, shapes) in [("Mask", &l.mask[n]), ("Paste", &l.paste[n])] {
            assert!(same(&drawn(&made[&format!("{side}_{what}.gbr")]), &Shape::union(shapes)), "{side} {what}");
        }
    }
    assert!(same(&drawn(&made["B_Silkscreen.gbr"]), &Shape::union(&l.silk.as_ref().unwrap()[1])));
    assert!(!made.contains_key("F_Silkscreen.gbr")); // nothing is printed there
    let edge = drawn(&made["Edge_Cuts.gbr"]).bounds();
    assert!(edge.iter().zip([-0.05, -0.05, 20.05, 10.05]).all(|(a, b)| (a - b).abs() < 1e-6), "{edge:?}");
}

/// What stands in the opening of a fill is not cleared with it, however deep.
#[test]
fn copper_in_an_opening_is_still_there() {
    let mut l = board().1;
    let ring = |r: f64| Shape::disc([10.0, 5.0], r).difference(&Shape::disc([10.0, 5.0], r - 0.5));
    let rings: Vec<Shape> = [1.0, 4.0, 2.5].map(ring).into();
    l.paste[0] = [rings, vec![Shape::disc([10.0, 5.0], 0.2)]].concat();
    assert!(same(&drawn(&gerber::files(&l).unwrap()["F_Paste.gbr"]), &Shape::union(&l.paste[0])));
}

#[test]
fn holes_are_drilled_where_they_are() {
    let made = gerber::files(&board().1).unwrap();
    let (pth, npth) = (&made["PTH.drl"], &made["NPTH.drl"]);
    assert!(pth.contains("T1C0.3000\nT2C0.6000\n") && pth.contains("T1\nX7.0000Y-2.0000\n"));
    // the slot of 0.6 by 1.4 at 10, 6, turned by 30 degrees: the drill's middle goes 0.4 up and down from there
    let slot = pth.lines().find(|l| l.contains("G85")).unwrap();
    let mut ends: Vec<Vec<f64>> =
        slot.split("G85").map(|p| p[1..].split('Y').map(|v| v.parse().unwrap()).collect()).collect();
    ends.sort_by(|a, b| a[0].total_cmp(&b[0]));
    let want = [[9.8, -5.6536], [10.2, -6.3464]];
    let far = ends.iter().flatten().zip(want.iter().flatten()).map(|(a, b): (&f64, &f64)| (a - b).abs());
    assert!(far.fold(0.0, f64::max) < 0.0002, "{slot}");
    assert!(pth.contains("FileFunction,Plated,1,4,PTH") && npth.contains("FileFunction,NonPlated,1,4,NPTH"));
    assert!(npth.contains("T1C0.9000") && npth.matches("\nX").count() == 1);
}

#[test]
fn no_files_without_an_outline() {
    let (d, mut l) = board();
    l.outline = None;
    assert!(files(&d, &BTreeMap::new(), &l).unwrap_err().contains("outline"));
}

#[test]
fn parts_list_and_placement_hold_what_a_machine_places() {
    let mut d = Design::new("t");
    part(&mut d, "R10", [3.0, 2.0], 0.0, "C1");
    part(&mut d, "R2", [9.0, 2.0], 90.0, "C1");
    part(&mut d, "C1", [15.0, 5.0], 270.0, "C2");
    part(&mut d, "J1", [3.0, 7.0], 0.0, "");
    part(&mut d, "X1", [9.0, 7.0], 0.0, "C3");
    part(&mut d, "Q1", [15.0, 8.5], 0.0, "");
    let of = |d: &mut Design, name: &str, change: fn(&mut Component)| change(d.parts.get_mut(name).unwrap());
    of(&mut d, "C1", |p| {
        p.value = "1u, \"X7R\"".into();
        p.fixed.as_mut().unwrap().side = Side::Back;
    });
    of(&mut d, "J1", |p| p.by_hand = true);
    of(&mut d, "X1", |p| p.fitted = false);
    // (this one was placed, not fixed)
    let spots = BTreeMap::from([("R2".to_string(), d.parts.get_mut("R2").unwrap().fixed.take().unwrap())]);
    d.assembly.turns.insert("Lib:Two".into(), 180.0);
    let head = "Comment,Designator,Footprint,LCSC Part #\n";
    assert_eq!(assembly::bom(&d), format!("{head}\"1u, \"\"X7R\"\"\",C1,Two,C2\n1k,\"R2,R10\",Two,C1\n"));
    let rows = "C1,15.0000mm,-5.0000mm,Bottom,90\nR2,9.0000mm,-2.0000mm,Top,270\nR10,3.0000mm,-2.0000mm,Top,180\n";
    assert_eq!(assembly::placement(&d, &spots), format!("Designator,Mid X,Mid Y,Layer,Rotation\n{rows}"));
    assert_eq!(assembly::numberless(&d), ["Q1"]); // and not J1, which is by hand
    d.parts.retain(|n, _| n == "Q1");
    assert_eq!(assembly::numberless(&d), [""; 0]); // nobody asked for a parts list
}

#[test]
fn the_drawing_has_every_part_on_its_side() {
    let mut d = Design::new("a <b>");
    d.edge.size = Some([20.0, 10.0]);
    part(&mut d, "A", [5.0, 5.0], 0.0, "");
    part(&mut d, "B", [19.0, 5.0], 0.0, "");
    let b = d.parts.get_mut("B").unwrap();
    b.fitted = false;
    b.fixed.as_mut().unwrap().side = Side::Back;
    let layout = finished(&d, &prints(), &Routed::new("t")).unwrap().0;
    let [front, back] = [Side::Front, Side::Back].map(|s| assembly::drawing(&d, &BTreeMap::new(), &layout, s));
    let count = |text: &str, what: &str| text.matches(what).count();
    assert_eq!(
        [count(&front, "class=\"part\""), count(&front, "class=\"pad one\""), count(&front, "part out")],
        [1, 1, 0]
    );
    assert_eq!([count(&back, "class=\"part\""), count(&back, "class=\"part out\"")], [0, 1]);
    assert!(front.contains("<title>a b, front</title>") && front.contains("viewBox=\"-1 -1 22 12\""));
    let x: f64 = back.split("part out\" d=\"M").nth(1).unwrap().split(' ').next().unwrap().parse().unwrap();
    assert!((-0.81..2.81).contains(&x), "{x}");
    // at 19 of 20, seen from behind: at 1, and 0.8 mm over the edge, which is to be seen as well
    assert!(back.contains("viewBox=\"-1.8 -1 22.8 12\""), "{}", &back[..200]);
}

#[test]
fn the_same_board_gives_the_same_files_and_old_ones_go() {
    let (mut d, layout) = board();
    let made = files(&d, &BTreeMap::new(), &layout).unwrap();
    assert_eq!(made, files(&d, &BTreeMap::new(), &board().1).unwrap());
    for name in ["t-gerbers.zip", "t-bom.csv", "t-placement.csv", "t-assembly-front.svg", "t-In1_Cu.gbr", "t-NPTH.drl"]
    {
        assert!(made.contains_key(name), "{name}");
    }
    let mut pack = zip::ZipArchive::new(std::io::Cursor::new(&made["t-gerbers.zip"])).unwrap();
    assert_eq!(pack.len(), made.keys().filter(|n| n.ends_with(".gbr") || n.ends_with(".drl")).count());
    let mut text = vec![];
    std::io::copy(&mut pack.by_name("t-F_Cu.gbr").unwrap(), &mut text).unwrap();
    assert_eq!(text, made["t-F_Cu.gbr"]);

    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join("fab");
    std::fs::create_dir_all(&folder).unwrap();
    for other in ["t-old.gbr", "t-notes.txt", "other-F_Cu.gbr"] {
        std::fs::write(folder.join(other), "").unwrap();
    }
    write(&d, &made, &folder).unwrap();
    let there = |name: &str| folder.join(name).exists();
    assert!(there("t-F_Cu.gbr") && !there("t-old.gbr") && there("t-notes.txt") && there("other-F_Cu.gbr"));
    clear(&d, &folder).unwrap();
    assert!(!there("t-F_Cu.gbr") && there("t-notes.txt") && there("other-F_Cu.gbr"));
    clear(&d, &folder.join("nowhere")).unwrap();

    d.name = "../a/b".into(); // stays in the folder
    assert!(files(&d, &BTreeMap::new(), &layout).unwrap().keys().all(|n| !n.contains('/') && !n.contains("..")));
}
