//! The checker on boards small enough to know the right answer by heart, each with a mistake it has to find.
use gruenspan::design::{Side, Spot};
use gruenspan_board::check::{Finding, check};
use gruenspan_board::footprint::{Drawing, Footprint, Margins, Pad};
use gruenspan_board::layout::{Copper, CopperKind, Keepout, Layout, PartArea, Rules, Unread};
use gruenspan_board::shape::{Point, Shape};

/// 20 by 10 mm, two layers.
fn board() -> Layout {
    let rules = Rules {
        clearance: 0.1,
        track: 0.15,
        via: 0.5,
        ring: 0.1,
        drill: 0.3,
        edge: 0.3,
        hole: 0.25,
        hole_to_hole: 0.25,
        default: 0.2,
        ..Rules::default()
    };
    Layout { rules, ..Layout::new("b", &["F.Cu", "B.Cu"], Some(Shape::rect(0.0, 0.0, 20.0, 10.0))) }
}

fn put(l: &mut Layout, print: &Footprint, name: &str, at: Point, nets: &[(&str, &str)]) {
    let net = |p: &Pad| nets.iter().find(|n| n.0 == p.number).map_or("", |n| n.1).to_string();
    print.place(l, name, &Spot { at, ..Spot::default() }, net, Margins::default());
}

/// Two pads of net A, at (3, 5) and (9, 5).
fn two() -> Layout {
    let (mut l, one) =
        (board(), Footprint { pads: vec![Pad::new("1", [0.0, 0.0], [1.0, 1.0])], ..Footprint::default() });
    put(&mut l, &one, "R1", [3.0, 5.0], &[("1", "A")]);
    put(&mut l, &one, "R2", [9.0, 5.0], &[("1", "A")]);
    l
}

fn joined() -> Layout {
    let mut l = two();
    l.track("A", 0, &[[3.0, 5.0], [9.0, 5.0]], 0.2, "t");
    l
}

fn pour(l: &mut Layout, net: &str, shape: Shape, clearance: f64) {
    let c = Copper::new(CopperKind::Pour, net, 0, shape, "pour", "z");
    l.copper.push(Copper { clearance: Some(clearance), ..c });
}

fn kinds(l: &Layout) -> Vec<String> {
    let mut all: Vec<String> = check(l).findings.into_iter().map(|f| f.kind).collect();
    all.sort();
    all
}

fn has(kind: &str, l: &Layout) -> bool {
    kinds(l).iter().any(|k| k == kind)
}

fn only(kind: &str, l: &Layout) -> Finding {
    let mut all: Vec<Finding> = check(l).findings.into_iter().filter(|f| f.kind == kind).collect();
    assert_eq!(all.len(), 1, "{kind}: {all:?}");
    all.remove(0)
}

fn with(change: impl Fn(&mut Layout)) -> Layout {
    let mut l = board();
    change(&mut l);
    l
}

#[test]
fn a_right_board_has_no_findings() {
    let report = check(&joined());
    assert!(report.ok(), "{report:?}");
    assert!(!report.unchecked.is_empty(), "it says what it did not look at");
}

#[test]
fn an_open_net_and_a_track_to_nowhere() {
    let mut l = two();
    assert_eq!(kinds(&l), ["open"]);
    l.track("A", 1, &[[3.0, 5.0], [9.0, 5.0]], 0.2, "t");
    assert_eq!(kinds(&l), ["loose", "open"]);
    l.via("A", [3.0, 5.0], 0.6, 0.3, "v1");
    l.via("A", [9.0, 5.0], 0.6, 0.3, "v2");
    assert_eq!(kinds(&l), [""; 0], "a via at each end takes it there");
    l.holes.retain(|h| h.id != "v2");
    assert_eq!(kinds(&l), ["open"], "copper on two layers without a hole joins nothing");
}

#[test]
fn a_gap_is_measured_to_the_micrometre() {
    for (gap, want) in [(0.2, ""), (0.198, "clearance"), (0.0, "short"), (-0.05, "short")] {
        let mut l = joined();
        l.track("B", 0, &[[5.0, 5.2 + gap], [7.0, 5.2 + gap]], 0.2, "b");
        let found: Vec<String> = kinds(&l).into_iter().filter(|k| k != "loose").collect();
        assert_eq!(found.join(" "), want, "{gap}");
    }
    let mut l = joined();
    l.track("B", 0, &[[5.0, 5.35], [7.0, 5.35]], 0.2, "b");
    let f = only("clearance", &l);
    assert!((f.value.unwrap() - 0.15).abs() < 1e-9 && f.limit == Some(0.2));
    assert_eq!((f.items, f.layer.as_str()), (vec!["t".to_string(), "b".into()], "F.Cu"));
    assert!((5.0..=7.0).contains(&f.at[0]) && (f.at[1] - 5.175).abs() < 1e-3, "{:?}", f.at);
}

