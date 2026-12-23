//! Footprints: read from a library file, kept as JSON, placed.
use gruenspan::design::{Side, Spot};
use gruenspan_board::footprint::{Corner, Footprint, Margins, Pad};
use gruenspan_board::kicad::{footprint, take};
use gruenspan_board::layout::{CopperKind, Layout, Unread};
use gruenspan_board::shape::Shape;

const MOD: &str = r#"(footprint "X" (version 20241229) (generator "pcbnew") (generator_version "9.0") (layer "F.Cu")
 (descr "a test") (attr smd) (solder_mask_margin 0.05) (net_tie_pad_groups "1, 2")
 (property "Reference" "REF**" (at 0 0 0) (layer "F.SilkS"))
 (fp_text user "hello" (at 1 2) (layer "F.Cu"))
 (fp_line (start -2 -2) (end 2 -2) (stroke (width 0.05) (type solid)) (layer "F.CrtYd"))
 (fp_line (start 2 -2) (end 2 1) (stroke (width 0.05) (type solid)) (layer "F.CrtYd"))
 (fp_line (start 2 1) (end -2 1) (stroke (width 0.05) (type solid)) (layer "F.CrtYd"))
 (fp_line (start -2 1) (end -2 -2) (stroke (width 0.05) (type solid)) (layer "F.CrtYd"))
 (fp_line (start -1 0) (end 1 0) (stroke (width 0.2) (type solid)) (layer "F.Cu"))
 (fp_circle (center -1.5 -1.5) (end -1.4 -1.5) (stroke (width 0) (type solid)) (fill yes) (layer "F.SilkS"))
 (pad "1" smd roundrect (at -1 0 90) (size 1 0.5) (layers "F.Cu" "F.Mask" "F.Paste") (roundrect_rratio 0.25)
  (chamfer_ratio 0.2) (chamfer top_left) (solder_paste_margin -0.05) (solder_paste_margin_ratio -0.00000001))
 (pad "2" thru_hole oval (at 1 0) (size 1.2 0.8) (drill oval 0.6 0.4 (offset 0.1 0)) (layers "*.Cu" "*.Mask")
  (zone_connect 2))
 (pad "" smd rect (at 0 -1) (size 0.4 0.2) (layers "F.Paste"))
 (pad "" np_thru_hole circle (at 0 0.6) (size 0.5 0.5) (drill 0.5) (layers "*.Cu" "*.Mask"))
 (zone (layers "In1.Cu") (name "quiet") (connect_pads (clearance 0)) (min_thickness 0.25)
  (keepout (tracks not_allowed) (vias not_allowed) (pads allowed) (copperpour not_allowed) (footprints allowed))
  (polygon (pts (xy -1 0.5) (xy 1 0.5) (xy 1 1) (xy -1 1)))))"#;

fn placed(f: &Footprint, spot: Spot, margins: Margins) -> Layout {
    let mut l = Layout::new("b", &["F.Cu", "In1.Cu", "In2.Cu", "B.Cu"], None);
    f.place(&mut l, "U1", &spot, |p| format!("N{}", p.number), margins);
    l
}

fn near(a: [f64; 2], b: [f64; 2]) -> bool {
    (a[0] - b[0]).abs() < 1e-6 && (a[1] - b[1]).abs() < 1e-6
}

#[test]
fn a_library_file_is_read_and_says_what_is_missing() {
    let f = footprint(MOD, "Lib:X").unwrap();
    let [one, two, paste, bare] = &f.pads[..] else { panic!("four pads") };
    assert_eq!((one.number.as_str(), one.turn, one.radius, one.cut), ("1", 90.0, 0.125, 0.1));
    assert_eq!(
        (&one.copper[..], &one.corners[..], one.mask_margin),
        (&["front".into()][..], &[Corner::TopLeft][..], Some(0.05))
    );
    assert_eq!(
        (&two.copper.join(" ")[..], &two.drill[..], two.offset),
        ("front inner back", &[0.6, 0.4][..], [0.1, 0.0])
    );
    assert!(two.plated && two.join.as_deref() == Some("solid") && !bare.plated && !bare.drill.is_empty());
    assert!(paste.copper.is_empty() && paste.mask.is_empty() && paste.paste == [Side::Front]);
    assert_eq!((&f.ties[..], &f.flags[..]), (&[vec!["1".into(), "2".into()]][..], &["smd".to_string()][..]));
    assert_eq!(f.bans[0].bans, [CopperKind::Track, CopperKind::Via, CopperKind::Pour]);
    assert_eq!(f.unread, [Unread("text or picture on copper".into(), 1.0, 2.0)]);
    assert_eq!((f.source["from"].as_str(), f.source["sha256"].len()), ("Lib:X", 64));
    let more = footprint(&MOD.replace("(zone_connect 2)", "(remove_unused_layers yes)"), "Lib:X").unwrap();
    assert!(more.unread.len() == 2 && more.unread[1].0.contains("without rings"));
}

