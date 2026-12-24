//! From a design to a checked board: placing, routing, judging, keeping what still fits.
use gruenspan::design::*;
use gruenspan_board::board::{Footprints, Routed, draw};
use gruenspan_board::check::check;
use gruenspan_board::footprint::{Footprint, Pad};
use gruenspan_board::layout::{Copper, CopperKind, Hole, Layout};
use gruenspan_board::pour::filled;
use gruenspan_board::shape::{Shape, dist};
use gruenspan_board::verdict::{Outcome, State, judge};
use gruenspan_build::place::{Placed, Wish, place};
use gruenspan_build::route::{self, Job, Manner, Ways, apart, planes, problem};
use gruenspan_build::{Built, Options, build};
use gruenspan_route::problem::Role;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Mutex;

// ---- a small design, in a few words
/// Pads 1, 2, ... in a row, 1 mm apart, of 0.6 mm; a "Round" has two round ones 1.5 mm apart.
fn prints() -> Footprints {
    let row = |n: usize, step: f64, radius: f64| {
        let pad = |i: usize| Pad {
            radius,
            copper: vec!["front".into()],
            mask: vec![Side::Front],
            ..Pad::new(&(i + 1).to_string(), [i as f64 * step, 0.0], [0.6, 0.6])
        };
        Footprint { pads: (0..n).map(pad).collect(), ..Footprint::default() }
    };
    [("Two", row(2, 1.0, 0.0)), ("Six", row(6, 1.0, 0.0)), ("Round", row(2, 1.5, 0.3))]
        .map(|(n, f)| (n.to_string(), f))
        .into()
}

fn start(w: f64, h: f64) -> Design {
    let mut d = Design::new("t");
    d.edge.size = Some([w, h]);
    d.limits = Limits {
        clearance: 0.1,
        track: 0.1,
        via: 0.45,
        ring: 0.1,
        drill: 0.2,
        edge: 0.3,
        hole: 0.25,
        hole_to_hole: 0.25,
    };
    d.usual = Usual { clearance: 0.15, track: 0.2, via: [0.6, 0.3] };
    d
}

fn texts(all: &[&str]) -> Vec<String> {
    all.iter().map(|t| t.to_string()).collect()
}

trait Words {
    fn part(&mut self, name: &str, kind: &str) -> &mut Component;
    fn at(&mut self, name: &str, kind: &str, x: f64, y: f64) -> &mut Component;
    fn net(&mut self, name: &str, pads: &[&str]) -> &mut Net;
    fn fill(&mut self, net: &str, layers: &[&str]) -> &mut Fill;
    fn ban(&mut self, x0: f64, y0: f64, x1: f64, y1: f64, layers: &[&str], bans: &[&str]);
    fn require(&mut self, kind: &str, of: &[&str], to: &[&str], limit: f64) -> &mut Requirement;
    /// Whatever pad is in no net is open on purpose.
    fn whole(self) -> Design;
}

impl Words for Design {
    fn part(&mut self, name: &str, kind: &str) -> &mut Component {
        self.parts.insert(name.into(), Component { footprint: kind.into(), ..Component::default() });
        self.parts.get_mut(name).unwrap()
    }
    fn at(&mut self, name: &str, kind: &str, x: f64, y: f64) -> &mut Component {
        let part = self.part(name, kind);
        part.fixed = Some(Spot { at: [x, y], ..Spot::default() });
        part
    }
    fn net(&mut self, name: &str, pads: &[&str]) -> &mut Net {
        let net = self.nets.entry(name.into()).or_default();
        net.pads.extend(texts(pads));
        net
    }
    fn fill(&mut self, net: &str, layers: &[&str]) -> &mut Fill {
        self.fills.push(Fill { net: net.into(), layers: texts(layers), ..Fill::default() });
        self.fills.last_mut().unwrap()
    }
    fn ban(&mut self, x0: f64, y0: f64, x1: f64, y1: f64, layers: &[&str], bans: &[&str]) {
        let area = rectangle(x0, y0, x1, y1);
        self.areas.push(Area { area, layers: texts(layers), bans: texts(bans), ..Area::default() });
    }
    fn require(&mut self, kind: &str, of: &[&str], to: &[&str], limit: f64) -> &mut Requirement {
        let limit = Some(limit).filter(|l| *l > 0.0);
        let r = Requirement {
            kind: kind.into(),
            why: "a test".into(),
            of: texts(of),
            to: texts(to),
            limit,
            ..Requirement::default()
        };
        self.requirements.push(r);
        self.requirements.last_mut().unwrap()
    }
    fn whole(mut self) -> Design {
        let used: BTreeSet<&String> = self.nets.values().flat_map(|n| &n.pads).collect();
        let prints = prints();
        let pads = self
            .parts
            .iter()
            .flat_map(|(n, p)| prints[&p.footprint].numbers().into_iter().map(move |i| format!("{n}.{i}")));
        self.open = pads.filter(|p| !used.contains(p)).collect();
        self
    }
}