#[test]
fn round_ends_are_measured_from_their_middle() {
    // from a track's end to a via, at an angle where the corners of both polygons are farthest
    let (dx, dy) = (0.5488 * 0.76, 0.5488 * 0.65);
    let l = with(|l| {
        l.track("A", 0, &[[5.0, 5.0], [8.0, 9.0]], 0.2, "t");
        l.via("B", [5.0 - dx, 5.0 - dy], 0.6, 0.3, "v");
    });
    assert!((only("clearance", &l).value.unwrap() - (f64::hypot(dx, dy) - 0.4)).abs() < 1e-9);
}

#[test]
fn a_pair_may_run_at_its_own_gap_and_two_nets_may_need_more() {
    let mut l = with(|l| {
        l.track("P", 0, &[[5.0, 2.0], [9.0, 2.0]], 0.2, "p");
        l.track("N", 0, &[[5.0, 2.33], [9.0, 2.33]], 0.2, "n");
    });
    assert!(has("clearance", &l));
    l.rules.pairs.push(("N".into(), "P".into(), 0.12));
    assert!(!has("clearance", &l));
    l.track("B", 0, &[[5.0, 1.67], [9.0, 1.67]], 0.2, "b");
    assert_eq!(only("clearance", &l).items, ["p", "b"]);
    let mut l = with(|l| {
        l.track("P", 0, &[[5.0, 2.0], [9.0, 2.0]], 0.2, "p");
        l.track("N", 0, &[[5.0, 3.0], [9.0, 3.0]], 0.2, "n");
    });
    assert!(!has("clearance", &l));
    l.rules.apart.push(("P".into(), "N".into(), 1.0));
    assert_eq!(only("clearance", &l).limit, Some(1.0));
}

#[test]
fn a_pour_keeps_its_own_clearance() {
    for (clearance, want) in [(0.2, false), (0.5, true)] {
        let mut l = joined();
        pour(&mut l, "G", Shape::rect(5.0, 5.4, 9.0, 7.4), clearance);
        l.copper.retain(|c| c.name != "R2.1");
        assert_eq!(has("clearance", &l), want, "{clearance}");
    }
}

#[test]
fn a_large_pour_is_measured_right() {
    // a comb of a thousand corners beside a track
    let mut comb = vec![[1.0, 9.0]];
    comb.extend((0..1000).map(|i| [1.0 + i as f64 * 0.018, if i % 2 == 1 { 6.3 } else { 6.0 }]));
    comb.push([19.0, 9.0]);
    let mut l = with(|l| l.track("A", 0, &[[3.0, 5.75], [9.0, 5.75]], 0.2, "t"));
    pour(&mut l, "G", Shape::polygon(&comb), 0.2);
    assert!((only("clearance", &l).value.unwrap() - 0.15).abs() < 1e-6);
}

#[test]
fn near_the_edge_and_beyond_it() {
    let at = |y: f64| with(|l| l.track("A", 0, &[[5.0, y], [9.0, y]], 0.2, "t"));
    assert!(!has("edge", &at(0.4)) && has("edge", &at(0.35)));
    assert!(has("edge", &at(-3.0)), "off the board altogether");
    let mut l = at(0.0);
    l.rules = Rules::default();
    assert!(has("edge", &l), "whatever the limit");
    let mut l = at(5.0);
    l.outline = l.outline.map(|o| o.difference(&Shape::disc([7.0, 5.0], 0.02)));
    assert!(has("edge", &l), "a cut-out inside the copper");
    l.outline = None;
    assert!(has("outline", &l));
}

#[test]
fn a_slot_that_is_not_plated_counts_as_edge() {
    let slot = Pad { drill: vec![2.0, 0.6], copper: vec![], ..Pad::new("", [0.0, 0.0], [2.0, 0.6]) };
    let mut l = board();
    put(&mut l, &Footprint { pads: vec![slot], ..Footprint::default() }, "J1", [5.0, 5.0], &[]);
    l.track("A", 0, &[[4.0, 5.68], [6.0, 5.68]], 0.2, "t");
    assert!((only("edge", &l).value.unwrap() - 0.28).abs() < 1e-3);
    assert!(!has("hole", &l), "0.25 would do for a hole");
}

#[test]
fn holes_drills_and_rings() {
    let vias = |all: &[(f64, f64, f64)]| {
        with(|l| {
            for (i, &(x, size, drill)) in all.iter().enumerate() {
                l.via("A", [x, 5.0], size, drill, &format!("v{i}"));
            }
        })
    };
    let mut l = vias(&[(5.0, 0.7, 0.65)]);
    l.track("B", 0, &[[4.0, 5.65], [6.0, 5.65]], 0.2, "t");
    assert!(has("hole", &l));
    assert!(has("holes", &vias(&[(5.0, 0.6, 0.3), (5.5, 0.6, 0.3)])));
    assert!(has("holes", &vias(&[(5.0, 0.6, 0.3), (5.0, 0.6, 0.3)])), "one on the other");
    assert!(has("drill", &vias(&[(5.0, 0.6, 0.25)])));
    assert!(has("ring", &vias(&[(5.0, 0.6, 0.401)])), "half a micrometre short");
    assert!(!has("ring", &vias(&[(5.0, 0.6, 0.4)])));
    assert!(has("via", &vias(&[(5.0, 0.45, 0.2)])));
    assert!(has("track", &with(|l| l.track("A", 0, &[[5.0, 5.0], [6.0, 5.0]], 0.12, "t"))));
}

