//! Both boards, whole and broken, in all of their scenes: whether that does harm. For `models` and `strangers`.
use can_node::scenes::{guest, scenes};
use can_node::{CanNode, circuit};
use gruenspan::Circuit;
use gruenspan::fault::Fault;
use gruenspan::guest::Guest;
use gruenspan::models::Models;
use gruenspan::pairs::play;
use gruenspan::prelude::*;
use gruenspan::scene::{Scene, Verdict};
use gruenspan::sim::{Corner, Sim, Traces, Wave};
use gruenspan_parts::*;
use gruenspan_worlds::{car_12v, truck_24v};
use probe_wink::ProbeWink;
use std::collections::BTreeSet;
use std::fmt::Write as _;

/// The relay is on from 15 to 30 ms, with UP live and a load on both lines to the retractor.
fn swaps<'a>(c: &'a Circuit, p: &'a probe_wink::Ports) -> Scene<'a> {
    let lead = &p.lead;
    let sim = Sim::new(c)
        .drive_behind(lead.battery, Wave::step(0.0, 12.6, 0.0, 1e-4), ohms(0.05))
        .drive_behind(p.swap.control, Wave::pulse(0.0, 3.3, 15e-3, 30e-3, 1e-6), ohms(33.0))
        .drive_behind(lead.harness_up, Wave::Steady(12.0), ohms(0.1))
        .load(lead.harness_down, ohms(100.0))
        .load(lead.retractor_up, ohms(300.0))
        .load(lead.retractor_down, ohms(300.0));
    let live = volts(11.0).to(13.0);
    let dead = volts(-0.2).to(0.2);
    fn seen(at: impl Into<Node>, from: f64, till: f64) -> impl Fn(&Traces) -> (f64, f64) {
        let at = at.into();
        move |t| t.of(at).between(from, till).range()
    }
    Scene::new("the relay swaps", sim, seconds(45e-3), seconds(2e-5), (22e-3, 29e-3))
        .expect("the controller's supply", Esp32C3::TAKES, seen(p.logic, 12e-3, 45e-3))
        .expect("UP is live before", live, seen(lead.retractor_up, 12e-3, 14e-3))
        .expect("UP is dead while it is on", dead, seen(lead.retractor_up, 25e-3, 29e-3))
        .expect("DOWN is live while it is on", live, seen(lead.retractor_down, 25e-3, 29e-3))
        .expect("UP is live after", live, seen(lead.retractor_up, 41e-3, 45e-3))
}

/// `yes` if there is harm, and what.
fn harm(scene: &Scene, fault: &str, v: &Result<Verdict, String>) -> (&'static str, String) {
    let v = match v {
        Ok(v) => v,
        // where it stops, and what ngspice says of that
        Err(e) => {
            let says = |l: &&str| ["stopped at", "too small", "trouble", "ingular"].iter().any(|w| l.contains(w));
            return ("?", e.lines().filter(says).map(str::trim).collect::<Vec<_>>().join("; "));
        }
    };
    // that a part suffers from its own fault is no news
    let own = |who: &str| fault.strip_prefix(who).is_some_and(|rest| rest.starts_with(['.', ' ']));
    let mut v = v.clone();
    v.dead.retain(|d| !own(&d.0));
    (if v.held() { "no" } else { "yes" }, scene.tell(&v))
}