const FACES: [&str; 3] = ["front", "inner", "back"];

fn made(d: &Design, before: Option<&Routed>) -> Built {
    build(d, &prints(), before, &Options::default()).unwrap()
}

fn passed(d: &Design, before: Option<&Routed>) -> Built {
    let b = made(d, before);
    assert_eq!(b.verdict.state, Outcome::Passed, "{}", b.verdict);
    b
}

/// Only routed: the parts are where the design has them.
fn joined(d: &Design) -> (Routed, Layout) {
    let (prints, mut routed) = (prints(), Routed::new("t"));
    let (layout, left) = Job { design: d, prints: &prints, say: &|_| {} }.route(&mut routed, Ways::Both).unwrap();
    assert!(left.is_empty(), "{left:?}");
    let found: Vec<_> = check(&layout).findings.into_iter().filter(|f| f.kind != "loose").collect();
    assert!(found.is_empty(), "{found:?}");
    (routed, layout)
}

/// The board as the design fixes it, its fills made.
fn bare(d: &Design) -> Layout {
    filled(draw(d, &prints(), &Routed::new("t")).unwrap())
}

fn asked(d: &Design, manner: &Manner) -> gruenspan_route::problem::Problem {
    problem(&bare(d), d, manner, &[]).0
}

fn on_layer(r: &Routed, net: &str) -> BTreeSet<String> {
    r.tracks.iter().filter(|t| t.net == net).map(|t| t.layer.clone()).collect()
}

/// An IC with a capacitor and a connector at the edge.
fn circuit(w: f64, h: f64) -> Design {
    let mut d = start(w, h);
    for (name, kind) in [("U1", "Six"), ("C1", "Two"), ("J1", "Six")] {
        d.part(name, kind);
    }
    d.net("3V3", &["U1.1", "C1.1", "J1.1"]);
    d.net("GND", &["U1.2", "C1.2", "J1.2"]);
    for i in 3..7 {
        d.net(&format!("S{i}"), &[&format!("U1.{i}"), &format!("J1.{}", 9 - i)]);
    }
    d.fill("GND", &FACES);
    d.require("near", &["C1.1"], &["U1.1"], 2.5);
    d.require("edge", &["J1"], &[], 1.0);
    d
}

// ---- the whole way
#[test]
fn a_design_becomes_a_board_with_nothing_wrong_and_the_same_one_each_time() {
    let d = circuit(20.0, 10.0);
    let (a, b) = (passed(&d, None), passed(&d, None));
    assert_eq!(a.routed.to_json(), b.routed.to_json());
    assert_eq!(Routed::from_json(&a.routed.to_json()).unwrap(), a.routed);
}

#[test]
fn a_small_change_moves_only_what_it_has_to() {
    let mut d = circuit(24.0, 14.0);
    let first = made(&d, None).routed;
    assert_eq!(made(&d, Some(&first)).routed, first);

    d.part("R1", "Two").side = Some(Side::Front);
    d.net("S3", &["R1.1"]);
    d.net("GND", &["R1.2"]);
    let more = passed(&d, Some(&first)).routed;
    assert!(first.spots.iter().all(|(n, s)| more.spots[n] == *s));
    let old: Vec<_> = first.tracks.iter().filter(|t| ["S4", "S5"].contains(&t.net.as_str())).collect();
    assert!(!old.is_empty() && old.iter().all(|t| more.tracks.contains(t)));

    // a requirement moves its part, and a width lays its net anew
    let pad = d.nets["GND"].pads[0].clone();
    d.require("near", &["R1.2"], &[&pad], 2.0);
    let near = passed(&d, Some(&more)).routed;
    assert!(more.spots.iter().all(|(n, s)| n == "R1" || near.spots[n] == *s));
    d.nets.get_mut("S6").unwrap().track = Some(0.4);
    let wide = passed(&d, Some(&near)).routed;
    assert!(wide.tracks.iter().any(|t| t.net == "S6" && t.width == 0.4));
    assert_eq!(wide.spots, near.spots);
}