#[test]
fn the_wall_of_a_hole_is_copper_where_it_has_no_ring() {
    let pad = Pad { drill: vec![0.8, 0.8], plated: true, ..Pad::new("1", [0.0, 0.0], [1.4, 1.4]) };
    let mut l = board();
    put(&mut l, &Footprint { pads: vec![pad], ..Footprint::default() }, "J1", [5.0, 5.0], &[("1", "A")]);
    l.rules.hole = 0.0;
    l.track("B", 1, &[[4.0, 5.6], [6.0, 5.6]], 0.2, "t");
    let f = only("clearance", &l);
    assert_eq!(f.layer, "B.Cu");
    assert!((f.value.unwrap() - 0.1).abs() < 1e-3);
}

#[test]
fn parts_on_each_other_and_areas_kept_free() {
    let part = |name: &str, x: f64| PartArea {
        name: name.into(),
        front: Some(Shape::rect(x - 1.0, 4.0, x + 1.0, 6.0)),
        back: None,
    };
    let l = with(|l| l.parts = vec![part("R1", 5.0), part("R2", 6.9)]);
    assert_eq!(only("courtyards", &l).items, ["R1", "R2"]);
    assert!(kinds(&with(|l| l.parts = vec![part("R1", 5.0), part("R2", 7.0)])).is_empty());
    let area = |layer: usize| {
        with(|l| {
            l.track("A", layer, &[[3.0, 5.0], [9.0, 5.0]], 0.2, "t");
            let (name, shape) = ("antenna".to_string(), Shape::rect(4.0, 4.0, 8.0, 6.0));
            l.keepouts = vec![Keepout { name, shape, layers: vec![0], bans: vec![CopperKind::Track], id: "k".into() }];
        })
    };
    assert!(only("keepout", &area(0)).text.contains("antenna"));
    assert!(!has("keepout", &area(1)));
}

#[test]
fn a_net_tie_joins_its_own_nets_only() {
    let print = Footprint {
        pads: vec![Pad::new("1", [-1.0, 0.0], [1.0, 1.0]), Pad::new("2", [1.0, 0.0], [1.0, 1.0])],
        drawings: vec![Drawing {
            on: "copper front".into(),
            path: vec![[-1.0, -0.2], [1.0, -0.2], [1.0, 0.2], [-1.0, 0.2], [-1.0, -0.2]],
            width: 0.0,
            fill: true,
            margin: 0.0,
            id: String::new(),
        }],
        ties: vec![vec!["1".into(), "2".into()]],
        ..Footprint::default()
    };
    let mut l = board();
    put(&mut l, &print, "NT1", [5.0, 5.0], &[("1", "A"), ("2", "B")]);
    l.track("A", 0, &[[2.0, 5.0], [4.0, 5.0]], 0.2, "a");
    l.track("B", 0, &[[6.0, 5.0], [8.0, 5.0]], 0.2, "b");
    assert!(kinds(&l).is_empty(), "{:?}", kinds(&l));
    l.track("C", 0, &[[5.0, 5.0], [5.0, 8.0]], 0.2, "c");
    assert!(has("short", &l));
}

#[test]
fn print_on_a_pad_and_beyond_the_edge() {
    let print = |s: Shape| {
        with(|l| (l.mask[0], l.silk) = (vec![Shape::rect(4.0, 4.0, 5.0, 5.0)], Some([vec![s.clone()], vec![]])))
    };
    assert!(!has("silkscreen", &print(Shape::rect(5.0, 4.0, 6.0, 5.0))));
    assert!(only("silkscreen", &print(Shape::rect(4.9, 4.0, 6.0, 5.0))).text.contains("solder mask"));
    assert!(only("silkscreen", &print(Shape::rect(19.0, 4.0, 21.0, 5.0))).text.contains("edge"));
    assert!(only("silkscreen", &with(|l| l.unprinted = vec!["OUT".into()])).text.contains("OUT"));
    let looked = check(&print(Shape::default())).unchecked;
    assert!(!looked.contains(&"silkscreen".into()) && check(&board()).unchecked.contains(&"silkscreen".into()));
}

#[test]
fn what_could_not_be_read_is_told() {
    let mut l = joined();
    l.unread = vec![Unread("text on copper".into(), 1.0, 1.0); 2];
    let report = check(&l);
    assert!(!report.ok() && report.findings.is_empty());
    assert_eq!(report.unread, ["text on copper (2 times)"]);
}

#[test]
fn on_the_back_too() {
    let mut l = board();
    let print = Footprint { pads: vec![Pad::new("1", [1.0, 0.5], [1.0, 1.0])], ..Footprint::default() };
    let spot = Spot { at: [5.0, 5.0], turn: 90.0, side: Side::Back };
    print.place(&mut l, "U1", &spot, |_| "A".into(), Margins::default());
    let c = &l.copper[0];
    // mirrored top to bottom first, then turned anticlockwise as seen from the front
    assert_eq!((c.layer, c.shape.centroid().map(|v| (v * 1e6).round() / 1e6)), (1, [4.5, 4.0]));
}
