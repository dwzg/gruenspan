//! Would it live there? Surroundings that know no device, and devices that know no surroundings.
//!
//! What a car does to whatever is connected to it is the same for all devices, and somebody has looked it up. A [`Guest`] says once
//! where its supply comes in, what it does all day, and by what one can tell that it works. [`Surroundings`] say what
//! happens there. Neither has to know the other: any guest can be sent anywhere.
use crate::circuit::{Circuit, Node};
use crate::edge::{Reach, World};
use crate::fault::Fault;
use crate::harm::Demand;
use crate::quantity::{Age, Ohms, Quantity, Seconds, Unit, Volts, seconds};
use crate::scene::{PATIENCE, Scene};
use crate::sim::{Corner, Sim, Traces, Wave, each};
use std::collections::BTreeMap;
use std::fmt;

/// A device or a block, with what one has to know to send it anywhere.
pub struct Guest<'a> {
    circuit: &'a Circuit,
    supply: Node,
    /// They have the supply's voltage when somebody has switched them on: they get what it gets.
    switched: Vec<Node>,
    signals: Vec<Node>,
    /// With what whoever holds it would call them.
    reached: Vec<(String, Node)>,
    settles: f64,
    needs: f64,
    busy: Busy<'a>,
    settings: Vec<Fault>,
    ages: Vec<(String, Age)>,
    expected: Vec<Box<dyn Expects<'a> + 'a>>,
}

type Busy<'a> = Box<dyn Fn(Sim<'a>, &[f64]) -> Sim<'a> + 'a>;

/// An expectation, whatever its unit.
trait Expects<'a> {
    /// `from` and `till`: where all has to be well. And the moments at which a round of work begins.
    fn on<'b>(&'b self, scene: Scene<'b>, from: f64, till: f64, rounds: Vec<f64>) -> Scene<'b>
    where
        'a: 'b;
}

struct Always<U, F>(String, Quantity<U>, F);
struct Does<U, F>(String, Quantity<U>, F);

impl<'a, U: Unit, F: Fn(&Traces, f64, f64) -> (f64, f64) + 'a> Expects<'a> for Always<U, F> {
    fn on<'b>(&'b self, scene: Scene<'b>, from: f64, till: f64, _: Vec<f64>) -> Scene<'b>
    where
        'a: 'b,
    {
        scene.expect(&self.0, self.1, move |t| (self.2)(t, from, till))
    }
}

impl<'a, U: Unit, F: Fn(&Traces, f64) -> (f64, f64) + 'a> Expects<'a> for Does<U, F> {
    fn on<'b>(&'b self, scene: Scene<'b>, _: f64, _: f64, rounds: Vec<f64>) -> Scene<'b>
    where
        'a: 'b,
    {
        scene.expect(&self.0, self.1, move |t| {
            let all: Vec<_> = rounds.iter().map(|at| (self.2)(t, *at)).collect();
            // (what is not a number once is not a number)
            match all.iter().any(|(lo, hi)| lo.is_nan() || hi.is_nan()) {
                true => (f64::NAN, f64::NAN),
                false => all.into_iter().reduce(|a, b| (a.0.min(b.0), a.1.max(b.1))).unwrap_or((f64::NAN, f64::NAN)),
            }
        })
    }
}

impl<'a> Guest<'a> {
    /// `settles`: so long after its supply has come it works. `needs`: so long takes one round of what it does.
    pub fn new(circuit: &'a Circuit, supply: impl Into<Node>, settles: Seconds, needs: Seconds) -> Self {
        Guest {
            circuit,
            supply: supply.into(),
            switched: vec![],
            signals: vec![],
            reached: vec![],
            settles: settles.mid(),
            needs: needs.mid(),
            settings: vec![],
            ages: vec![],
            busy: Box::new(|sim, _| sim),
            expected: vec![],
        }
    }

    /// A line that has the supply's voltage when somebody has switched it on, as it is while the guest works. It gets what the supply
    /// gets, surges and all.
    pub fn switched(mut self, line: impl Into<Node>) -> Self {
        self.switched.push(line.into());
        self
    }

    /// A line with a signal to somewhere else. A chafed harness may join it to the supply or to ground.
    pub fn signal(mut self, line: impl Into<Node>) -> Self {
        self.signals.push(line.into());
        self
    }

    /// Something that a hand can reach while it works, and what one would call it. A finger or a coin may join any two of these.
    pub fn reached(mut self, what: &str, node: impl Into<Node>) -> Self {
        self.reached.push((what.into(), node.into()));
        self
    }