/// One rule for all parts, and one of them is new: the others stay.
#[test]
fn a_new_part_under_an_old_rule_leaves_the_others_where_they_are() {
    let on_the_front = |mut d: Design, all: &[&str]| {
        d.require("side", all, &["front"], 0.0);
        d
    };
    let first = passed(&on_the_front(circuit(24.0, 14.0), &["U1", "C1"]), None).routed;
    let mut d = circuit(24.0, 14.0);
    d.part("R1", "Two");
    d.net("GND", &["R1.2"]);
    d.net("S3", &["R1.1"]);
    let more = passed(&on_the_front(d, &["U1", "C1", "R1"]), Some(&first)).routed;
    assert!(first.spots.iter().all(|(n, s)| more.spots[n] == *s));
}

#[test]
fn a_part_put_on_a_track_moves_that_track_only() {
    let mut d = start(24.0, 14.0);
    for (n, x, y) in [("A", 3.0, 3.0), ("B", 20.0, 3.0), ("C", 3.0, 11.0), ("E", 20.0, 11.0)] {
        d.at(n, "Two", x, y);
    }
    d.net("X", &["A.2", "B.1"]);
    d.net("Y", &["C.2", "E.1"]);
    let mut d = d.whole();
    let first = passed(&d, None).routed;
    d.at("R1", "Two", 12.0, 3.0);
    let said = Mutex::new(String::new());
    let say = |t: &str| said.lock().unwrap().push_str(t);
    let b = build(&d.whole(), &prints(), Some(&first), &Options { say: &say, ..Options::default() }).unwrap();
    assert_eq!(b.verdict.state, Outcome::Passed, "{}", b.verdict);
    let of = |r: &Routed, net: &str| r.tracks.iter().filter(|t| t.net == net).cloned().collect::<Vec<_>>();
    assert_eq!(of(&first, "Y"), of(&b.routed, "Y"));
    assert_ne!(of(&first, "X"), of(&b.routed, "X"));
    assert!(!said.into_inner().unwrap().contains("anew"));
}

#[test]
fn a_design_that_is_not_whole_is_told_and_not_built() {
    let mut d = circuit(20.0, 10.0);
    d.nets.get_mut("S3").unwrap().pads.pop();
    let wrong = build(&d, &prints(), None, &Options::default()).unwrap_err();
    assert!(wrong.contains("nets.S3 joins nothing") && wrong.contains("J1.6 is in no net"), "{wrong}");
}

#[test]
fn what_cannot_be_met_is_said_and_the_best_board_kept() {
    let mut d = start(20.0, 10.0);
    d.at("A", "Two", 3.0, 3.0);
    d.at("B", "Two", 16.0, 7.0);
    d.net("X", &["A.1", "B.1"]);
    d.require("length", &["X"], &[], 5.0);
    let b = made(&d.whole(), None);
    assert_eq!(b.verdict.state, Outcome::Failed);
    assert_eq!(b.verdict.answers[0].state, State::Failed);
    assert!(!b.routed.tracks.is_empty() && b.verdict.report.findings.is_empty());
}

// ---- places
fn asked_places(d: &Design) -> gruenspan_route::place::Problem {
    gruenspan_build::place::problem(d, &prints(), &Wish::default()).unwrap().0
}

fn first_place(d: &Design) -> Placed {
    place(d, &prints(), &BTreeMap::new(), [1]).unwrap().swap_remove(0)
}

#[test]
fn where_parts_do_not_fit_nothing_is_routed_and_it_is_said() {
    let mut d = start(5.0, 3.0);
    for i in 0..6 {
        d.part(&format!("R{i}"), "Six");
        d.net(&format!("N{}", i / 2), &[&format!("R{i}.1")]);
    }
    let b = build(&d.whole(), &prints(), None, &Options { tries: 1, ..Options::default() }).unwrap();
    assert!(b.verdict.state == Outcome::Failed && b.routed.tracks.is_empty());
    assert!(b.notes[0].contains("do not fit"));
}

