//! The finished board against the design. What a checker has to find in broken boards is tested with probe-wink.
use gruenspan::design::Design;
use gruenspan_board::board::{Routed, finished, footprints, problems};
use gruenspan_board::verdict::{Outcome, State, judge};
use std::path::Path;

#[test]
fn the_finished_board_keeps_every_rule() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR"));
    let read = |name: &str| std::fs::read_to_string(folder.join(name)).unwrap();
    let design = Design::from_json(&read("design.json")).unwrap();
    let (prints, wrong) = footprints(&design, &folder.join("parts/footprints"));
    assert!(wrong.is_empty(), "{wrong:?}");
    assert_eq!(problems(&design, &prints), [""; 0]);
    let mut routed = Routed::from_json(&read("layout.json")).unwrap();
    let judged = |routed: &Routed| judge(&finished(&design, &prints, routed).unwrap().0, Some(&design));
    let v = judged(&routed);
    assert_eq!(v.state, Outcome::Passed, "{v}");
    assert!(v.answers.len() == design.requirements.len() && v.answers.iter().all(|a| a.state == State::Met));

    let before = routed.tracks.len();
    routed.tracks.retain(|t| t.net != "CAN_H");
    assert!(routed.tracks.len() < before && judged(&routed).state == Outcome::Failed);
}
