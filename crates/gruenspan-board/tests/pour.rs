//! The pours, on a board small enough to know the right answer by heart.
use gruenspan_board::check::check;
use gruenspan_board::layout::{Copper, CopperKind, Hole, Join, Keepout, Layout, Pour, Rules};
use gruenspan_board::pour::{fill, filled};
use gruenspan_board::shape::{Point, Shape};

fn rect(x0: f64, y0: f64, x1: f64, y1: f64) -> Shape {
    Shape::rect(x0, y0, x1, y1)
}

fn copper(kind: CopperKind, net: &str, layer: usize, shape: Shape, id: &str) -> Copper {
    Copper { part: "R".into(), ..Copper::new(kind, net, layer, shape, id, id) }
}

/// A pad of 1 by 1 mm on the front.
fn pad(net: &str, [x, y]: Point, id: &str) -> Copper {
    copper(CopperKind::Pad, net, 0, rect(x - 0.5, y - 0.5, x + 0.5, y + 0.5), id)
}

fn g() -> Copper {
    pad("G", [4.0, 5.0], "g")
}

fn joined(how: &str, pad: Copper) -> Copper {
    Copper { join: Some(Join { how: Some(how.into()), ..Join::default() }), ..pad }
}

fn wall(net: &str, shape: Shape, id: &str) -> Copper {
    copper(CopperKind::Track, net, 0, shape, id)
}

/// From top to bottom, a little left of the middle.
fn dam() -> Copper {
    wall("A", rect(9.0, 0.0, 9.2, 10.0), "dam")
}

fn hole(net: &str, at: Point, r: f64, id: &str) -> Hole {
    Hole {
        net: net.into(),
        shape: Shape::disc(at, r),
        size: 2.0 * r,
        plated: !net.is_empty(),
        name: id.into(),
        id: id.into(),
        layers: vec![0, 1],
        via: false,
        slot: false,
        clearance: None,
    }
}

fn asked() -> Pour {
    Pour {
        net: "G".into(),
        shape: rect(0.0, 0.0, 20.0, 10.0),
        layers: vec![0],
        clearance: 0.2,
        least: 0.2,
        join: "spokes".into(),
        gap: 0.3,
        spoke: 0.4,
        id: "z".into(),
        ..Pour::default()
    }
}

/// 20 by 10 mm, one pour of net G on all of the front.
fn board(copper: Vec<Copper>) -> Layout {
    let rules = Rules { clearance: 0.1, default: 0.2, edge: 0.3, hole: 0.25, ..Rules::default() };
    let l = Layout::new("b", &["F.Cu", "B.Cu"], Some(rect(0.0, 0.0, 20.0, 10.0)));
    Layout { copper, pours: vec![asked()], rules, ..l }
}

fn made(l: &Layout, which: impl Fn(&Copper) -> bool) -> Shape {
    let all = fill(l);
    Shape::union(all.iter().filter(|c| which(c)).map(|c| &c.shape))
}

fn all(l: &Layout) -> Shape {
    made(l, |_| true)
}

fn covers(s: &Shape, x0: f64, y0: f64, x1: f64, y1: f64) -> bool {
    rect(x0, y0, x1, y1).difference(s).area() < 1e-9
}

fn right_end(s: &Shape) -> f64 {
    s.bounds()[2]
}

/// The kinds of what the checker finds on the filled board.
fn found(l: &Layout) -> Vec<String> {
    check(&filled(l.clone())).findings.into_iter().map(|f| f.kind).collect()
}

/// At least the limit, and hardly more.
fn just(gap: f64, limit: f64) {
    assert!(limit <= gap && gap < limit + 0.004, "{gap} for {limit}");
}

#[test]
fn it_gives_way_to_edge_copper_and_holes_and_no_more_than_asked_for() {
    let mut l = board(vec![g()]);
    l.track("A", 0, &[[9.0, 2.0], [9.0, 8.0]], 0.2, "t");
    l.holes.push(hole("", [14.0, 5.0], 1.0, "h"));
    let s = all(&l);
    just(l.outline.as_ref().unwrap().within(&s).unwrap().mm, 0.3);
    just(s.distance(&l.copper[1].shape), 0.2);
    just(s.distance(&l.holes[0].shape), 0.25);
    assert_eq!(found(&l), ["loose"], "the track, which leads nowhere");
    l.holes[0].clearance = Some(1.5);
    just(all(&l).distance(&l.holes[0].shape), 1.5);
}

#[test]
fn a_plated_hole_without_copper_round_it_keeps_its_clearance() {
    // the pour's net asks for more than the hole's
    let mut l = board(vec![g()]);
    l.rules.nets.insert("G".into(), 0.5);
    l.holes.push(hole("A", [14.0, 5.0], 1.0, "h"));
    just(all(&l).distance(&l.holes[0].shape), 0.5);
    assert!(found(&l).is_empty());
}