#[test]
fn what_is_to_be_near_is_so_even_without_a_net_between() {
    let mut d = start(30.0, 20.0);
    d.at("A", "Two", 3.0, 3.0);
    d.at("C", "Two", 27.0, 17.0);
    d.part("B", "Two");
    d.net("X", &["B.1", "C.1"]); // it pulls the other way
    d.net("Y", &["B.2", "C.2"]);
    d.require("near", &["B.1"], &["A.1"], 2.5);
    let found = first_place(&d.whole());
    assert!(found.wrong == 0 && found.unmet.is_empty(), "{found:?}");
}

#[test]
fn a_side_is_kept_and_the_back_is_only_used_where_the_front_is_full() {
    let mut d = circuit(20.0, 10.0);
    assert!(made(&d, None).routed.spots.values().all(|s| s.side == Side::Front));
    d.require("side", &["C1"], &["back"], 0.0);
    assert_eq!(passed(&d, None).routed.spots["C1"].side, Side::Back);

    let mut d = start(8.0, 5.0);
    for i in 0..12 {
        d.part(&format!("R{i}"), "Two");
        d.net(&format!("N{}", i / 2), &[&format!("R{i}.1")]);
    }
    let found = place(&d.whole(), &prints(), &BTreeMap::new(), 1..5).unwrap().swap_remove(0);
    assert_eq!(found.wrong, 0);
    let on = |side: Side| found.spots.values().any(|s| s.side == side);
    assert!(on(Side::Front) && on(Side::Back));
}

#[test]
fn what_belongs_at_the_edge_is_there_though_its_nets_pull_inwards() {
    let mut d = start(30.0, 20.0);
    d.at("A", "Two", 14.5, 10.0);
    d.part("J", "Two");
    d.net("X", &["A.1", "J.1"]);
    d.net("Y", &["A.2", "J.2"]);
    d.require("edge", &["J"], &[], 1.0);
    let found = first_place(&d);
    assert!(found.wrong == 0 && found.unmet.is_empty(), "{found:?}");
}

/// What stands on the front leaves its back free, unless it has holes.
#[test]
fn a_fixed_part_is_only_in_the_way_where_it_is() {
    let mut d = start(9.0, 4.0);
    d.at("U", "Six", 2.0, 2.0);
    d.part("B", "Two").side = Some(Side::Back);
    d.ban(0.0, 0.0, 9.0, 1.2, &FACES, &["pad"]);
    d.ban(0.0, 2.8, 9.0, 4.0, &FACES, &["pad"]);
    let d = d.whole();
    let found = first_place(&d);
    assert!(found.wrong == 0 && found.spots["B"].side == Side::Back);
    let behind = asked_places(&d).keeps.into_iter().filter(|k| k.sides.contains('B'));
    assert!(behind.into_iter().all(|k| k.rect[3] <= 1.2 || k.rect[1] >= 2.8));
    let mut prints = prints();
    prints.get_mut("Six").unwrap().pads.iter_mut().for_each(|p| (p.drill, p.plated) = (vec![0.3, 0.3], true));
    let with = gruenspan_build::place::problem(&d, &prints, &Wish::default()).unwrap().0;
    assert!(with.keeps.iter().any(|k| k.sides == "B" && k.rect[1] < 2.3 && k.rect[3] > 1.7));
}

