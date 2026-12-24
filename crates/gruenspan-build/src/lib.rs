//! From a design to a checked board: place, route, fill, print, judge.
//!
//! The solvers propose and the verdict decides. Several placements are tried and routed until one has nothing wrong with
//! it; if none has, the best one is kept and what is wrong with it is said. What an earlier build made stays where the
//! design still allows it.
//!
//! ```no_run
//! use gruenspan::design::Design;
//! use gruenspan_board::board::footprints;
//! use gruenspan_build::{Options, build};
//!
//! let design = Design::from_json(&std::fs::read_to_string("design.json").unwrap()).unwrap();
//! let (prints, missing) = footprints(&design, "parts/footprints".as_ref());
//! assert!(missing.is_empty());
//! let built = build(&design, &prints, None, &Options::default()).unwrap();
//! println!("{}", built.verdict);
//! std::fs::write("layout.json", built.routed.to_json()).unwrap();
//! ```
mod cover;
pub mod place;
pub mod route;

use gruenspan::design::{Design, Requirement};
use gruenspan_board::board::{Footprints, Routed, draw, finished, problems};
use gruenspan_board::check::check;
use gruenspan_board::layout::Layout;
use gruenspan_board::shape::dist;
use gruenspan_board::silk::print;
use gruenspan_board::verdict::{State, Verdict, answers, judge};
use gruenspan_fab::assembly::numberless;
use place::{Placed, Spots, place};
use route::{Job, VIA, Ways};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::{AtomicUsize, Ordering};

/// Placements routed side by side.
const SIDE: u64 = 4;
/// Placements made and routed at most if nothing else is said. On probe-wink about one in four comes out with nothing
/// wrong, so 12 of them would leave one such board in twenty-five without.
const TRIES: u64 = 24;

/// What a build made.
#[derive(Clone, Debug)]
pub struct Built {
    /// Places, tracks and vias: what is kept as `layout.json`.
    pub routed: Routed,
    /// The board as geometry, with its fills and print.
    pub layout: Layout,
    pub verdict: Verdict,
    /// What is not wrong and still worth knowing.
    pub notes: Vec<String>,
}

pub struct Options<'a> {
    /// Placements that are made and routed at most; the first four that hold a good one are the last.
    pub tries: u64,
    /// Is told how it goes.
    pub say: &'a (dyn Fn(&str) + Sync),
}

impl Default for Options<'_> {
    fn default() -> Self {
        Options { tries: TRIES, say: &|_| {} }
    }
}

/// The reference or number before a mark.
fn stub(text: &str, mark: char) -> &str {
    text.split_once(mark).map_or(text, |t| t.0)
}

/// The places the design itself fixes.
fn spots_of(design: &Design) -> impl Iterator<Item = (String, gruenspan::design::Spot)> {
    design.parts.iter().filter_map(|(n, p)| Some((n.clone(), p.fixed.clone()?)))
}

/// `f` of each, as many at a time as there are processors, in the order of `all`.
fn side_by_side<T: Sync, R: Send>(all: &[T], f: impl Fn(&T) -> R + Sync) -> Vec<R> {
    let next = AtomicUsize::new(0);
    let work = || {
        let mut done = vec![];
        while let Some((i, one)) = Some(next.fetch_add(1, Ordering::Relaxed)).and_then(|i| Some((i, all.get(i)?))) {
            done.push((i, f(one)));
        }
        done
    };
    let runs = std::thread::available_parallelism().map_or(1, usize::from).min(all.len());
    let mut out: Vec<(usize, R)> = std::thread::scope(|s| {
        let all: Vec<_> = (0..runs).map(|_| s.spawn(work)).collect();
        all.into_iter().flat_map(|r| r.join().expect("work that does not panic")).collect()
    });
    out.sort_by_key(|r| r.0);
    out.into_iter().map(|r| r.1).collect()
}

/// Does a finding only say that something is not joined yet?
fn unjoined(kind: &str) -> bool {
    matches!(kind, "open" | "loose")
}

impl Built {
    /// Lower is better.
    fn score(&self) -> (usize, usize, usize, f64) {
        let v = &self.verdict;
        let kinds: Vec<&str> = v.differences.iter().chain(&v.report.findings).map(|f| f.kind.as_str()).collect();
        let open = kinds.iter().filter(|k| **k == "open").count();
        let failed = v.answers.iter().filter(|a| a.state == State::Failed).count();
        let vias = self.routed.vias.iter().filter(|v| !v.stitch).count() as f64 * VIA;
        let tracks = self.routed.tracks.iter().flat_map(|t| t.path.windows(2)).map(|w| dist(w[0], w[1])).sum::<f64>();
        (kinds.len() - open, open, failed, vias + tracks)
    }

