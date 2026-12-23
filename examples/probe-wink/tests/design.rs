use gruenspan::Names;
use gruenspan::design::Design;
use std::path::Path;

/// The files in the repository are what the program writes, and no part gets another reference.
#[test]
fn design_json_and_names_json_are_up_to_date() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR"));
    let kept = Names::load(folder.join("names.json")).unwrap();
    let mut names = kept.clone();
    let (_, design) = probe_wink::board(&mut names).unwrap();
    assert_eq!(names, kept);
    let text = std::fs::read_to_string(folder.join("design.json")).unwrap();
    assert!(text == design.to_json(), "run: cargo run -p probe-wink");
    assert_eq!(Design::from_json(&text).unwrap(), design);
}