#[test]
fn parts_stay_on_a_board_that_is_no_rectangle_and_out_of_areas_and_off_texts() {
    let mut d = start(1.0, 1.0);
    let corners = [[5.0, 5.0], [25.0, 5.0], [25.0, 12.0], [13.0, 12.0], [13.0, 20.0], [5.0, 20.0], [5.0, 5.0]];
    d.edge = Edge { lines: vec![corners.to_vec()], ..Edge::default() };
    for i in 0..8 {
        d.part(&format!("R{i}"), "Two").side = Some(Side::Front);
        d.net(&format!("N{}", i % 3), &[&format!("R{i}.1")]);
        d.net("GND", &[&format!("R{i}.2")]);
    }
    d.ban(5.0, 5.0, 15.0, 9.0, &FACES, &["pad", "track", "via"]);
    d.texts.push(Text { text: "TITLE".into(), at: Some([20.0, 7.0]), size: Some(2.0), ..Text::default() });
    let keeps = asked_places(&d).keeps;
    let title = keeps.iter().find(|k| k.sides == "F").unwrap().rect;
    assert!(title.iter().zip([10.11, 0.775, 19.89, 3.22]).all(|(a, b)| (a - b).abs() < 0.01), "{title:?}"); // from the board's corner at 5, 5
    let b = passed(&d, None);
    let (inside, free) = (Shape::polygon(&corners).grown(-0.299), Shape::rect(5.0, 5.0, 15.0, 9.0).grown(-0.001));
    let title = Shape::rect(15.4, 6.1, 24.6, 7.9);
    for c in &b.layout.copper {
        assert!(inside.covers(&c.shape) && !free.touches(&c.shape), "{}", c.name);
        assert!(c.kind != CopperKind::Pad || !title.touches(&c.shape), "{} on the text", c.name);
    }
}

// ---- tracks
#[test]
fn tracks_go_round_a_notch_in_the_board() {
    let mut d = start(1.0, 1.0);
    let corners = [
        [0.0, 0.0],
        [8.0, 0.0],
        [8.0, 7.0],
        [12.0, 7.0],
        [12.0, 0.0],
        [20.0, 0.0],
        [20.0, 10.0],
        [0.0, 10.0],
        [0.0, 0.0],
    ];
    d.edge = Edge { lines: vec![corners.to_vec()], ..Edge::default() };
    d.at("A", "Two", 4.0, 2.0);
    d.at("B", "Two", 15.0, 2.0);
    d.net("X", &["A.1", "B.1"]);
    let (routed, _) = joined(&d.whole());
    assert!(!routed.tracks.is_empty());
}

#[test]
fn a_filled_ground_counts_as_joined_and_what_is_cut_off_is_joined_again() {
    let mut d = start(20.0, 10.0);
    d.at("A", "Two", 3.0, 3.0);
    d.at("B", "Two", 16.0, 7.0);
    d.net("GND", &["A.1", "B.1"]);
    d.net("X", &["A.2", "B.2"]);
    d.fill("GND", &["front"]);
    let (routed, _) = joined(&d);
    assert!(on_layer(&routed, "GND").is_empty() && !on_layer(&routed, "X").is_empty());
    let p = asked(&d, &Manner::default());
    let pours = &p.nets.iter().find(|n| n.name == "GND").unwrap().pours;
    assert_eq!(pours.len(), 1);
    assert_eq!((pours[0].layer, &pours[0].pieces[..], pours[0].clearance), (0, &[0, 1][..], 0.15));

    // a wall across the whole front: the fill is in two, so the ground has to go over the back
    d.ban(9.5, 0.0, 10.5, 10.0, &["front"], &["track", "via", "pour"]);
    let (routed, _) = joined(&d);
    assert!(on_layer(&routed, "GND").contains("B.Cu"));
}

#[test]
fn planes_are_reached_by_vias_and_stay_whole_where_that_is_enough() {
    let mut d = start(20.0, 10.0);
    d.layers = texts(&["F.Cu", "In1.Cu", "In2.Cu", "B.Cu"]);
    d.at("A", "Two", 3.0, 3.0);
    d.at("B", "Two", 16.0, 7.0);
    d.net("GND", &["A.1", "B.1"]);
    d.net("V", &["A.2", "B.2"]);
    d.fill("GND", &["In1.Cu"]);
    d.fill("V", &["In2.Cu"]);
    let (routed, mut layout) = joined(&d);
    assert_eq!(routed.vias.len(), 4);
    assert!(routed.tracks.iter().all(|t| ["F.Cu", "B.Cu"].contains(&t.layer.as_str())));
    assert_eq!(planes(&layout, false), [1, 2].into());

    // one layer for each net stays a plane when tracks have to share them
    let of = |net: &str, n: usize| Copper::new(CopperKind::Pour, net, n, Shape::rect(0.0, 0.0, 20.0, 10.0), "", "");
    layout.layers = vec![String::new(); 6];
    layout.copper = vec![of("GND", 1), of("GND", 2), of("V", 2), of("GND", 3)];
    assert_eq!((planes(&layout, false), planes(&layout, true)), ([1, 2, 3].into(), [1, 2].into()));
}