#[test]
fn a_pad_hangs_on_four_spokes_of_the_width_asked_for() {
    let s = all(&board(vec![g()]));
    // a thin frame half way through the gap
    let frame = rect(3.35, 4.35, 4.65, 5.65).difference(&rect(3.349, 4.349, 4.651, 5.651).grown(-0.011));
    let cuts = s.intersection(&frame).pieces();
    assert_eq!(cuts.len(), 4);
    for c in &cuts {
        let b = c.bounds();
        assert!(((b[2] - b[0]).max(b[3] - b[1]) - 0.4).abs() < 0.002, "{b:?}");
    }
    assert!(s.touches(&g().shape));
}

#[test]
fn spokes_turn_with_the_pad() {
    for (turn, angle, want) in [(0.0, 0.0, 0.0), (30.0, 0.0, 30.0), (0.0, 45.0, 45.0), (90.0, 45.0, 45.0)] {
        let p = copper(CopperKind::Pad, "G", 0, Shape::disc([10.0, 5.0], 1.0), "p");
        let s = all(&board(vec![Copper { join: Some(Join { angle, turn, ..Join::default() }), ..p }]));
        let at = |degrees: f64| {
            let (y, x) = degrees.to_radians().sin_cos();
            [10.0 + 1.15 * x, 5.0 - 1.15 * y] // y points down
        };
        assert!(s.contains(at(want)) && !s.contains(at(want + 45.0)), "{turn} {angle}");
    }
}

#[test]
fn spokes_end_at_the_hole_of_a_plated_pad() {
    let p = Copper { ring: Some(0.5), ..copper(CopperKind::Pad, "G", 0, Shape::disc([10.0, 5.0], 1.0), "p") };
    let mut l = board(vec![p]);
    l.holes.push(hole("G", [10.0, 5.0], 0.5, "p"));
    let s = all(&l);
    assert!(s.contains([10.75, 5.0]) && !s.overlaps(&l.holes[0].shape, 1e-6));
}

#[test]
fn two_spokes_that_meet_in_a_crumb_of_ground_join_their_pads() {
    // nothing but 0.3 by 0.4 mm of ground is left between the pads, too little for a single spoke
    let (over, under) = (rect(4.6, 5.4, 5.3, 9.0), rect(4.6, 1.0, 5.3, 4.6));
    let l = board(vec![g(), pad("G", [5.9, 5.0], "h"), wall("A", over, "1"), wall("A", under, "2")]);
    assert!(all(&l).contains([4.95, 5.0]));
}

#[test]
fn a_slot_that_is_not_plated_counts_as_edge() {
    let mut l = board(vec![g()]);
    l.holes.push(Hole {
        slot: true,
        shape: Shape::stroke(&[[13.0, 5.0], [15.0, 5.0]], 1.0),
        ..hole("", [0.0; 2], 0.5, "s")
    });
    just(all(&l).distance(&l.holes[0].shape), 0.3);
}

#[test]
fn how_a_pad_is_joined() {
    // to the ring: only plated pads have one
    let cases = [("solid", None, true), ("none", None, false), ("plated", None, true), ("plated", Some(0.2), false)];
    for (how, ring, covered) in cases.into_iter().chain([("spokes", None, false)]) {
        // asked for by the pour, and by the pad against the pour's word
        for own in [false, true] {
            let mut p = Copper { ring, ..g() };
            if own {
                p = joined(how, p);
            }
            // the other pad keeps the pour from reaching nothing at all
            let mut l = board(vec![p, joined("solid", pad("G", [15.0, 5.0], "o"))]);
            l.pours[0].join = match (own, how) {
                (false, how) => how.into(),
                (true, "none") => "solid".into(),
                (true, _) => "none".into(),
            };
            let s = all(&l);
            assert_eq!(covers(&s, 3.5, 4.5, 4.5, 5.5), covered, "{how} {ring:?} {own}");
            assert_eq!(s.touches(&g().shape), how != "none", "{how} {ring:?} {own}");
        }
    }
}

#[test]
fn no_neck_is_narrower_than_the_least_and_one_of_exactly_that_stays() {
    for (gap, pieces) in [(0.2, 1), (0.18, 2)] {
        let half = 0.2 + gap / 2.0; // two walls with a gate between them
        let (over, under) = (rect(9.0, 0.0, 10.0, 5.0 - half), rect(9.0, 5.0 + half, 10.0, 10.0));
        let l = board(vec![g(), pad("G", [15.0, 5.0], "far"), wall("A", over, "1"), wall("B", under, "2")]);
        assert_eq!(fill(&l).len(), pieces, "{gap}");
        let s = all(&l);
        assert!(s.difference(&s.grown(-0.096).grown(0.0965)).area() < 0.01, "a neck");
    }
}

