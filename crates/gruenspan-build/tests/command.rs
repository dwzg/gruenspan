//! The command: what it writes and what it ends with.
use gruenspan::design::*;
use gruenspan_board::footprint::{Footprint, Pad, file_of};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// Two parts of two pads, joined, with their footprint beside them.
fn small(folder: &str) -> (PathBuf, Design) {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(folder);
    if folder.exists() {
        std::fs::remove_dir_all(&folder).unwrap();
    }
    let print = file_of(&folder.join("parts/footprints"), "Lib:Two");
    std::fs::create_dir_all(print.parent().unwrap()).unwrap();
    let pad = |i: usize| Pad {
        copper: vec!["front".into()],
        mask: vec![Side::Front],
        ..Pad::new(&(i + 1).to_string(), [i as f64, 0.0], [0.6, 0.6])
    };
    let two = Footprint { name: "Lib:Two".into(), pads: (0..2).map(pad).collect(), ..Footprint::default() };
    std::fs::write(print, two.to_json()).unwrap();

    let mut d = Design::new("small");
    d.edge.size = Some([20.0, 10.0]);
    d.limits = Limits {
        edge: 0.3,
        hole: 0.25,
        hole_to_hole: 0.25,
        clearance: 0.1,
        track: 0.1,
        via: 0.45,
        ring: 0.1,
        drill: 0.2,
    };
    for name in ["A", "B"] {
        d.parts.insert(name.into(), Component { footprint: "Lib:Two".into(), ..Component::default() });
    }
    for (name, pads) in [("X", ["A.1", "B.2"]), ("GND", ["A.2", "B.1"])] {
        d.nets.insert(name.into(), Net { pads: pads.map(String::from).to_vec(), ..Net::default() });
    }
    (folder, d)
}

fn run(folder: &Path, design: &Design, more: &[&str]) -> Output {
    std::fs::write(folder.join("design.json"), design.to_json()).unwrap();
    let mut command = Command::new(env!("CARGO_BIN_EXE_gruenspan-build"));
    command.arg(folder.join("design.json")).args(more).output().unwrap()
}

fn asked(kind: &str, of: &str, limit: Option<f64>) -> Requirement {
    let of = if of.is_empty() { vec![] } else { vec![of.to_string()] };
    Requirement {
        kind: kind.into(),
        why: "a test".into(),
        text: "look at it".into(),
        of,
        limit,
        ..Requirement::default()
    }
}

#[test]
fn it_writes_a_board_and_says_by_its_code_how_good_that_is() {
    let (folder, mut d) = small("codes");
    let file = |name: &str| std::fs::read_to_string(folder.join(name)).unwrap();
    let out = run(&folder, &d, &[]);
    assert_eq!(out.status.code(), Some(0), "{}", String::from_utf8_lossy(&out.stderr));
    assert!(String::from_utf8_lossy(&out.stdout).starts_with("passed"));
    let (layout, verdict) = (file("layout.json"), file("verdict.json"));
    assert_eq!(serde_json::from_str::<serde_json::Value>(&verdict).unwrap()["state"], "passed");

    let fab = |name: &str| folder.join("fab").join(name).exists();
    assert!(fab("small-gerbers.zip") && fab("small-F_Cu.gbr") && fab("small-assembly-front.svg"));

    // begun from what is there, or anew: the same board
    assert_eq!(run(&folder, &d, &[]).status.code(), Some(0));
    assert_eq!(file("layout.json"), layout);
    assert_eq!(run(&folder, &d, &["--anew"]).status.code(), Some(0));
    assert_eq!(file("layout.json"), layout);

    // something no check can tell is no pass, something wrong is a failure
    d.requirements = vec![asked("other", "", None)];
    assert_eq!(run(&folder, &d, &[]).status.code(), Some(2));
    assert!(fab("small-F_Cu.gbr"));
    d.requirements = vec![asked("length", "X", Some(0.01))];
    assert_eq!(run(&folder, &d, &["--tries", "1"]).status.code(), Some(1));
    assert!(file("verdict.json").contains("\"failed\""));
    assert!(!fab("small-F_Cu.gbr") && !fab("small-gerbers.zip")); // nobody may order that by mistake

    // a design that is not whole: said, and nothing is touched
    let layout = file("layout.json");
    d.nets.remove("GND");
    let out = run(&folder, &d, &[]);
    assert_eq!(out.status.code(), Some(3));
    assert!(String::from_utf8_lossy(&out.stderr).contains("A.2 is in no net"));
    assert_eq!(file("layout.json"), layout);
}

#[test]
fn it_says_what_it_does_not_understand() {
    let (folder, d) = small("words");
    for (more, said) in
        [(&["--fast"][..], "--fast is not known"), (&["--tries"], "needs a value"), (&["--tries", "x"], "number")]
    {
        let out = run(&folder, &d, more);
        assert_eq!(out.status.code(), Some(3));
        assert!(String::from_utf8_lossy(&out.stderr).contains(said));
    }
    let out = run(&folder, &d, &["--footprints", "nowhere"]);
    assert_eq!(out.status.code(), Some(3));
    assert!(String::from_utf8_lossy(&out.stderr).contains("Lib:Two"));
}