#[test]
fn tracks_run_through_an_inner_layer_only_where_the_faces_are_closed() {
    let mut d = start(20.0, 10.0);
    d.layers = texts(&["F.Cu", "In1.Cu", "In2.Cu", "B.Cu"]);
    d.at("A", "Two", 3.0, 3.0);
    d.at("B", "Two", 16.0, 7.0);
    d.net("GND", &["A.1", "B.1"]);
    d.net("X", &["A.2", "B.2"]);
    d.fill("GND", &["inner"]);
    d.ban(9.5, 0.0, 10.5, 10.0, &["front", "back"], &["track", "via"]);
    let (routed, _) = joined(&d);
    assert!(routed.tracks.iter().any(|t| t.layer.starts_with("In")));
}

#[test]
fn quiet_nets_keep_away_from_noisy_ones_and_so_do_fills() {
    let mut d = start(20.0, 10.0);
    for (n, x, y) in [("A", 3.0, 4.0), ("B", 16.0, 4.0), ("C", 3.0, 7.0), ("E", 16.0, 7.0)] {
        d.at(n, "Two", x, y);
    }
    d.net("Q", &["A.1", "B.1"]);
    d.net("N", &["C.1", "E.1"]);
    d.fill("N", &["front"]);
    d.require("gap", &["Q"], &["N"], 1.2);
    let d = d.whole();
    let p = asked(&d, &Manner::default());
    assert_eq!((p.apart, p.nets.iter().find(|n| n.name == "Q").unwrap().role), (1.2, Role::Quiet));
    let b = passed(&d, None);
    let of =
        |net: &str| Shape::union(b.layout.copper.iter().filter(|c| c.net == net && c.layer == 0).map(|c| &c.shape));
    assert!(of("Q").distance(&of("N")) > 1.199);
}

#[test]
fn a_required_width_is_laid_and_a_required_length_goes_first() {
    let mut d = start(20.0, 10.0);
    d.at("A", "Two", 3.0, 3.0);
    d.at("B", "Two", 16.0, 7.0);
    d.net("P", &["A.1", "B.1"]);
    d.net("X", &["A.2", "B.2"]);
    d.require("width", &["P"], &[], 0.5);
    d.require("length", &["X"], &[], 16.0);
    let p = asked(&d, &Manner { narrow: true, ..Manner::default() });
    let of =
        |name: &str| p.nets.iter().find(|n| n.name == name).map(|n| (n.width, n.narrow.unwrap(), n.weight)).unwrap();
    assert_eq!((of("P"), of("X")), ((0.5, 0.5, 1.0), (0.2, 0.1, 3.0)));
    let b = passed(&d, None);
    assert!(b.routed.tracks.iter().all(|t| t.net != "P" || t.width == 0.5) && b.notes.is_empty());
    d.pairs.push(Pair { nets: ("P".into(), "X".into()), gap: 0.2 });
    assert!(made(&d, None).notes[0].contains("pair"));
}

#[test]
fn a_net_with_larger_vias_gets_them_and_a_narrowed_track_is_told() {
    let mut d = start(20.0, 10.0);
    d.at("A", "Two", 3.0, 5.0);
    d.at("B", "Two", 16.0, 5.0).fixed.as_mut().unwrap().side = Side::Back;
    let net = d.net("P", &["A.1", "B.1"]);
    (net.via, net.track) = (Some([0.9, 0.5]), Some(0.6));
    let mut d = d.whole();
    let (routed, _) = joined(&d);
    assert!(!routed.vias.is_empty() && routed.vias.iter().all(|v| (v.size, v.drill) == (0.9, 0.5)));
    let p = asked(&d, &Manner::default());
    assert_eq!((p.via.d, p.via.hole), (0.9, 0.5));
    // a slit 0.3 mm wide on every layer
    d.ban(9.5, 0.0, 10.5, 4.85, &FACES, &["track", "via"]);
    d.ban(9.5, 5.15, 10.5, 10.0, &FACES, &["track", "via"]);
    let b = passed(&d, None);
    assert!(b.routed.tracks.iter().any(|t| t.width < 0.3) && b.notes[0].starts_with("P: "), "{:?}", b.notes);
    // as narrow as the limit, and not a hair below it because of its fourth decimal
    d.limits.track = 0.19812;
    d.ban(9.5, 4.85, 10.5, 4.9005, &FACES, &["track", "via"]);
    d.ban(9.5, 5.0995, 10.5, 5.15, &FACES, &["track", "via"]);
    let b = passed(&d, None);
    assert_eq!(b.routed.tracks.iter().map(|t| t.width).reduce(f64::min), Some(0.19812));
    // that needs no second, slower way
    let (prints, mut routed) = (prints(), Routed::new("t"));
    let left = Job { design: &d, prints: &prints, say: &|_| {} }.route(&mut routed, Ways::First).unwrap().1;
    assert!(left.is_empty());
}

