//! The finished board against the design, and the same board broken in ways a checker has to find.
use gruenspan::design::Design;
use gruenspan_board::board::{Footprints, Routed, draw, finished, footprints, problems};
use gruenspan_board::layout::CopperKind;
use gruenspan_board::pour::filled;
use gruenspan_board::shape::Shape;
use gruenspan_board::verdict::{Outcome, State, Verdict, judge};
use gruenspan_build::{Options, build};
use std::collections::BTreeSet;
use std::path::Path;

struct Board {
    design: Design,
    prints: Footprints,
    routed: Routed,
}

fn board() -> Board {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR"));
    let read = |name: &str| std::fs::read_to_string(folder.join(name)).unwrap();
    let design = Design::from_json(&read("design.json")).unwrap();
    let (prints, wrong) = footprints(&design, &folder.join("parts/footprints"));
    assert!(wrong.is_empty(), "{wrong:?}");
    let routed = Routed::from_json(&read("layout.json")).unwrap();
    Board { design, prints, routed }
}

impl Board {
    fn judged(&self) -> Verdict {
        judge(&finished(&self.design, &self.prints, &self.routed).unwrap().0, Some(&self.design))
    }
}

/// What is found after a change, by kind, with what a requirement that failed was about.
fn after(change: impl Fn(&mut Board)) -> Vec<String> {
    let mut b = board();
    change(&mut b);
    let v = b.judged();
    assert_eq!(v.state, Outcome::Failed, "{v}");
    let failed = v.answers.iter().filter(|a| a.state == State::Failed).map(|a| a.requirement.kind.clone());
    let mut all: Vec<String> = v.report.findings.iter().map(|f| f.kind.clone()).chain(failed).collect();
    all.sort();
    all.dedup();
    all
}

#[test]
fn the_finished_board_keeps_every_rule() {
    let b = board();
    assert_eq!(problems(&b.design, &b.prints), [""; 0]);
    let v = b.judged();
    assert_eq!(v.state, Outcome::Passed, "{v}");
    assert!(!v.report.unchecked.iter().any(|u| u == "silkscreen"));
    assert!(v.answers.len() == b.design.requirements.len() && v.answers.iter().all(|a| a.state == State::Met));
}

#[test]
fn a_broken_board_does_not_pass() {
    let has = |found: Vec<String>, kind: &str| assert!(found.iter().any(|k| k == kind), "{kind}: {found:?}");
    has(after(|b| b.routed.vias.iter_mut().for_each(|v| v.drill = v.size - 0.1)), "ring");
    has(after(|b| b.routed.tracks.iter_mut().for_each(|t| t.width = 0.05)), "track");
    has(after(|b| b.routed.tracks.iter_mut().flat_map(|t| &mut t.path).for_each(|p| p[0] += 0.4)), "short");
    has(after(|b| b.routed.spots.get_mut("U1").unwrap().at[0] += 5.0), "courtyards");
    has(after(|b| b.routed.spots.get_mut("K1").unwrap().at[0] += 60.0), "edge");
    has(after(|b| b.design.edge.size = b.design.edge.size.map(|s| [s[0] - 1.0, s[1]])), "edge");
    has(after(|b| b.design.fills.clear()), "open");
    has(after(|b| b.design.texts.iter_mut().for_each(|t| t.size = Some(4.0))), "silkscreen");
}

/// The checker does not take the fills' word for anything: one a little too large, and one beside its place.
#[test]
fn wrong_fills_are_found() {
    let b = board();
    let whole = filled(draw(&b.design, &b.prints, &b.routed).unwrap());
    let kinds = |change: &dyn Fn(&Shape) -> Shape| {
        let mut l = whole.clone();
        l.copper.iter_mut().filter(|c| c.kind == CopperKind::Pour).for_each(|c| c.shape = change(&c.shape));
        judge(&l, Some(&b.design)).report.findings.into_iter().map(|f| f.kind).collect::<BTreeSet<String>>()
    };
    assert!(kinds(&|s| s.clone()).is_empty());
    let large = kinds(&|s| s.grown(0.05));
    assert!(large.contains("clearance") && large.contains("edge") && !large.contains("short"), "{large:?}");
    let beside = kinds(&|s| s.moved(|p| [p[0] + 0.5, p[1]]));
    assert!(beside.contains("short") && beside.contains("hole"), "{beside:?}");
}

/// One track left out, for every sixth: something has to be found. Not so for the ground, which its fills
/// join, and for a stub under a via that touches the pad anyway.
#[test]
fn a_missing_track_is_noticed() {
    let whole = board();
    let tracks = whole.routed.tracks.len();
    let missed: Vec<usize> = std::thread::scope(|s| {
        let part = |k: usize| {
            let mut found = vec![];
            for i in (k..tracks).step_by(4 * 6) {
                let mut b = board();
                let gone = b.routed.tracks.remove(i);
                let long: f64 = gone.path.windows(2).map(|w| (w[0][0] - w[1][0]).hypot(w[0][1] - w[1][1])).sum();
                if gone.net != "GND" && long > 1.0 && b.judged().state == Outcome::Passed {
                    found.push(i);
                }
            }
            found
        };
        let all: Vec<_> = (0..4).map(|k| s.spawn(move || part(k))).collect();
        all.into_iter().flat_map(|t| t.join().unwrap()).collect()
    });
    assert!(missed.is_empty(), "tracks {missed:?} of {tracks}");
}

#[test]
fn a_layout_is_written_as_it_was_read() {
    let text = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("layout.json")).unwrap();
    let mut routed = Routed::from_json(&text).unwrap();
    routed.tracks.reverse();
    routed.vias.reverse();
    assert_eq!(routed.to_json(), text);
}

/// Building it again from its layout keeps every part and track where it is.
#[test]
fn a_build_that_has_nothing_to_do_changes_nothing() {
    let b = board();
    let built = build(&b.design, &b.prints, Some(&b.routed), &Options::default()).unwrap();
    assert_eq!(built.verdict.state, Outcome::Passed, "{}", built.verdict);
    let text = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("layout.json")).unwrap();
    assert_eq!(built.routed.to_json(), text);
}