    /// With one of its board's [settings](crate::Circuit::settings) made.
    pub fn set(mut self, setting: Fault) -> Self {
        self.settings.push(setting);
        self
    }

    /// This part, or all in this block, or all if it is `""`, is that old: see [`Sim::aged`].
    pub fn aged(mut self, who: &str, age: Age) -> Self {
        self.ages.push((who.into(), age));
        self
    }

    /// What it does by itself, whatever goes on around it. It gets the moments at which a round of it begins.
    pub fn busy(mut self, does: impl Fn(Sim<'a>, &[f64]) -> Sim<'a> + 'a) -> Self {
        self.busy = Box::new(does);
        self
    }

    /// What has to be so all the time that it works, from one moment to another.
    pub fn always<U: Unit>(
        mut self,
        what: &str,
        allowed: Quantity<U>,
        seen: impl Fn(&Traces, f64, f64) -> (f64, f64) + 'a,
    ) -> Self {
        self.expected.push(Box::new(Always(what.into(), allowed, seen)));
        self
    }

    /// What has to come of a round of work that begins at a moment.
    pub fn does<U: Unit>(
        mut self,
        what: &str,
        allowed: Quantity<U>,
        seen: impl Fn(&Traces, f64) -> (f64, f64) + 'a,
    ) -> Self {
        self.expected.push(Box::new(Does(what.into(), allowed, seen)));
        self
    }

    /// An ordinary day: nothing happens to it.
    pub(crate) fn day(&self, rest: Rest) -> Scene<'_> {
        let nothing = Event::for_good("an ordinary day", crate::quantity::volts(rest.volts));
        self.goes_through(
            rest,
            &[Act { event: &nothing, level: rest.volts, after: 0.0, between: None }],
            Corner::Middle,
        )
    }