#[test]
fn no_via_in_a_pad_and_no_track_below_an_opening_in_the_mask() {
    let mut d = start(20.0, 10.0);
    let at = [5.013, 5.022]; // on no point of the router's grid
    d.at("A", "Round", at[0], at[1]);
    d.at("B", "Round", at[0], at[1]).fixed.as_mut().unwrap().side = Side::Back;
    d.net("X", &["A.1", "B.1"]);
    let d = d.whole();
    let (routed, layout) = joined(&d);
    assert!(!routed.vias.is_empty());
    for layer in ["F.Cu", "B.Cu"] {
        let ends =
            routed.tracks.iter().filter(|t| t.layer == layer).flat_map(|t| [t.path[0], t.path[t.path.len() - 1]]);
        assert!(ends.into_iter().any(|p| dist(p, at) < 1e-6), "no track on {layer} ends in the middle of the pad");
    }
    for v in &routed.vias {
        let hole = Shape::disc(v.at, v.drill / 2.0 - 0.001);
        assert!(!layout.copper.iter().any(|c| c.kind == CopperKind::Pad && c.shape.touches(&hole)));
    }
    let mut layout = bare(&d);
    layout.mask[0].push(Shape::rect(8.0, 0.0, 9.0, 10.0));
    let p = problem(&layout, &d, &Manner::default(), &[]).0;
    let closed: Vec<_> = p.keepouts.iter().map(|k| (k.area, &k.layers[..])).collect();
    assert_eq!(closed, [([8.0, 0.0, 9.0, 10.0], &[0][..])]);
}

#[test]
fn holes_without_copper_and_slots_are_in_the_way() {
    let mut d = start(20.0, 10.0);
    d.at("A", "Two", 3.0, 5.0);
    d.at("B", "Two", 16.0, 5.0);
    d.net("X", &["A.1", "B.1"]);
    let d = d.whole();
    let mut layout = bare(&d);
    let slot = Shape::stroke(&[[10.0, 2.0], [10.0, 8.0]], 1.0);
    layout.holes.push(Hole {
        net: String::new(),
        shape: slot.clone(),
        size: 1.0,
        plated: false,
        name: "slot".into(),
        id: "s".into(),
        layers: vec![0, 1],
        via: false,
        slot: true,
        clearance: None,
    });
    let (p, routing) = problem(&layout, &d, &Manner::default(), &[]);
    let answer = gruenspan_route::route(&p, &mut |_| {});
    let (tracks, _) = route::tracks(&p, &answer, &routing, &layout.layers, &d);
    assert!(answer.nets[0].open.is_empty() && !tracks.is_empty());
    assert!(tracks.iter().all(|t| Shape::stroke(&t.path, t.width).distance(&slot) > 0.245));
}

#[test]
fn a_way_that_has_to_be_short_is_laid_first_and_on_one_layer() {
    let mut d = start(24.0, 14.0);
    d.at("U", "Six", 9.0, 7.0);
    d.at("C", "Six", 9.0, 2.0);
    d.at("A", "Two", 9.0, 4.5);
    d.at("B", "Two", 11.0, 9.5);
    d.net("N", &["U.2", "A.2", "C.3"]);
    d.net("M", &["U.3", "B.1", "C.2"]);
    d.net("K", &["U.1", "C.1", "A.1"]);
    d.require("path", &["A.2"], &["U.2"], 3.0);
    d.require("path", &["B.1"], &["U.3"], 3.0);
    let d = d.whole();
    let groups = route::first(&d, true);
    let of: Vec<_> = groups.iter().map(|g| (g.net.as_str(), g.pads.join(" "), g.weight)).collect();
    assert_eq!(of, [("M", "B.1 U.3".into(), 20.0 / 3.0), ("N", "A.2 U.2".into(), 20.0 / 3.0)]);
    passed(&d, None);
}