#[test]
fn json_keeps_everything_and_refuses_what_it_does_not_know() {
    let f = footprint(MOD, "Lib:X").unwrap();
    let text = f.to_json();
    assert_eq!(Footprint::from_json(&text).unwrap(), f);
    for (old, new, why) in [
        ("mask_margin", "mask_gap", "mask_gap"), // a limit it does not know must not be lost in silence
        ("\"format\": 1", "\"format\": 2", "format"),
        ("[0.6,0.4]", "[0.6]", "drill"),
    ] {
        assert!(text.contains(old), "{text}");
        assert!(Footprint::from_json(&text.replace(old, new)).unwrap_err().contains(why), "{old}");
    }
}

#[test]
fn a_shape_it_does_not_know_is_an_error() {
    assert!(footprint(&MOD.replace("smd roundrect", "smd star"), "Lib:X").unwrap_err().contains("star"));
    assert!(footprint("(kicad_pcb)", "Lib:X").is_err() && footprint("(footprint", "Lib:X").is_err());
}

#[test]
fn files_of_kicad_5() {
    let f = footprint(
        "(module old (layer F.Cu) (tedit 5A02) (fp_arc (start 0 0) (end 1 0) (angle 90) (layer F.SilkS) (width 0.1))
         (pad 1 smd rect (at 0 0) (size 1 2) (layers F.Cu F.Mask)))",
        "Lib:old",
    )
    .unwrap();
    assert!(f.pads[0].size == [1.0, 2.0] && near(*f.drawings[0].path.last().unwrap(), [0.0, 1.0]), "clockwise");
}

#[test]
fn on_the_back_it_is_mirrored_with_its_layers() {
    let f = footprint(MOD, "Lib:X").unwrap();
    let front = placed(&f, Spot::default(), Margins::default());
    let back = placed(&f, Spot { side: Side::Back, ..Spot::default() }, Margins::default());
    let (a, b) = (&front.copper[0], &back.copper[0]);
    let [x, y] = a.shape.centroid(); // the cut corner moves it
    assert!(a.layer == 0 && b.layer == 3 && y != 0.0 && near(b.shape.centroid(), [x, -y]));
    assert!(back.paste[0].is_empty() && back.paste[1].len() == 2);
    assert!(back.parts[0].front.is_none());
    assert_eq!(back.parts[0].back.as_ref().unwrap().bounds(), [-2.0, -1.0, 2.0, 2.0]);
    assert_eq!((&front.keepouts[0].layers[..], &back.keepouts[0].layers[..]), (&[1][..], &[2][..]));
    assert!(front.copper[0].joined.contains(&front.copper[1].id), "the net tie");
}

#[test]
fn turning_is_anticlockwise_on_the_sheet() {
    let f = Footprint { pads: vec![Pad::new("1", [1.0, 0.0], [0.2, 0.2])], ..Footprint::default() };
    let l = placed(&f, Spot { at: [5.0, 5.0], turn: 90.0, side: Side::Front }, Margins::default());
    assert!(near(l.copper[0].shape.centroid(), [5.0, 4.0]));
}

#[test]
fn openings_are_larger_or_smaller_than_the_pad() {
    let pad = |n: &str, x: f64| Pad::new(n, [x, 0.0], [1.0, 1.0]);
    let pads = vec![
        pad("1", 0.0),
        Pad { mask_margin: Some(0.2), paste_margin: Some(-0.1), ..pad("2", 3.0) },
        Pad { copper: vec![], mask: vec![], ..pad("", 6.0) },
    ];
    let margins = Margins { mask: 0.1, paste: 0.0, paste_ratio: -0.1 };
    let l = placed(&Footprint { pads, ..Footprint::default() }, Spot::default(), margins);
    let wide =
        |all: &[Shape]| all.iter().map(|s| s.bounds()).map(|b| ((b[2] - b[0]) * 1e3).round() / 1e3).collect::<Vec<_>>();
    assert_eq!((wide(&l.mask[0]), wide(&l.paste[0])), (vec![1.2, 1.4], vec![0.8, 0.6, 1.0]));
    let cut = Pad { cut: 0.2, corners: vec![Corner::TopLeft], paste_margin: Some(-0.1), ..pad("1", 0.0) };
    let l = placed(&Footprint { pads: vec![cut], ..Footprint::default() }, Spot::default(), Margins::default());
    assert!((l.paste[0][0].area() - (0.64 - 0.16 * 0.16 / 2.0)).abs() < 1e-6, "the cut shrinks with the pad");
}

#[test]
fn the_project_keeps_its_copy() {
    let root = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("take");
    let _ = std::fs::remove_dir_all(&root);
    let (library, parts) = (root.join("libs"), root.join("parts"));
    std::fs::create_dir_all(library.join("Lib.pretty")).unwrap();
    std::fs::write(library.join("Lib.pretty/X.kicad_mod"), MOD).unwrap();
    let f = take(&parts, "Lib:X", &[root.join("nowhere"), library.clone()]).unwrap();
    assert_eq!(f.name, "Lib:X");
    std::fs::remove_file(library.join("Lib.pretty/X.kicad_mod")).unwrap();
    assert_eq!(take(&parts, "Lib:X", &[]).unwrap(), f, "it needs the library no more");
    assert!(take(&parts, "Lib:Y", &[library]).unwrap_err().contains("Lib:Y: not in"));
}