    /// Its supply is there, and it does nothing by itself.
    pub(crate) fn idle(&self, rest: Rest) -> Sim<'a> {
        let sim = self.settings.iter().fold(Sim::new(self.circuit), |sim, s| sim.broken(*s));
        let sim = self.ages.iter().fold(sim, |sim, (who, age)| sim.aged(who, *age)).metered();
        let up = Wave::Points(vec![(0.0, 0.0), (1e-4, rest.volts)]);
        let sim = [self.supply]
            .iter()
            .chain(&self.switched)
            .fold(sim, |sim, line| sim.drive_through(*line, up.clone(), Wave::Steady(rest.ohms)));
        (self.busy)(sim, &[])
    }

    pub(crate) fn circuit(&self) -> &'a Circuit {
        self.circuit
    }

    pub(crate) fn supply(&self) -> Node {
        self.supply
    }

    pub(crate) fn has_signals(&self) -> bool {
        !self.signals.is_empty()
    }

    /// So long after its supply has come it works, in seconds.
    pub(crate) fn wakes(&self) -> f64 {
        self.settles
    }

    /// How long one round of what it does takes, in seconds.
    pub(crate) fn round(&self) -> f64 {
        self.needs
    }

    /// The scene in which something happens to it, as bad as `level`.
    pub(crate) fn meets<'b>(&'b self, rest: Rest, what: &Happens, level: f64, corner: Corner) -> Scene<'b>
    where
        'a: 'b,
    {
        let act = Act { event: what.event, level, after: 0.0, between: what.between };
        self.goes_through(rest, &[act], corner)
    }

    /// The scene in which one thing after the other happens to it. Something that goes on for good has to be alone.
    pub(crate) fn goes_through<'b>(&'b self, rest: Rest, acts: &[Act], corner: Corner) -> Scene<'b>
    where
        'a: 'b,
    {
        // it comes to rest, then it happens, and unless it goes on for ever there is time to get up again
        let (start, round) = (self.settles, self.needs);
        let Rest { volts: rest, ohms: lead } = rest;
        let (mut supply, mut behind, mut touch, mut joins) = (vec![], vec![], vec![], vec![]);
        let mut over = start;
        for act in acts {
            let wave = match &act.event.shape {
                Shape::ForGood => vec![(0.0, act.level), (self.settles + round, act.level)],
                Shape::Passing(points) => points(act.level, rest),
            };
            let (begin, long) = (over + act.after, wave.last().map_or(0.0, |p| p.0));
            if let Some(pair) = act.between {
                joins.push((pair, act.level, (begin, vec![(0.0, 1.0), (long, 1.0)])));
            } else if act.event.signals {
                let ohms = act.event.behind.unwrap_or(BATTERY);
                touch.push((begin, vec![(0.0, ohms), (long, ohms)]));
            } else {
                let ohms = act.event.behind.unwrap_or(lead);
                behind.push((begin, vec![(0.0, ohms), (long, ohms)]));
                supply.push((begin, wave));
            }
            over = begin + long;
        }
        // what happens to it does not wait until it is silent: it goes on doing what it does, also where nobody asks how well
        let long = over - start;
        let meanwhile = if long >= 2.0 * round { vec![start, start + long / 2.0] } else { vec![] };
        let recover = acts.iter().any(|a| a.event.asks == Asks::ToRecover);
        let (till, from, rounds) = match recover {
            false if over - start >= 2.0 * round => (over + round, start, vec![start, (start + over) / 2.0, over]),
            false => (over + 2.0 * round, start, vec![start, over + round]),
            true => (over + self.settles + round, over + self.settles, vec![over + self.settles]),
        };
        let on = |all: &[(f64, Vec<(f64, f64)>)], calm: f64| {
            let mut out = vec![(0.0, calm)];
            for (begin, points) in all {
                out.push((*begin, calm));
                out.extend(points.iter().map(|p| (begin + p.0.max(EDGE), p.1)));
                let last = points.last().copied().unwrap_or((0.0, calm));
                if last.1 != calm {
                    out.push((begin + last.0 + EDGE, calm));
                }
            }
            out.dedup_by(|b, a| b.0 <= a.0);
            out
        };
        let up = |points: Vec<(f64, f64)>| {
            // the supply itself comes up within a tenth of a millisecond
            let v = points[0].1;
            [(0.0, 0.0), (1e-4, v)].into_iter().chain(points.into_iter().skip(1)).collect::<Vec<_>>()
        };
        let gets = match supply.is_empty() {
            true => Wave::Points(up(vec![(0.0, rest), (till, rest)])),
            false => Wave::Points(up(on(&supply, rest))),
        };
        let through = |calm: f64| match behind.is_empty() {
            true => Wave::Steady(calm),
            false => Wave::Points(on(&behind, calm)),
        };

        let sim = self.settings.iter().fold(Sim::new(self.circuit).at(corner), |sim, s| sim.broken(*s));
        let mut sim = self.ages.iter().fold(sim, |sim, (who, age)| sim.aged(who, *age));
        let all = [self.supply].into_iter().chain(self.switched.iter().copied());
        for (i, line) in all.enumerate() {
            sim = sim.drive_through(line, gets.clone(), through(if i == 0 { lead } else { 10.0 }));
        }
        if let Some(act) = acts.iter().find(|a| a.event.signals) {
            for line in &self.signals {
                sim = sim.drive_through(*line, Wave::Steady(act.level), Wave::Points(on(&touch, 1e9)));
            }
        }
        for ((a, b), level, on_and_off) in joins {
            sim = sim.switch(a, b, crate::quantity::ohms(level), Wave::Points(on(&[on_and_off], 0.0)));
        }
        let does: Vec<f64> = meanwhile.into_iter().filter(|_| recover).chain(rounds.iter().copied()).collect();
        let sim = (self.busy)(sim, &does);
        let steady = match acts {
            [Act { event: Event { shape: Shape::ForGood, .. }, .. }] => (over - 0.3 * (over - start), over),
            _ => (till - round, till),
        };
        let name = acts.iter().map(Act::to_string).collect::<Vec<_>>().join(", then ");
        let scene = Scene::new(&name, sim, seconds(till), seconds((till / 1500.0).min(2e-4)), steady);
        let scene = if acts.iter().all(|a| a.event.stays()) { scene } else { scene.ebbs() };
        self.expected.iter().fold(scene, |scene, e| e.on(scene, from, till, rounds.clone()))
    }
}

/// Something that happens, how badly, and how long after what was before, in seconds.
pub(crate) struct Act<'e> {
    pub event: &'e Event,
    pub level: f64,
    pub after: f64,
    /// What is joined, if the event joins something.
    pub between: Option<(Node, Node)>,
}

/// The supply when nothing happens, and the resistance behind which it is.
#[derive(Clone, Copy)]
pub(crate) struct Rest {
    pub volts: f64,
    pub ohms: f64,
}

/// An event as it happens to one guest: what joins two things that a hand can reach happens to each two of them.
pub(crate) struct Happens<'e> {
    pub event: &'e Event,
    pub name: String,
    pub between: Option<(Node, Node)>,
}

impl fmt::Display for Act<'_> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{} {}", self.event.name, (self.event.show)(self.level))
    }
}