#[test]
fn pieces_that_reach_no_pad_go_unless_they_are_kept() {
    let end = |copper: Vec<Copper>, islands: Option<f64>| {
        let mut l = board(copper);
        l.pours[0].islands = islands;
        right_end(&all(&l))
    };
    assert!(end(vec![g(), dam()], None) < 9.0);
    assert!(end(vec![g(), dam()], Some(0.0)) > 19.0);
    assert!(end(vec![g(), dam()], Some(500.0)) < 9.0);
    assert!(end(vec![dam()], None) > 19.0, "it reaches nothing at all: that is meant");
}

#[test]
fn a_piece_reaches_a_pad_over_a_via_and_the_other_side() {
    let mut l = board(vec![g(), dam()]);
    l.via("G", [7.0, 5.0], 0.6, 0.3, "v1");
    l.via("G", [12.0, 5.0], 0.6, 0.3, "v2");
    assert!(right_end(&all(&l)) < 9.0);
    l.track("G", 1, &[[7.0, 5.0], [12.0, 5.0]], 0.3, "b");
    assert!(right_end(&all(&l)) > 19.0);
}

#[test]
fn the_higher_rank_goes_first_and_the_lower_one_takes_what_it_leaves() {
    let small = Pour { net: "V".into(), shape: rect(8.0, 2.0, 14.0, 8.0), rank: 1, id: "v".into(), ..asked() };
    let mut l = board(vec![g(), pad("V", [11.0, 5.0], "v1")]);
    l.pours.push(small);
    let of = |l: &Layout, net: &str| made(l, |c| c.net == net);
    assert!(of(&l, "V").area() > 30.0);
    let gap = of(&l, "G").distance(&of(&l, "V"));
    assert!((0.2..0.206).contains(&gap), "{gap}");
    // cut in two: its right part reaches no pad, and is G's then
    l.copper.push(wall("A", rect(11.9, 2.0, 12.0, 8.0), "cut"));
    assert!(right_end(&of(&l, "V")) < 12.0 && of(&l, "G").contains([13.0, 5.0]));
    assert!(!found(&l).iter().any(|k| k == "short" || k == "clearance"));
}

#[test]
fn pours_of_one_net_join() {
    // one over the other, and edge to edge
    for (a, b, rank) in [(10.0, 8.0, 1), (10.0, 10.0, 0)] {
        let mut l = board(vec![g(), pad("G", [16.0, 5.0], "far")]);
        l.pours = vec![
            Pour { shape: rect(0.0, 0.0, a, 10.0), ..asked() },
            Pour { shape: rect(b, 0.0, 20.0, 10.0), rank, id: "y".into(), ..asked() },
        ];
        let made = fill(&l);
        assert!(made.len() == 2 && made[0].id != made[1].id && made[0].shape.touches(&made[1].shape), "{made:?}");
        assert!(found(&l).is_empty());
    }
}

#[test]
fn areas_net_ties_and_copper_of_no_net() {
    let mut l = board(vec![g()]);
    let (name, shape) = ("k".to_string(), rect(8.0, 2.0, 12.0, 8.0));
    l.keepouts =
        vec![Keepout { name, shape: shape.clone(), layers: vec![0], bans: vec![CopperKind::Pour], id: "k".into() }];
    assert!(!all(&l).touches(&shape));
    l.keepouts[0].bans = vec![CopperKind::Track];
    assert!(covers(&all(&l), 8.0, 2.0, 12.0, 8.0));
    let bar = copper(CopperKind::Drawing, "", 0, Shape::stroke(&[[4.0, 5.0], [7.0, 5.0]], 0.3), "d");
    let at = Shape::disc([7.0, 5.0], 0.05);
    assert!(all(&board(vec![g(), bar.clone()])).distance(&at) > 0.2);
    assert!(all(&board(vec![g(), Copper { tie: true, ..bar }])).covers(&at));
}

#[test]
fn corners() {
    for (corner, missing) in [("", 0.0), ("cut", 4.0 * 0.5), ("round", 4.0 - std::f64::consts::PI)] {
        let mut l = board(vec![joined("solid", pad("G", [10.0, 5.0], "g"))]);
        let shape = rect(5.0, 2.0, 15.0, 8.0);
        l.pours = vec![Pour { shape, corner: corner.into(), radius: 1.0, ..asked() }];
        assert!((60.0 - all(&l).area() - missing).abs() < 0.03, "{corner}");
    }
}

#[test]
fn a_pour_nobody_filled_or_without_room_is_told() {
    let mut l = board(vec![g()]);
    let unread = |l: &Layout| check(l).unread.join(" ");
    assert!(unread(&l).contains("the fill of G without copper"), "{}", unread(&l));
    assert_eq!(unread(&filled(l.clone())), "");
    l.pours[0].shape = rect(0.0, 0.0, 0.2, 10.0); // nearer to the edge than copper may be
    assert!(unread(&filled(l)).contains("the fill of G without copper"));
}

#[test]
fn filling_again_changes_nothing() {
    let once = filled(board(vec![g(), dam()]));
    assert_eq!(filled(once.clone()), once);
}