/// Every fault in the usual scenes, and each board in a car and in a truck, with the models of `with` in place of the parts' own. `only`: no more than these, each a board, a
/// scene and a fault with tabs between them.
pub fn played(node: &CanNode, with: &Models, only: Option<&BTreeSet<String>>) -> Result<String, String> {
    let wanted = |line: &str| only.is_none_or(|o| o.contains(line));
    let mut out = String::from("board\tscene\tfault\tharm\twhat\n");
    let (mut c, p) = circuit(node);
    let (mut wc, wp) = probe_wink::circuit(&ProbeWink::default());
    c.play_with(with)?;
    wc.play_with(with)?;
    let (c, wc) = (c, wc);
    let own = guest(&c, &p);
    let wink = probe_wink::guest::guest(&wc, &wp);
    let car = car_12v();
    let day = |s: &Scene| {
        ["an ordinary day", "the battery comes off while it is charged"].iter().any(|n| s.name.starts_with(n))
    };

    let mut faults = |board: &str, c: &Circuit, all: &[Scene]| -> Result<(), String> {
        let cases: Vec<Vec<Fault>> = [vec![]].into_iter().chain(c.faults("").into_iter().map(|f| vec![f])).collect();
        if only.is_some() {
            // scene by scene, each with its own faults
            for scene in all {
                let name = |f: &[Fault]| f.first().map_or("none".into(), |f| f.name(c));
                let cases: Vec<Vec<Fault>> = cases
                    .iter()
                    .filter(|f| wanted(&format!("{board}\t{}\t{}", scene.name, name(f))))
                    .cloned()
                    .collect();
                for (case, seen) in cases.iter().zip(play(c, std::slice::from_ref(scene), &cases)?) {
                    let (is, what) = harm(scene, &name(case), &seen[0]);
                    let _ = writeln!(out, "{board}\t{}\t{}\t{is}\t{what}", scene.name, name(case));
                }
            }
            return Ok(());
        }
        for (case, seen) in cases.iter().zip(play(c, all, &cases)?) {
            let name = case.first().map_or("none".into(), |f| f.name(c));
            for (scene, v) in all.iter().zip(&seen) {
                let (is, what) = harm(scene, &name, v);
                let _ = writeln!(out, "{board}\t{}\t{name}\t{is}\t{what}", scene.name);
            }
        }
        Ok(())
    };
    let mut there: Vec<Scene> = car.scenes(&wink).into_iter().filter(day).collect();
    there.push(swaps(&wc, &wp));
    if there.len() != 3 {
        return Err("a scene has another name now".into());
    }
    faults("can-node", &c, &scenes(&c, &p))?;
    faults("probe-wink", &wc, &there)?;

    for (corner, name) in [(Corner::Lows, "all low"), (Corner::Highs, "all high")] {
        let mut ends = |board: &str, c: &Circuit, all: Vec<Scene>| -> Result<(), String> {
            let all = all.into_iter().filter(|s| wanted(&format!("{board}\t{}, {name}\tnone", s.name)));
            let all: Vec<Scene> = all.map(|s| s.with(|sim| sim.at(corner))).collect();
            for (scene, v) in all.iter().zip(&play(c, &all, &[vec![]])?[0]) {
                let (is, what) = harm(scene, "", v);
                let _ = writeln!(out, "{board}\t{}, {name}\tnone\t{is}\t{what}", scene.name);
            }
            Ok(())
        };
        ends("can-node", &c, scenes(&c, &p))?;
        ends("probe-wink", &wc, vec![swaps(&wc, &wp)])?;
    }
    let mut lives = |board: &str, guest: &Guest| -> Result<(), String> {
        for place in [car_12v(), truck_24v()] {
            if only.is_some_and(|o| !o.iter().any(|l| l.starts_with(&format!("{board}\t{}: ", place.name)))) {
                continue;
            }
            for met in place.receive(guest)?.met {
                let is = match &met.wrong {
                    None => "no",
                    Some(w) if w.contains("nobody can tell") => "?",
                    Some(_) => "yes",
                };
                let far = met.reach.as_ref().map_or_else(|e| e.clone(), |r| r.how_far());
                let what = met.wrong.unwrap_or_default();
                let _ = writeln!(out, "{board}\t{}: {}\tnone\t{is}\t{what} [{far}]", place.name, met.event);
            }
        }
        Ok(())
    };
    lives("can-node", &own)?;
    lives("probe-wink", &wink)?;
    Ok(out)
}

/// Both boards whole, in the scenes that they are built for, with these models: what comes of it, in ngspice's words if it finds no solution.
#[allow(dead_code)]
pub fn whole(node: &CanNode, with: &Models) -> Result<String, String> {
    let (mut c, p) = circuit(node);
    let (mut wc, wp) = probe_wink::circuit(&ProbeWink::default());
    c.play_with(with)?;
    wc.play_with(with)?;
    let mut out = String::new();
    for (board, c, all) in [("can-node", &c, scenes(&c, &p)), ("probe-wink", &wc, vec![swaps(&wc, &wp)])] {
        for (scene, v) in all.iter().zip(&play(c, &all, &[vec![]])?[0]) {
            let said =
                v.as_ref().map_or_else(|e| format!("NOTHING: {e}"), |v| format!("{} {}", v.held(), scene.tell(v)));
            let _ = writeln!(out, "{board}, {}: {said}", scene.name);
        }
    }
    Ok(out)
}