/// How long it takes until something has happened, in seconds, where nothing else is said.
const EDGE: f64 = 1e-5;
/// Where nothing else is said of what touches a signal's line: a battery and its lead.
const BATTERY: f64 = 0.1;

/// What a guest is expected to do about something that happens to it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Asks {
    /// Go on as if nothing was.
    ToWork,
    /// Outlive it, and work again by itself when it is over.
    ToRecover,
}

/// Something that happens to whoever is there, more or less badly.
pub struct Event {
    pub name: String,
    /// Who says that it happens, and how badly.
    pub source: &'static str,
    pub asks: Asks,
    pub calm: f64,
    /// So bad it may get.
    pub asked: f64,
    /// Where the search for its limit ends.
    pub wild: f64,
    pub(crate) show: fn(f64) -> String,
    /// `None`: that of the supply.
    behind: Option<f64>,
    signals: bool,
    joins: bool,
    shape: Shape,
}

enum Shape {
    ForGood,
    Passing(WaveOf),
}

/// From the level and the voltage at rest to points in time.
type WaveOf = Box<dyn Fn(f64, f64) -> Vec<(f64, f64)>>;

impl Event {
    fn new<U: Unit>(name: &str, asked: Quantity<U>, shape: Shape) -> Self {
        let show = |x| Quantity::<U>::new(x, x).to_string();
        let asked = asked.mid();
        Event {
            name: name.into(),
            source: "",
            asks: Asks::ToWork,
            calm: 0.0,
            asked,
            wild: 2.0 * asked,
            show,
            behind: None,
            signals: false,
            joins: false,
            shape,
        }
    }

    /// The supply has another voltage, until nothing moves any more.
    pub fn for_good(name: &str, asked: Volts) -> Self {
        Event::new(name, asked, Shape::ForGood)
    }

    /// The supply does something and is back again. `wave`: from the level and the voltage at rest to points in time, in seconds from
    /// where it begins, and the voltage.
    pub fn passing<U: Unit>(
        name: &str,
        asked: Quantity<U>,
        wave: impl Fn(f64, f64) -> Vec<(f64, f64)> + 'static,
    ) -> Self {
        Event::new(name, asked, Shape::Passing(Box::new(wave)))
    }

    /// Something joins any two things that a hand can reach, with so much resistance, until nothing moves any more: a finger, a coin.
    pub fn joins(name: &str, asked: Ohms) -> Self {
        Event { joins: true, ..Event::new(name, asked, Shape::ForGood) }
    }

    /// From a level that is nothing special to one that nobody expects it to stand.
    pub fn from<U: Unit>(self, calm: Quantity<U>, wild: Quantity<U>) -> Self {
        Event { calm: calm.mid(), wild: wild.mid(), ..self }
    }

    pub fn source(self, source: &'static str) -> Self {
        Event { source, ..self }
    }

    pub fn asks(self, asks: Asks) -> Self {
        Event { asks, ..self }
    }

    /// The resistance behind which it happens.
    pub fn behind(self, ohms: f64) -> Self {
        Event { behind: Some(ohms), ..self }
    }

    /// Does it happen to the lines with signals?
    pub fn signals(&self) -> bool {
        self.signals
    }

    /// Does it join things that a hand can reach?
    pub fn touches(&self) -> bool {
        self.joins
    }

    /// Does it go on until nothing moves any more?
    pub(crate) fn stays(&self) -> bool {
        matches!(self.shape, Shape::ForGood)
    }

    /// It happens to the lines with signals and not to the supply.
    pub fn to_signals(self) -> Self {
        Event { signals: true, ..self }
    }
}

/// Somewhere a device may live.
pub struct Surroundings {
    pub name: String,
    /// The supply's voltage when nothing happens.
    pub rest: Volts,
    /// What the supply has in series: a car's battery and its lead next to nothing, three small cells more.
    pub behind: Ohms,
    pub events: Vec<Event>,
    /// What it asks for itself: see [`suffers`](Self::suffers).
    pub demands: Vec<Demand>,
    /// What happens there as well, and is not in here.
    pub left_out: Vec<&'static str>,
}

/// What came of one event.
pub struct Met {
    pub event: String,
    pub asks: Asks,
    pub asked: String,
    /// What went wrong at the level that was asked for, with all values in the middle, at their lowest or at their highest.
    pub wrong: Option<String>,
    /// How far it goes, with all values in the middle. An error if it does not even stand the calm end.
    pub reach: Result<Reach, String>,
}

/// How it was.
pub struct Stay {
    pub place: String,
    pub met: Vec<Met>,
}

impl Stay {
    pub fn lives(&self) -> bool {
        self.met.iter().all(|m| m.wrong.is_none())
    }
}