    fn better(self, other: Built) -> Built {
        if other.score() < self.score() { other } else { self }
    }

    /// Is nothing wrong that a solver could mend?
    fn fine(&self, given: &BTreeSet<String>) -> bool {
        let v = &self.verdict;
        v.differences.is_empty()
            && v.report.findings.iter().all(|f| given.contains(&f.text))
            && v.answers.iter().all(|a| a.state != State::Failed)
    }

    /// The nets whose tracks or vias have a part in a finding.
    fn guilty(verdict: &Verdict, routed: &Routed) -> BTreeSet<String> {
        let net = |id: &String| {
            let number: usize = id.get(1..)?.parse().ok()?;
            match id.as_bytes()[0] {
                b't' => routed.tracks.get(number).map(|t| t.net.clone()),
                b'v' => routed.vias.get(number).map(|v| v.net.clone()),
                _ => None,
            }
        };
        let found = verdict.report.findings.iter().filter(|f| f.kind != "open");
        found.flat_map(|f| f.items.iter().filter_map(net)).collect()
    }
}

/// One build.
struct Build<'a> {
    job: Job<'a>,
    /// What is wrong between the parts the design fixes: no solver can help that.
    given: BTreeSet<String>,
}

impl Build<'_> {
    fn say(&self, text: &str) {
        (self.job.say)(text);
    }

    /// The board with only the parts that have a place, and no tracks.
    fn with(&self, spots: &Spots) -> Result<Layout, String> {
        let mut design = self.job.design.clone();
        design.parts.retain(|name, _| spots.contains_key(name));
        for net in design.nets.values_mut() {
            net.pads.retain(|p| spots.contains_key(stub(p, '.')));
        }
        design.texts.retain(|t| t.at.is_some());
        let routed = Routed { spots: spots.clone(), ..Routed::new(&design.name) };
        let mut layout = draw(&design, self.job.prints, &routed).map_err(|w| w.join("\n"))?;
        print(&design, self.job.prints, spots, &mut layout);
        Ok(layout)
    }

    /// Tracks narrower than their net is meant to have, pairs, which the router does not know, and what print and parts
    /// list lack. `unnamed`: the references without a place.
    fn notes(&self, routed: &Routed, unnamed: &[String]) -> Vec<String> {
        let design = self.job.design;
        let mut thin: BTreeMap<&str, (usize, f64, f64)> = BTreeMap::new();
        for t in &routed.tracks {
            let want = design.nets[&t.net].track.unwrap_or(design.usual.track);
            if t.width < want - 1e-6 {
                let of = thin.entry(&t.net).or_insert((0, want, want));
                *of = (of.0 + 1, of.1.min(t.width), want);
            }
        }
        let narrow = thin.iter().map(|(net, (n, least, want))| {
            format!("{net}: {n} tracks are only {least} mm wide, not {want}; require a width if that matters")
        });
        let pairs = design.pairs.iter().map(|p| {
            format!("{} and {} are a pair and were routed as two single nets: look at them", p.nets.0, p.nets.1)
        });
        let (numberless, field) = (numberless(design), &design.assembly.number);
        let print = (!unnamed.is_empty()).then(|| {
            format!("no room to print the references (the assembly drawing has them): {}", unnamed.join(", "))
        });
        let list = (!numberless.is_empty())
            .then(|| format!("not in the parts list, as they have no field {field}: {}", numberless.join(", ")));
        narrow.chain(pairs).chain(print).chain(list).collect()
    }

    fn judged(&self, mut routed: Routed, ways: Ways, tell: &(dyn Fn(&str) + Sync)) -> Result<Built, String> {
        let job = Job { say: tell, ..self.job };
        job.route(&mut routed, ways)?;
        // (the order a later build reads: the same board, the same file)
        let routed = Routed::from_json(&routed.to_json())?;
        let (layout, unnamed) = finished(job.design, job.prints, &routed).map_err(|w| w.join("\n"))?;
        let verdict = judge(&layout, Some(job.design));
        let text = verdict.to_string();
        let lacks: Vec<&str> =
            text.lines().skip(1).filter(|l| !l.starts_with("never") && !l.starts_with("met:")).collect();
        tell(&match lacks.len() {
            0 => "nothing wrong".into(),
            n if n > 3 => format!("{} and {} more", lacks[..3].join("; "), n - 3),
            _ => lacks.join("; "),
        });
        let notes = self.notes(&routed, &unnamed);
        Ok(Built { routed, layout, verdict, notes })
    }

    /// What of an earlier result still fits the design. A part that is in another's way now, or not where a requirement
    /// wants it, has no place any more.
    fn kept(&self, before: &Routed) -> Result<Routed, String> {
        let design = self.job.design;
        let mut spots = before.spots.clone();
        spots.retain(|name, s| design.parts.get(name).is_some_and(|p| p.side.is_none_or(|side| side == s.side)));
        spots.extend(spots_of(design));
        let layout = self.with(&spots)?;
        let mut free = BTreeSet::new();
        for f in check(&layout).findings {
            if !unjoined(&f.kind) && !self.given.contains(&f.text) {
                free.extend(f.items.iter().map(|i| stub(i, '/').to_string()));
            }
        }
        let asked = design.requirements.iter().filter(|r| ["near", "edge", "side"].contains(&r.kind.as_str()));
        // (a part that is new has no place yet. That is no reason to move the others of whom the same is asked)
        let of_those_there = |r: &Requirement| {
            let mut r = r.clone();
            r.of.retain(|p| spots.contains_key(stub(p, '.')));
            Some(r).filter(|r| !r.of.is_empty())
        };
        let asked: Vec<_> = asked.filter_map(of_those_there).collect();
        for a in answers(&layout, &asked).iter().filter(|a| a.state != State::Met) {
            free.extend(a.requirement.of.iter().map(|p| stub(p, '.').to_string()));
        }
        spots.retain(|name, _| !free.contains(name) || design.parts[name].fixed.is_some());

        // nets that are to have other tracks or vias now
        let alive = |net: &String| {
            let Some(of) = design.nets.get(net) else { return false };
            let track = of.track.unwrap_or(design.usual.track);
            let mut widths = before.tracks.iter().filter(|t| t.net == *net).map(|t| t.width).peekable();
            let mut vias = before.vias.iter().filter(|v| v.net == *net);
            (widths.peek().is_none() || widths.any(|w| (w - track).abs() < 1e-6))
                && vias.all(|v| [v.size, v.drill] == of.via.unwrap_or(design.usual.via))
        };
        let nets: BTreeSet<&String> = design.nets.keys().filter(|n| alive(n)).collect();
        let tracks = before.tracks.iter().filter(|t| nets.contains(&t.net) && design.layers.contains(&t.layer));
        let vias = before.vias.iter().filter(|v| nets.contains(&v.net) && !v.stitch);
        Ok(Routed {
            spots,
            tracks: tracks.cloned().collect(),
            vias: vias.cloned().collect(),
            ..Routed::new(&design.name)
        })
    }

    /// The earlier result with as little changed as the design asks for, or nothing if that does not come out right.
    fn mend(&self, before: &Routed) -> Result<Option<Built>, String> {
        let design = self.job.design;
        let mut routed = self.kept(before)?;
        let lost: Vec<&str> =
            design.parts.keys().filter(|n| !routed.spots.contains_key(*n)).map(String::as_str).collect();
        if !lost.is_empty() {
            self.say(&format!("to be placed: {}", lost.join(", ")));
            let found = place(design, self.job.prints, &routed.spots, 1..=SIDE)?.swap_remove(0);
            if found.wrong > 0 || !found.unmet.is_empty() {
                let told: String = found.unmet.iter().map(|a| format!("; {a}")).collect();
                self.say(&format!("between the others they do not fit: {} faults{}", found.wrong, told));
                return Ok(None);
            }
            routed.spots = found.spots;
        }
        // copper that is in the way or on nothing goes, with its whole net
        for _ in 0..5 {
            let verdict = judge(&self.job.drawn(&routed)?, Some(design));
            let nets = Built::guilty(&verdict, &routed);
            if nets.is_empty() {
                break;
            }
            routed.tracks.retain(|t| !nets.contains(&t.net));
            routed.vias.retain(|v| !nets.contains(&v.net));
        }
        let (mut kept, spots) = (routed.tracks.len(), routed.spots.clone());
        let mut built = self.judged(routed, Ways::Both, self.job.say)?;
        if !built.fine(&self.given) && kept > 0 {
            self.say("the kept tracks leave no way: all of them anew, the parts stay");
            kept = 0;
            built = self.judged(Routed { spots, ..Routed::new(&design.name) }, Ways::Both, self.job.say)?;
        }
        self.say(&format!("kept {kept} of {} tracks of the earlier layout", before.tracks.len()));
        Ok(Some(built).filter(|b| b.fine(&self.given)))
    }

    /// A placement routed and judged; one whose parts do not fit is only judged: that is not worth routing.
    fn placed(&self, p: &Placed, ways: Ways) -> Result<Built, String> {
        let routed = Routed { spots: p.spots.clone(), ..Routed::new(&self.job.design.name) };
        if p.wrong == 0 {
            return self.judged(routed, ways, &|text| self.say(&format!("placement {}: {text}", p.seed)));
        }
        let (layout, _) = finished(self.job.design, self.job.prints, &routed).map_err(|w| w.join("\n"))?;
        let verdict = judge(&layout, Some(self.job.design));
        let why = "not routed: the parts do not fit. More room, the back side, or a fixed place for a part that hangs \
                   over the edge can help";
        Ok(Built { routed, layout, verdict, notes: vec![why.into()] })
    }

    /// The best of so many placements, or of the first four that hold one with nothing wrong. Each is routed the quick
    /// way; only the best of four also the slow way, and only if some connection is all it lacks.
    fn anew(&self, tries: u64) -> Result<Built, String> {
        let design = self.job.design;
        let fixed: Spots = spots_of(design).collect();
        if fixed.len() == design.parts.len() {
            return self.placed(&Placed { spots: fixed, wrong: 0, unmet: vec![], cost: 0.0, seed: 0 }, Ways::Both);
        }
        let mut best: Option<Built> = None;
        let tries = tries.max(1);
        for first in (1..=tries).step_by(SIDE as usize) {
            let mut found = place(design, self.job.prints, &Spots::new(), first..=(first + SIDE - 1).min(tries))?;
            for p in &found {
                let (wrong, unmet) = (p.wrong, p.unmet.len());
                self.say(&format!(
                    "placement {}: {wrong} faults, {unmet} requirements not met, {:.0} mm",
                    p.seed, p.cost
                ));
            }
            let fits = found.iter().any(|p| p.wrong == 0);
            if fits {
                found.retain(|p| p.wrong == 0);
            } else {
                found.truncate(1);
            }
            let made: Vec<Built> =
                side_by_side(&found, |p| self.placed(p, Ways::First)).into_iter().collect::<Result<_, _>>()?;
            let (i, mut built) = made
                .into_iter()
                .enumerate()
                .reduce(|a, b| if b.1.score() < a.1.score() { b } else { a })
                .expect("at least one placement");
            let (faults, open, ..) = built.score();
            if fits && faults == 0 && open > 0 {
                built = built.better(self.placed(&found[i], Ways::Second)?);
            }
            let now = match best {
                Some(b) => b.better(built),
                None => built,
            };
            let done = now.fine(&self.given) || !fits;
            best = Some(now);
            if done {
                break;
            }
        }
        Ok(best.expect("at least one go"))
    }
}

/// The design as a board. before: the result of an earlier build; what it has stays where the design still allows it.
/// An error is a design that is not whole, with all that is wrong with it.
pub fn build(
    design: &Design,
    prints: &Footprints,
    before: Option<&Routed>,
    options: &Options,
) -> Result<Built, String> {
    let wrong = problems(design, prints);
    if !wrong.is_empty() {
        return Err(format!("{} problems:\n{}", wrong.len(), wrong.join("\n")));
    }
    let mut b = Build { job: Job { design, prints, say: options.say }, given: BTreeSet::new() };
    let alone = check(&b.with(&spots_of(design).collect())?).findings;
    let given = alone.into_iter().filter(|f| !unjoined(&f.kind) && f.kind != "outline");
    b.given = given.map(|f| f.text).collect();
    if !b.given.is_empty() {
        let n = b.given.len();
        b.say(&format!("{n} faults between the parts that the design fixes: no placement can mend these"));
    }
    if let Some(before) = before {
        if let Some(built) = b.mend(before)? {
            return Ok(built);
        }
        b.say("the earlier layout does not fit the design any more: made anew");
    }
    b.anew(options.tries)
}