#[test]
fn an_area_kept_for_some_nets_has_no_other() {
    let mut d = start(24.0, 14.0);
    d.layers = texts(&["F.Cu"]);
    for (n, x, y) in [("A", 8.0, 7.0), ("B", 14.0, 7.0), ("C", 11.0, 2.0), ("E", 11.0, 12.0)] {
        d.at(n, "Two", x, y);
    }
    d.net("N", &["A.2", "B.1"]);
    d.net("M", &["C.1", "E.1"]);
    d.require("clear", &["A.1", "A.2", "B.1", "B.2"], &["N"], 1.0);
    let mut d = d.whole();
    let (_, layout) = joined(&d);
    assert_eq!(judge(&layout, Some(&d)).answers[0].state, State::Met);
    // without the wish the shortest way is along the pads
    let wish = d.requirements.clone();
    d.requirements.clear();
    let (_, layout) = joined(&d);
    assert_eq!(gruenspan_board::verdict::answers(&layout, &wish)[0].state, State::Failed);
}

#[test]
fn vias_join_fills_and_are_set_anew_each_time() {
    let mut d = start(24.0, 14.0);
    d.at("A", "Two", 4.0, 4.0);
    d.at("B", "Two", 18.0, 10.0);
    d.net("GND", &["A.1", "B.1"]);
    d.net("S", &["A.2", "B.2"]);
    d.fill("GND", &FACES).stitch = Some(3.0);
    d.ban(10.0, 0.0, 14.0, 14.0, &FACES, &["via"]);
    let built = passed(&d, None);
    let sewn: Vec<_> = built.routed.vias.iter().filter(|v| v.stitch).collect();
    assert!((12..=40).contains(&sewn.len()), "{}", sewn.len());
    assert!(!sewn.iter().any(|v| 9.7 < v.at[0] && v.at[0] < 14.3));
    let pads = Shape::union(built.layout.copper.iter().filter(|c| c.kind == CopperKind::Pad).map(|c| &c.shape));
    assert!(sewn.iter().all(|v| pads.distance(&Shape::disc(v.at, 0.3)) > 0.0));
    for (i, a) in sewn.iter().enumerate() {
        assert!(sewn[..i].iter().all(|b| dist(a.at, b.at) > 1.4));
    }
    assert_eq!(passed(&d, Some(&built.routed)).routed, built.routed);
    d.fills[0].stitch = None;
    assert!(!passed(&d, Some(&built.routed)).routed.vias.iter().any(|v| v.stitch));
}

#[test]
fn what_is_apart_is_counted() {
    let mut d = start(20.0, 10.0);
    d.at("A", "Two", 3.0, 3.0);
    d.at("B", "Two", 12.0, 3.0);
    d.net("X", &["A.1", "B.1"]);
    d.net("Y", &["A.2", "B.2"]);
    let mut layout = bare(&d);
    assert_eq!(apart(&layout), [("X".into(), 2), ("Y".into(), 2)].into());
    layout.track("Y", 0, &[[4.0, 3.0], [13.0, 3.0]], 0.2, "t0");
    assert_eq!(apart(&layout), [("X".into(), 2)].into());
}

#[test]
fn an_earlier_way_that_is_too_long_now_is_laid_anew() {
    let mut d = start(20.0, 10.0);
    d.at("A", "Two", 3.0, 3.0);
    d.at("B", "Two", 16.0, 3.0);
    d.net("X", &["A.2", "B.1"]);
    let mut d = d.whole();
    let mut before = passed(&d, None).routed;
    before.tracks[0].path = vec![[4.0, 3.0], [4.0, 8.0], [16.0, 8.0], [16.0, 3.0]];
    before.tracks.truncate(1);
    assert_eq!(passed(&d, Some(&before)).routed, before);
    d.require("length", &["X"], &[], 13.0);
    assert_ne!(passed(&d, Some(&before)).routed.tracks, before.tracks);
}