impl Surroundings {
    /// An event with this name: put in its place if there is one, else added.
    pub fn with(mut self, event: Event) -> Self {
        self.events.retain(|e| e.name != event.name);
        self.events.push(event);
        self
    }

    pub(crate) fn at_rest(&self) -> Rest {
        Rest { volts: self.rest.mid(), ohms: self.behind.mid() }
    }

    pub(crate) fn applies<'e>(&'e self, guest: &Guest) -> Vec<Happens<'e>> {
        let mut out = vec![];
        for event in self.events.iter().filter(|e| !e.signals || !guest.signals.is_empty()) {
            if !event.joins {
                out.push(Happens { event, name: event.name.clone(), between: None });
                continue;
            }
            for (i, (one, a)) in guest.reached.iter().enumerate() {
                for (other, b) in &guest.reached[i + 1..] {
                    out.push(Happens {
                        event,
                        name: format!("{}, {one} and {other}", event.name),
                        between: Some((*a, *b)),
                    });
                }
            }
        }
        out
    }

    /// Everything that happens there, each as bad as it may get: for [`sabotage`](crate::fault::sabotage).
    pub fn scenes<'b>(&self, guest: &'b Guest) -> Vec<Scene<'b>> {
        self.applies(guest).iter().map(|h| guest.meets(self.at_rest(), h, h.event.asked, Corner::Middle)).collect()
    }

    /// What happens to this guest there, by name and in the order of [`stands`](Self::stands): what joins two things happens to each two that can be reached.
    pub fn happens(&self, guest: &Guest) -> Vec<String> {
        self.applies(guest).into_iter().map(|h| h.name).collect()
    }

    /// Does it stand all that may happen there? Each event as bad as it may get, with all values in the middle, at their lowest and
    /// at their highest. For each what went wrong.
    pub fn stands(&self, guest: &Guest) -> Result<Vec<Option<String>>, String> {
        let corners = [Corner::Middle, Corner::Lows, Corner::Highs];
        let events = self.applies(guest);
        let scenes: Vec<Scene> = events
            .iter()
            .flat_map(|e| corners.iter().map(|c| guest.meets(self.at_rest(), e, e.event.asked, *c)))
            .collect();
        let decks = scenes.iter().map(|s| s.deck(&s.sim)).collect::<Result<Vec<_>, _>>()?;
        let mut wrong = BTreeMap::new();
        each(&decks, Some(PATIENCE), |i, result| {
            let told = match scenes[i].judge(&scenes[i].sim, result) {
                Ok(v) if v.held() => None,
                Ok(v) => Some(scenes[i].tell(&v)),
                Err(e) => Some(format!("nobody can tell: {}", e.lines().next().unwrap_or_default())),
            };
            wrong.insert(i, told);
        });
        let of = |e: usize| {
            (0..corners.len()).find_map(|c| wrong[&(e * corners.len() + c)].clone().map(|w| (corners[c], w)))
        };
        Ok((0..events.len())
            .map(|e| of(e).map(|(c, w)| if c == Corner::Middle { w } else { format!("with {c}: {w}") }))
            .collect())
    }

    /// Send it there: does it stand all that may happen, and how far would it go?
    pub fn receive(&self, guest: &Guest) -> Result<Stay, String> {
        let wrong = self.stands(guest)?;
        let mut met = vec![];
        for (what, wrong) in self.applies(guest).into_iter().zip(wrong) {
            let event = what.event;
            let world = World::plain(&what.name, event.calm, event.wild, event.show, |level| {
                guest.meets(self.at_rest(), &what, level, Corner::Middle)
            });
            let reach = world.reach().map(|mut all| all.remove(0));
            let asked = (event.show)(event.asked);
            met.push(Met { event: what.name.clone(), asks: event.asks, asked, wrong, reach });
        }
        Ok(Stay { place: self.name.clone(), met })
    }
}

/// As a table in Markdown.
impl fmt::Display for Stay {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        writeln!(f, "| {} | asked | | goes to |\n|---|---|---|---|", self.place)?;
        for m in &self.met {
            let asks = if m.asks == Asks::ToWork { "works on" } else { "recovers" };
            let went = m.wrong.as_ref().map_or(asks.to_string(), |w| format!("**no:** {w}"));
            let goes = match &m.reach {
                Err(e) => e.clone(),
                Ok(r) => r.how_far(),
            };
            writeln!(f, "| {} | {} | {went} | {goes} |", m.event, m.asked)?;
        }
        Ok(())
    }
}
