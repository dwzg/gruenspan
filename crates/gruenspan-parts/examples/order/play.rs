//! What is done to a board, and what is looked at.
use super::board::Board;
use gruenspan::prelude::*;
use gruenspan::sim::{Sim, Traces, Wave, stands};

/// The cells are put in at 0, the button is pushed at `PUSH`, and all ends at `END`. In seconds.
const PUSH: f64 = 600.0;
const END: f64 = 1500.0;
/// Below this no LED shines, not even in the dark, and nothing is taken from the cells.
const DARK: f64 = 10e-6;
const NOTHING: f64 = 1e-6;

pub struct Scene {
    pub name: &'static str,
    /// Three of them, and what is in series with them.
    cells: (f64, f64),
    /// From when on the button is closed, and till when.
    pushes: &'static [(f64, f64)],
}

const ORDINARY: (f64, f64) = (3.9, 0.6);

pub const SCENES: [Scene; 11] = [
    Scene { name: "the cells are put in", cells: ORDINARY, pushes: &[] },
    Scene { name: "a short push", cells: ORDINARY, pushes: &[(PUSH, 0.2)] },
    Scene { name: "a long push", cells: ORDINARY, pushes: &[(PUSH, 5.0)] },
    Scene { name: "a second push after 60 s", cells: ORDINARY, pushes: &[(PUSH - 60.0, 0.2), (PUSH, 0.2)] },
    // (for the example `strike`)
    Scene { name: "a second push after 120 s", cells: ORDINARY, pushes: &[(PUSH - 120.0, 0.2), (PUSH, 0.2)] },
    Scene { name: "a button that is stuck", cells: ORDINARY, pushes: &[(PUSH, 1e4)] },
    Scene { name: "a short push, fresh cells", cells: (4.8, 0.45), pushes: &[(PUSH, 0.2)] },
    Scene { name: "a short push, a fifth left", cells: (3.3, 0.9), pushes: &[(PUSH, 0.2)] },
    Scene { name: "a short push, empty cells", cells: (2.4, 3.0), pushes: &[(PUSH, 0.2)] },
    Scene { name: "the cells the wrong way round", cells: (-4.8, 0.45), pushes: &[(PUSH, 0.2)] },
    // added once the customer had said that they care
    Scene { name: "one cell the wrong way round", cells: (1.6, 0.45), pushes: &[(PUSH, 0.2)] },
];

/// What is looked at, its unit, and below what it is nothing.
pub const LOOKS: [(&str, &str, f64); 7] = [
    ("how much it shines a second later", "mA", DARK * 1e3),
    ("how long until half of that is left", "s", 1.0),
    ("how long until a tenth of that is left", "s", 1.0),
    ("how much it shines in the end", "mA", DARK * 1e3),
    ("what it takes from the cells before", "uA", NOTHING * 1e6),
    ("what it takes while it shines", "mA", NOTHING * 1e3),
    ("what it takes in the end", "uA", NOTHING * 1e6),
];

/// What one board does in one run, in the units of `LOOKS`. Where there is no light nobody asks how long.
fn seen(board: &Board, scene: &Scene, t: &Traces) -> Vec<Option<f64>> {
    let from = scene.pushes.last().map_or(0.0, |p| p.0);
    let shines = |at: f64| board.leds.iter().map(|a| t.current(*a).at(at)).sum::<f64>();
    let takes = |from: f64, till: f64| t.current(board.meter).between(from, till).mean().abs();
    let light = shines(from + 1.0);
    let till = |share: f64| {
        let moments = t.current(board.leds[0]);
        let last = moments.points().map(|p| p.0).filter(|at| *at > from && shines(*at) >= light * share).last();
        (light > DARK).then(|| last.unwrap_or(from) - from)
    };
    let half = till(0.5);
    vec![
        Some(light * 1e3),
        half,
        till(0.1),
        Some(shines(END - 0.5) * 1e3),
        scene.pushes.first().map(|p| takes(p.0 - 20.0, p.0 - 1.0) * 1e6),
        half.map(|half| takes(from + 0.5, from + half.max(1.0)) * 1e3),
        Some(takes(END - 20.0, END) * 1e6),
    ]
}

pub type Range = Option<(f64, f64)>;

/// What a board does in a scene, over all tolerances, and which parts do not stand it.
pub fn play(board: &Board, scene: &Scene) -> Result<(Vec<Range>, Vec<String>), String> {
    let (volts, behind) = scene.cells;
    let mut on = vec![(0.0, 0.0)];
    for (at, long) in scene.pushes {
        on.extend([(*at, 0.0), (at + 1e-3, 1.0)]);
        if at + long < END {
            on.extend([(at + long, 1.0), (at + long + 1e-3, 0.0)]);
        }
    }
    let sim = Sim::new(&board.c).drive_behind(board.cells[0], Wave::step(0.0, volts, 0.0, 1e-3), ohms(behind)).switch(
        board.button[0],
        board.button[1],
        ohms(0.1),
        Wave::Points(on),
    );
    // (with steps of 0.25 s the equations gave 33 V once where 2.4 V go in, with 0.1 s and 0.05 s they do not)
    let runs = sim.corners(6, seconds(END), seconds(0.1))?;
    let all: Vec<_> = runs.iter().map(|t| seen(board, scene, t)).collect();
    let range = |n: usize| {
        let one: Vec<f64> = all.iter().filter_map(|s| s[n]).collect();
        let ends = one.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |r, x| (r.0.min(*x), r.1.max(*x)));
        (!one.is_empty()).then_some(ends)
    };
    let from = scene.pushes.last().map_or(1.0, |p| p.0 + 1.0);
    if range(0).is_some_and(|(lo, hi)| lo < DARK * 1e3 && hi > DARK * 1e3) {
        let dark = runs.iter().zip(&all).filter(|(_, s)| s[0] < Some(DARK * 1e3)).map(|(t, _)| t.corner.to_string());
        eprintln!("{}: dark with {}", scene.name, dark.collect::<Vec<_>>().join(", "));
    }
    let hurt = stands(&runs, (from, from + 60.0)).failed().map(|c| format!("{} {}", c.path, c.text)).collect();
    Ok(((0..LOOKS.len()).map(range).collect(), hurt))
}

/// Three digits.
pub fn short(x: f64) -> String {
    if x.abs() < 5e-3 {
        return "0".into();
    }
    let digits = (2 - x.abs().max(1e-3).log10().floor() as i32).max(0) as usize;
    format!("{x:.digits$}")
}
