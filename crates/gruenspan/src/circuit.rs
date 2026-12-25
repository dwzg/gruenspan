//! A circuit while it is being put together, and what follows from it.
use crate::design::{Component, Design, Kind, Net, Requirement, Side, Spot};
use crate::fault::Fault;
use crate::names::Names;
use crate::part::{Limit, Need, Part, Pin, PinInfo, Pins, Rating, Role};
use crate::quantity::{Amps, Farads, Henries, Quantity, Unit, Volts, amps, farads, volts};
use crate::report::{Claim, Report};
use crate::rule::{Rule, What};
use crate::sim::Deck;
use std::any::Any;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::ops::Deref;
use std::rc::Rc;

/// A point of a circuit. Joined nodes are one net.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Node(pub(crate) u32);

impl From<Pin> for Node {
    fn from(pin: Pin) -> Node {
        Node(pin.0)
    }
}

/// Nodes and pins, one or many: a tuple, an array, a vector, and those within each other.
pub trait Nodes {
    fn each(&self, f: &mut dyn FnMut(Node));
}

impl Nodes for Node {
    fn each(&self, f: &mut dyn FnMut(Node)) {
        f(*self)
    }
}
impl Nodes for Pin {
    fn each(&self, f: &mut dyn FnMut(Node)) {
        f((*self).into())
    }
}
impl<T: Nodes> Nodes for [T] {
    fn each(&self, f: &mut dyn FnMut(Node)) {
        self.iter().for_each(|n| n.each(f))
    }
}
impl<T: Nodes, const N: usize> Nodes for [T; N] {
    fn each(&self, f: &mut dyn FnMut(Node)) {
        self[..].each(f)
    }
}
impl<T: Nodes> Nodes for Vec<T> {
    fn each(&self, f: &mut dyn FnMut(Node)) {
        self[..].each(f)
    }
}
impl<T: Nodes> Nodes for Option<T> {
    fn each(&self, f: &mut dyn FnMut(Node)) {
        self.iter().for_each(|n| n.each(f))
    }
}
impl<T: Nodes + ?Sized> Nodes for &T {
    fn each(&self, f: &mut dyn FnMut(Node)) {
        (**self).each(f)
    }
}
macro_rules! tuples {
    ($($name:ident)*) => {
        #[allow(non_snake_case)]
        impl<$($name: Nodes),*> Nodes for ($($name,)*) {
            fn each(&self, f: &mut dyn FnMut(Node)) {
                let ($($name,)*) = self;
                $($name.each(f);)*
            }
        }
    };
}
tuples!(A);
tuples!(A B);
tuples!(A B C);
tuples!(A B C D);
tuples!(A B C D E);
tuples!(A B C D E F);
tuples!(A B C D E F G);
tuples!(A B C D E F G H);
tuples!(A B C D E F G H I);
tuples!(A B C D E F G H I J);
tuples!(A B C D E F G H I J K);
tuples!(A B C D E F G H I J K L);

/// A circuit made of parts and other blocks. Its fields are what may differ from use to use.
///
/// A trait of your own on top of this is an interface: whatever is a `trait Supply: Block<Ports = SupplyPorts>` can
/// stand in for any other `Supply`.
pub trait Block {
    /// What others may join, and what they may want to know.
    type Ports;

    fn build(&self, c: &mut Circuit) -> Self::Ports;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(crate) struct PartId(pub(crate) usize);

/// A part in a circuit. Its pins are its fields: `ic.vin`.
#[derive(Debug)]
pub struct Placed<P: Part> {
    id: PartId,
    pins: P::Pins,
    part: Rc<P>,
}

impl<P: Part> Clone for Placed<P> {
    fn clone(&self) -> Self {
        Placed { id: self.id, pins: self.pins, part: self.part.clone() }
    }
}

impl<P: Part> Deref for Placed<P> {
    type Target = P::Pins;
    fn deref(&self) -> &P::Pins {
        &self.pins
    }
}

impl<P: Part> Placed<P> {
    pub fn part(&self) -> &P {
        &self.part
    }
    pub(crate) fn id(&self) -> PartId {
        self.id
    }
}

struct NodeInfo {
    path: String,
    up: u32,
    pin: Option<(PartId, &'static PinInfo)>,
}

/// What is known of a part in a circuit.
pub struct PartInfo {
    /// Where it is: `converter.ic`.
    pub path: String,
    pub prefix: String,
    /// Can it be simulated?
    pub modelled: bool,
    component: Component,
    pub(crate) table: &'static [PinInfo],
    pub(crate) pins: Vec<Pin>,
    /// It is in the program and not in the circuit: see [`Circuit::leave_out`].
    pub(crate) gone: bool,
    pub(crate) spice: Box<dyn Fn(&mut Deck)>,
}

impl PartInfo {
    /// Its type and its value: `Capacitor 47u 63V`.
    pub fn called(&self) -> String {
        format!("{} {}", self.component.kind, self.component.value).trim().to_string()
    }
}

/// How a net is to be laid.
#[derive(Clone, Debug, Default)]
pub struct Lines {
    name: Option<String>,
    track: Option<f64>,
    clearance: Option<f64>,
}

impl Lines {
    pub fn name(&mut self, name: &str) -> &mut Self {
        self.name = Some(name.into());
        self
    }
    /// The usual width of its tracks, in mm.
    pub fn track(&mut self, mm: f64) -> &mut Self {
        self.track = Some(mm);
        self
    }
    /// To the copper of other nets, in mm.
    pub fn clearance(&mut self, mm: f64) -> &mut Self {
        self.clearance = Some(mm);
        self
    }
}

/// What this board says of a part, beyond what the part says of itself.
impl Component {
    /// Only where something outside the board demands it: a connector, a housing. Degrees anticlockwise.
    pub fn at(&mut self, x: f64, y: f64, turn: f64) -> &mut Self {
        self.fixed = Some(Spot { at: [x, y], turn, side: self.side.unwrap_or_default() });
        self
    }
    pub fn on(&mut self, side: Side) -> &mut Self {
        self.side = Some(side);
        if let Some(spot) = &mut self.fixed {
            spot.side = side;
        }
        self
    }
    /// Its pads are there, the part is not.
    pub fn unfitted(&mut self) -> &mut Self {
        self.fitted = false;
        self
    }
    /// Not by the machine: it is in no file for the assembler.
    pub fn by_hand(&mut self) -> &mut Self {
        self.by_hand = true;
        self
    }
    pub fn field(&mut self, name: &str, value: &str) -> &mut Self {
        self.fields.insert(name.into(), value.into());
        self
    }
}

fn larger(a: Option<f64>, b: Option<f64>) -> Option<f64> {
    a.into_iter().chain(b).reduce(f64::max)
}

struct Stated {
    path: String,
    rule: Rule,
    why: String,
}

/// A circuit while it is being put together.
#[derive(Default)]
pub struct Circuit {
    scope: Vec<String>,
    used: HashSet<String>,
    nodes: Vec<NodeInfo>,
    pub(crate) parts: Vec<PartInfo>,
    ground: Option<Node>,
    sources: Vec<(Node, Volts, Amps)>,
    loads: Vec<(Node, Volts, Amps)>,
    known: Vec<(Node, Volts)>,
    between: Vec<(Node, Node, Volts)>,
    machine: Option<(Side, String)>,
    pub(crate) ratings: Vec<(String, Rating)>,
    pub(crate) limits: Vec<(PartId, Limit)>,
    /// Who needs it, what, and who says so.
    pub(crate) needs: Vec<(String, Need, String)>,
    roles: Vec<Role>,
    pub(crate) settings: Vec<Fault>,
    claims: Vec<Claim>,
    rules: Vec<Stated>,
    lines: BTreeMap<Node, Lines>,
    open: HashSet<Pin>,
    /// By path: a part of the same type that somebody wants there instead, and the name of the type.
    instead: BTreeMap<String, (Box<dyn Any>, &'static str)>,
    /// By path: a part that is not to be there, and whether a wire takes its place.
    without: BTreeMap<String, bool>,
}

impl Circuit {
    pub fn new() -> Self {
        Self::default()
    }

    // ---- putting it together
    fn here(&self) -> String {
        self.scope.join(".")
    }

    #[track_caller]
    fn path(&mut self, name: &str) -> String {
        assert!(!name.is_empty() && !name.contains(['.', ' ']), "a name has neither dots nor spaces: {name:?}");
        let path = if self.scope.is_empty() { name.into() } else { format!("{}.{name}", self.here()) };
        assert!(self.used.insert(path.clone()), "there are two of {path}");
        path
    }

    fn point(&mut self, path: String, pin: Option<(PartId, &'static PinInfo)>) -> u32 {
        let n = self.nodes.len() as u32;
        self.nodes.push(NodeInfo { path, up: n, pin });
        n
    }

    /// A point to join others to.
    #[track_caller]
    pub fn node(&mut self, name: &str) -> Node {
        let path = self.path(name);
        Node(self.point(path, None))
    }

    /// A node that gives `volts`, and `amps` at most.
    #[track_caller]
    pub fn source(&mut self, name: &str, volts: Volts, amps: Amps) -> Node {
        let n = self.node(name);
        self.sources.push((n, volts, amps));
        n
    }

    /// A node that works with `volts`, and takes up to `amps`.
    #[track_caller]
    pub fn load(&mut self, name: &str, volts: Volts, amps: Amps) -> Node {
        let n = self.node(name);
        self.loads.push((n, volts, amps));
        n
    }

    /// Another part in the place of one that a block will add: `converter.cout`. It has to be of the same type. Say it before the block is
    /// added. So one can take a block from somebody else and have another capacitor in it.
    ///
    /// What the block has worked out from its own part it does not work out again.
    pub fn instead<P: Part>(&mut self, path: &str, part: P) {
        self.instead.insert(path.into(), (Box::new(part), std::any::type_name::<P>()));
    }

    /// Go without a part that a block will add: `converter.enable`. Say it before the block is added. Its pins are still there for whoever
    /// asks for them, and nothing is between them. For trying out, not for building: there is no design of such a circuit.
    pub fn leave_out(&mut self, path: &str) {
        self.without.insert(path.into(), false);
    }

    /// The same, with a wire between its two pins.
    pub fn wire_instead(&mut self, path: &str) {
        self.without.insert(path.into(), true);
    }

    /// Add a part.
    #[track_caller]
    pub fn part<P: Part>(&mut self, name: &str, part: P) -> Placed<P> {
        let (path, id) = (self.path(name), PartId(self.parts.len()));
        let part = match self.instead.remove(&path) {
            None => part,
            Some((other, kind)) => *other.downcast::<P>().unwrap_or_else(|_| {
                panic!("{path} is a {}, and there is to be a {kind} instead", std::any::type_name::<P>())
            }),
        };
        let mut table = P::Pins::TABLE.iter();
        let mut made = vec![];
        let pins = P::Pins::make(|| {
            let info = table.next().expect("Pins::make asks once for each pin of its table");
            made.push(Pin(self.point(format!("{path}.{}", info.field), Some((id, info)))));
            made[made.len() - 1]
        });
        let gone = self.without.remove(&path);
        match gone {
            None => {
                self.ratings.extend(part.ratings(&pins).into_iter().map(|r| (path.clone(), r)));
                self.limits.extend(part.limits(&pins).into_iter().map(|l| (id, l)));
                self.needs.extend(part.needs(&pins).into_iter().map(|(n, why)| (path.clone(), n, why.to_string())));
                self.roles.extend(part.roles(&pins));
                self.settings.extend(part.sets(&pins).into_iter().map(|(a, b)| Fault::Bridge(a, b)));
            }
            Some(true) => {
                assert!(made.len() == 2, "{path} has {} pins, and a wire has two ends", made.len());
                self.join(made.clone());
            }
            Some(false) => {}
        }
        let part = Rc::new(part);
        let short = std::any::type_name::<P>().split('<').next().unwrap_or_default();
        let component = Component {
            footprint: part.footprint().into(),
            kind: short.rsplit("::").next().unwrap_or(short).into(),
            value: part.value(),
            fields: part.fields().into_iter().map(|(k, v)| (k.into(), v.into())).collect(),
            ..Component::default()
        };
        let (prefix, modelled) = (part.prefix().to_string(), part.spice().is_some());
        let model = part.clone();
        let spice = Box::new(move |deck: &mut Deck| {
            if let Some(m) = model.spice() {
                m.spice(&pins, deck)
            }
        });
        self.parts.push(PartInfo {
            path,
            prefix,
            modelled,
            component,
            table: P::Pins::TABLE,
            pins: made,
            gone: gone.is_some(),
            spice,
        });
        Placed { id, pins, part }
    }

    /// Add a block, and get what it lets others join.
    #[track_caller]
    pub fn block<B: Block + ?Sized>(&mut self, name: &str, block: &B) -> B::Ports {
        self.path(name);
        self.scope.push(name.into());
        let ports = block.build(self);
        self.scope.pop();
        ports
    }

    /// Make one net of these.
    pub fn join(&mut self, nodes: impl Nodes) {
        let mut first = None;
        nodes.each(&mut |n| {
            let root = self.root(n);
            match first {
                None => first = Some(root),
                Some(f) => self.nodes[root.0 as usize].up = f.0,
            }
        });
    }

    /// The pin is joined to nothing on purpose.
    pub fn open(&mut self, pins: impl IntoIterator<Item = Pin>) {
        self.open.extend(pins);
    }

    /// 0 V, for the numbers and for the simulation.
    pub fn ground(&mut self, node: impl Into<Node>) {
        let node = node.into();
        if let Some(ground) = self.ground {
            self.join((ground, node));
        }
        self.ground = Some(node);
    }

    /// The voltage of a net that no source gives: a gate, a divided line. Parts on it are held against it.
    pub fn volts(&mut self, node: impl Into<Node>, volts: Volts) {
        self.known.push((node.into(), volts));
    }

    /// The voltage from one net to another, where the two move together: a boot capacitor on a switch node.
    pub fn volts_between(&mut self, from: impl Into<Node>, to: impl Into<Node>, volts: Volts) {
        self.between.push((from.into(), to.into(), volts));
    }

    /// Every part that a machine fits goes on this side, and has to be there on the finished board.
    pub fn assemble_on(&mut self, side: Side, why: &str) {
        self.machine = Some((side, why.into()));
    }

    /// How a net is called and laid.
    pub fn lines(&mut self, node: impl Into<Node>) -> &mut Lines {
        self.lines.entry(node.into()).or_default()
    }

    /// What this board says of a part: where it is fixed, whether it is fitted.
    pub fn place<P: Part>(&mut self, part: &Placed<P>) -> &mut Component {
        &mut self.parts[part.id.0].component
    }

    /// The pins of a part that are on a net, by their names in the program.
    pub fn pins_on<P: Part>(&self, part: &Placed<P>, node: impl Into<Node>) -> Vec<&'static str> {
        let net = self.root(node);
        let on = self.parts[part.id.0].pins.iter().filter(|p| self.root(**p) == net);
        on.filter_map(|p| Some(self.nodes[p.0 as usize].pin?.1.field)).collect()
    }

    /// The name of this pin of the part, if the node is one: more of them may be on the same net.
    pub fn pin_of<P: Part>(&self, part: &Placed<P>, node: impl Into<Node>) -> Option<&'static str> {
        let node = node.into();
        let is = self.parts[part.id.0].pins.iter().any(|p| Node::from(*p) == node);
        is.then(|| Some(self.nodes[node.0 as usize].pin?.1.field)).flatten()
    }

    /// Something the numbers have to give.
    pub fn claim<U: Unit>(&mut self, what: &str, value: Quantity<U>, allowed: Quantity<U>) -> &mut Claim {
        self.claims.push(Claim::new(self.here(), what, value, allowed));
        self.claims.last_mut().expect("just added")
    }

    /// What has to be around a part, where it is not the part that asks for it: a pin that measures needs a capacitor, and one that
    /// blinks does not.
    pub fn need(&mut self, need: Need, why: &str) {
        self.needs.push((self.here(), need, why.into()));
    }

    /// Something that must be true of the finished board, and the reason for it.
    pub fn require(&mut self, rule: Rule, why: &str) {
        self.rules.push(Stated { path: self.here(), rule, why: why.into() });
    }

    // ---- looking at it
    pub(crate) fn root(&self, n: impl Into<Node>) -> Node {
        let mut n = n.into().0;
        while self.nodes[n as usize].up != n {
            n = self.nodes[n as usize].up;
        }
        Node(n)
    }

    pub(crate) fn has(&self, n: Node) -> bool {
        (n.0 as usize) < self.nodes.len()
    }

    pub(crate) fn ground_net(&self) -> Option<Node> {
        self.ground.map(|g| self.root(g))
    }

    pub fn parts(&self) -> impl Iterator<Item = &PartInfo> {
        self.parts.iter()
    }

    /// A pin by its name in the program: `converter.ic.enable`.
    pub fn pin(&self, name: &str) -> Option<Pin> {
        let (path, field) = name.rsplit_once('.')?;
        let part = self.parts().find(|p| p.path == path)?;
        part.table.iter().zip(&part.pins).find(|(info, _)| info.field == field).map(|(_, pin)| *pin)
    }

    /// Are these on one net?
    pub fn joined(&self, a: impl Into<Node>, b: impl Into<Node>) -> bool {
        self.root(a) == self.root(b)
    }

    /// Is this the only pin on its net?
    pub(crate) fn alone(&self, pin: Pin) -> bool {
        let root = self.root(pin);
        let there = |n: &NodeInfo| n.pin.is_some_and(|(part, _)| !self.parts[part.0].gone);
        (0..self.nodes.len() as u32)
            .all(|n| n == pin.0 || !there(&self.nodes[n as usize]) || self.root(Node(n)) != root)
    }

    /// Has somebody said that this pin is to be joined to nothing?
    pub(crate) fn leaves_open(&self, pin: Pin) -> bool {
        self.open.contains(&pin)
    }

    /// The nets that a pin is on, each by one of its nodes.
    pub(crate) fn nets(&self) -> BTreeSet<Node> {
        self.parts.iter().flat_map(|p| &p.pins).map(|p| self.root(*p)).collect()
    }

    /// The voltage of a net, where anybody has said it.
    pub fn voltage(&self, node: impl Into<Node>) -> Option<Volts> {
        let root = self.root(node);
        if self.ground_net() == Some(root) {
            return Some(volts(0.0));
        }
        let said = self.sources.iter().map(|s| (s.0, s.1)).chain(self.known.iter().copied());
        said.filter(|(n, _)| self.root(*n) == root).map(|(_, v)| v).reduce(Volts::with)
    }

    /// Where a net is to be found, for people: the node nearest to the top.
    fn place_of(&self, root: Node) -> &str {
        let of = self.nodes.iter().enumerate().filter(|(i, _)| self.root(Node(*i as u32)) == root);
        let best = of.min_by_key(|(_, n)| (n.path.matches('.').count(), n.pin.is_some(), &n.path));
        &best.expect("a net has a node").1.path
    }

    /// What a net is called, or else what supplies it, or else where it is.
    pub(crate) fn title(&self, root: Node) -> &str {
        let named = self.lines.iter().filter(|(n, _)| self.root(**n) == root).find_map(|(_, l)| l.name.as_deref());
        let source =
            self.sources.iter().find(|s| self.root(s.0) == root).map(|s| self.nodes[s.0.0 as usize].path.as_str());
        named.or(source).unwrap_or_else(|| self.place_of(root))
    }

    /// Do the numbers work out? What blocks and parts claim of themselves, whether each supply suits all that hang on
    /// it, and whether each part stands the voltages it sees.
    pub fn check(&self) -> Report {
        let mut claims = self.claims.clone();
        let mut say = |path: &str, text: String, ok| claims.push(Claim::plain(path.into(), text, ok));
        // (who has lost a neighbour is alone on purpose)
        for pin in self.parts.iter().filter(|p| !p.gone).flat_map(|p| &p.pins) {
            let path = &self.nodes[pin.0 as usize].path;
            match (self.alone(*pin), self.open.contains(pin)) {
                (true, false) if !self.lost(*pin) => {
                    say(path, "joined to nothing, and nobody says that it is on purpose".into(), Some(false))
                }
                (false, true) => say(path, "to be left open, but it is joined".into(), Some(false)),
                _ => {}
            }
        }
        claims.extend(self.surrounded());
        let mut say = |path: &str, text: String, ok| claims.push(Claim::plain(path.into(), text, ok));
        for path in self.without.keys() {
            say(path, "to be left out, but there is none".into(), Some(false));
        }
        for path in self.instead.keys() {
            say(path, "another part is to be here instead, but there is none".into(), Some(false));
        }
        let mut supplied: BTreeMap<Node, (Volts, Amps)> = BTreeMap::new();
        for (node, v, a) in &self.sources {
            let root = self.root(*node);
            if supplied.insert(root, (*v, *a)).is_some() {
                say(self.title(root), "two sources on one net".into(), Some(false));
            }
        }
        let mut taken: BTreeMap<Node, Amps> = BTreeMap::new();
        for (node, v, a) in &self.loads {
            let (path, root) = (&self.nodes[node.0 as usize].path, self.root(*node));
            let Some((given, _)) = supplied.get(&root) else {
                claims.push(Claim::plain(path.clone(), "nothing supplies it".into(), Some(false)));
                continue;
            };
            claims.push(Claim::new(path.clone(), &format!("on {}", self.title(root)), *given, *v));
            let sum = taken.entry(root).or_insert(amps(0.0));
            *sum = *sum + *a;
        }
        for (root, sum) in &taken {
            let most = supplied[root].1;
            claims.push(Claim::new(self.title(*root).into(), "has to give", *sum, amps(0.0).to(most.lo).like(most)));
        }
        let for_good = self.limits.iter().filter_map(|(id, l)| match *l {
            Limit::Across(from, to, volts) => Some((self.parts[id.0].path.clone(), Rating { from, to, volts })),
            _ => None,
        });
        for (path, r) in self.ratings.iter().cloned().chain(for_good) {
            let what = format!("from {} to {}", self.field(r.from), self.field(r.to));
            let between = self.between.iter().find_map(|(a, b, v)| match () {
                _ if self.joined(*a, r.from) && self.joined(*b, r.to) => Some(*v),
                _ if self.joined(*a, r.to) && self.joined(*b, r.from) => Some(volts(0.0) - *v),
                _ => None,
            });
            claims.push(match (self.voltage(r.from), self.voltage(r.to)) {
                _ if self.joined(r.from, r.to) => continue,
                // nothing is there that could put a voltage on it
                _ if [r.from, r.to].iter().any(|p| self.open.contains(p)) => continue,
                _ if between.is_some() => Claim::new(path, &what, between.unwrap_or(r.volts), r.volts),
                (Some(a), Some(b)) => Claim::new(path, &what, a - b, r.volts),
                (a, _) => {
                    let missing = if a.is_none() { r.from } else { r.to };
                    let net = self.title(self.root(missing));
                    Claim::plain(
                        path,
                        format!("{what}: allowed {}, but nobody says the voltage of {net}", r.volts),
                        None,
                    )
                }
            });
        }
        Report { claims }
    }

    /// Is there around each part what it needs? No capacitor counts for two: they stand where they are needed, and in the circuit
    /// one cannot see that.
    fn surrounded(&self) -> Vec<Claim> {
        let same = |a: Pin, b: Pin| self.joined(a, b);
        let pair = |a: Pin, b: Pin| (self.root(a).min(self.root(b)), self.root(a).max(self.root(b)));
        // the coil at a pin, and where its other end is
        let coil = |at: Pin, henries: Henries| {
            self.roles.iter().find_map(|r| match *r {
                Role::Chokes(a, b, h) if same(a, at) != same(b, at) && h.mid() >= henries.mid() => {
                    Some(if same(a, at) { b } else { a })
                }
                _ => None,
            })
        };
        // who asks for how much, and between which nets
        let asked = |need: &Need| match *need {
            Need::Decoupled(a, _, _) if self.lost(a) => None,
            Need::Decoupled(a, b, farads) => Some((pair(a, b), farads.mid())),
            Need::Choke(at, henries, ground, farads) => Some((pair(coil(at, henries)?, ground), farads.mid())),
            Need::Rectifier(..) | Need::Tied(..) => None,
        };
        let mut all: Vec<_> = self.needs.iter().enumerate().filter_map(|(i, n)| Some((i, asked(&n.1)?))).collect();
        all.sort_by(|a, b| b.1.1.total_cmp(&a.1.1));
        let mut there: Vec<_> = self
            .roles
            .iter()
            .filter_map(|r| if let Role::Decouples(a, b, f) = *r { Some((pair(a, b), f.mid())) } else { None })
            .filter(|(nets, _)| nets.0 != nets.1)
            .collect();
        there.sort_by(|a, b| b.1.total_cmp(&a.1));
        let mut has = vec![0.0; self.needs.len()];
        for (i, (nets, asked)) in all {
            // (once 100 nF are a bit less than 100 nF)
            while has[i] < asked * (1.0 - 1e-9) {
                let Some(at) = there.iter().position(|(n, _)| *n == nets) else { break };
                has[i] += there.remove(at).1;
            }
        }
        let claim = |(i, (path, need, why)): (usize, &(String, Need, String))| {
            let name = |pin: Pin| self.title(self.root(pin));
            let enough = |asked: Farads| has[i] >= asked.mid() * (1.0 - 1e-9);
            let (text, ok) = match *need {
                Need::Decoupled(a, b, asked) => {
                    let (a, b) = (self.field(a), self.field(b));
                    (format!("needs {asked} from {a} to {b} for itself, and has {}", farads(has[i])), enough(asked))
                }
                Need::Rectifier(a, b) => {
                    let there = |r: &Role| matches!(*r, Role::Rectifies(c, d) if same(a, c) && same(b, d));
                    (format!("needs a diode from {} to {}", name(a), name(b)), self.roles.iter().any(there))
                }
                Need::Tied(a, b, most) => {
                    let there = |r: &Role| match *r {
                        Role::Resists(c, d, ohms) => {
                            ohms.mid() <= most.mid() && ((same(a, c) && same(b, d)) || (same(a, d) && same(b, c)))
                        }
                        _ => false,
                    };
                    let text = format!("needs {} at {}, behind {most} at the most", self.field(a), name(b));
                    (text, same(a, b) || self.roles.iter().any(there))
                }
                Need::Choke(at, henries, _, asked) => {
                    let text =
                        format!("needs a coil of {henries} at {}, and {asked} behind it for itself", self.field(at));
                    (text, coil(at, henries).is_some() && enough(asked))
                }
            };
            let mut claim = Claim::plain(path.clone(), text, Some(ok));
            claim.why(why);
            claim
        };
        // (a pin that has lost all it was joined to needs nothing any more)
        let there = |n: &(usize, &(String, Need, String))| !matches!(n.1.1, Need::Decoupled(a, ..) if self.lost(a));
        self.needs.iter().enumerate().filter(there).map(claim).collect()
    }

    /// Is this pin alone because its neighbours are left out?
    fn lost(&self, pin: Pin) -> bool {
        self.alone(pin) && self.parts.iter().any(|p| p.gone && p.pins.iter().any(|g| self.joined(*g, pin)))
    }

    pub(crate) fn field(&self, pin: Pin) -> &str {
        self.nodes[pin.0 as usize].pin.expect("pins are nodes of parts").1.field
    }

    // ---- as a design
    /// The parts, nets and rules as a design for the board. `names` gets a reference for each new part. What only the
    /// board knows (its edge, the limits of who makes it) is still to be filled in.
    pub fn design(&self, name: &str, names: &mut Names) -> Result<Design, Vec<String>> {
        names.assign(self.parts.iter().map(|p| (p.path.as_str(), p.prefix.as_str())));
        let mut wrong = vec![];
        wrong.extend(self.parts.iter().filter(|p| p.gone).map(|p| format!("{} is left out for trial only", p.path)));
        let refs: Vec<&str> = self.parts.iter().map(|p| names.parts[&p.path].as_str()).collect();
        let mut seen = HashSet::new();
        wrong.extend(refs.iter().filter(|r| !seen.insert(**r)).map(|r| format!("{r} is the reference of two parts")));

        // the nets: pads and what was said of them
        let mut pads: BTreeMap<Node, Vec<String>> = BTreeMap::new();
        let mut design = Design::new(name);
        let mut sided = vec![];
        for (part, reference) in self.parts.iter().zip(&refs) {
            for pin in &part.pins {
                let own = self.pads(*pin, &refs);
                if self.open.contains(pin) {
                    design.open.extend(own);
                } else {
                    pads.entry(self.root(*pin)).or_default().extend(own);
                }
            }
            let kind = Kind {
                pins: part
                    .table
                    .iter()
                    .flat_map(|i| {
                        i.pads.iter().map(|p| (p.to_string(), (i.name.to_string(), i.kind.name().to_string())))
                    })
                    .collect(),
                ..Kind::default()
            };
            let alone = part.component.side.is_none() && part.component.fixed.is_none();
            let machine = self.machine.as_ref().filter(|_| part.component.fitted && !part.component.by_hand && alone);
            sided.extend(machine.map(|_| reference.to_string()));
            let component = Component {
                side: part.component.side.or(machine.map(|m| m.0)),
                kind: if part.table.is_empty() { String::new() } else { part.component.kind.clone() },
                ..part.component.clone()
            };
            if !part.table.is_empty() && design.kinds.get(&component.kind).is_some_and(|k| *k != kind) {
                wrong.push(format!("two kinds of part are called {} and have different pins", component.kind));
            }
            if !part.table.is_empty() {
                design.kinds.insert(component.kind.clone(), kind);
            }
            design.parts.insert(reference.to_string(), component);
        }
        let mut said: HashMap<Node, Lines> = HashMap::new();
        for (node, lines) in &self.lines {
            let all = said.entry(self.root(*node)).or_default();
            if all.name.is_some() && lines.name.is_some() && all.name != lines.name {
                wrong.push(format!(
                    "{} has two names: {:?} and {:?}",
                    self.place_of(self.root(*node)),
                    all.name,
                    lines.name
                ));
            }
            all.name = lines.name.clone().or(all.name.take());
            all.track = larger(lines.track, all.track);
            all.clearance = larger(lines.clearance, all.clearance);
        }
        let mut called: BTreeMap<Node, String> = BTreeMap::new();
        for (i, node) in self.nodes.iter().enumerate() {
            if let Some(name) = names.nets.get(&node.path) {
                called.insert(self.root(Node(i as u32)), name.clone());
            }
        }
        for (root, pads) in pads {
            let lines = said.get(&root).cloned().unwrap_or_default();
            let name = lines.name.or_else(|| called.get(&root).cloned()).unwrap_or_else(|| self.place_of(root).into());
            called.insert(root, name.clone());
            let net = Net { pads, track: lines.track, clearance: lines.clearance, via: None };
            if design.nets.insert(name.clone(), net).is_some() {
                wrong.push(format!("two nets are called {name}"));
            }
        }

        // the rules, by those names
        for s in &self.rules {
            match self.requirement(s, &refs, &called) {
                Ok(r) => design.requirements.push(r),
                Err(e) => {
                    wrong.push(format!("a rule of {}: {e}", if s.path.is_empty() { "the board" } else { &s.path }))
                }
            }
        }
        if let Some((side, why)) = &self.machine {
            let (kind, to) = ("side".into(), vec![side.name().into()]);
            design.requirements.push(Requirement { kind, why: why.clone(), of: sided, to, ..Requirement::default() });
        }
        if wrong.is_empty() { Ok(design) } else { Err(wrong) }
    }

    fn pads(&self, pin: Pin, refs: &[&str]) -> Vec<String> {
        let (part, info) = self.nodes[pin.0 as usize].pin.expect("pins are nodes of parts");
        info.pads.iter().map(|p| format!("{}.{p}", refs[part.0])).collect()
    }

    fn requirement(&self, s: &Stated, refs: &[&str], called: &BTreeMap<Node, String>) -> Result<Requirement, String> {
        let nets = |all: &[Node]| -> Result<Vec<String>, String> {
            let name = |n: &Node| called.get(&self.root(*n)).cloned();
            let found: Result<BTreeSet<_>, _> =
                all.iter().map(|n| name(n).ok_or(format!("{} is on no net", self.nodes[n.0 as usize].path))).collect();
            Ok(found?.into_iter().collect())
        };
        let pads = |pins: &[Pin]| pins.iter().flat_map(|p| self.pads(*p, refs)).collect::<Vec<_>>();
        let parts = |ids: &[PartId]| ids.iter().map(|i| refs[i.0].to_string()).collect::<Vec<_>>();
        let (kind, of, to, text) = match &s.rule.what {
            What::Near(a, b) => ("near", pads(&[*a]), pads(&[*b]), ""),
            What::Path(a, b) => ("path", pads(&[*a]), pads(&[*b]), ""),
            What::Past(guard, a, b) => ("past", pads(&[*guard]), pads(&[*a, *b]), ""),
            What::Behind(guard, pin) => {
                let own = format!("{}.", s.path);
                let net = self.root(*guard);
                let outside = |p: &Pin| self.root(*p) == net && !self.nodes[p.0 as usize].path.starts_with(&own);
                let all: Vec<Pin> = self.parts.iter().flat_map(|p| &p.pins).copied().filter(outside).collect();
                if s.path.is_empty() || all.is_empty() {
                    return Err(format!("nothing joins {} from outside", self.nodes[guard.0 as usize].path));
                }
                ("past", pads(&[*guard]), [pads(&[*pin]), pads(&all)].concat(), "")
            }
            What::Clear(p, n) => ("clear", pads(p), nets(n)?, ""),
            What::Length(n) => ("length", nets(n)?, vec![], ""),
            What::Width(n) => ("width", nets(n)?, vec![], ""),
            What::Gap(a, b) => ("gap", nets(a)?, nets(b)?, ""),
            What::Side(p, side) => ("side", parts(p), vec![side.name().into()], ""),
            What::Edge(p) => ("edge", parts(p), vec![], ""),
            What::Other(text) => ("other", vec![], vec![], text.as_str()),
        };
        let layers = if kind == "clear" { s.rule.layers.clone() } else { vec!["front".into()] };
        Ok(Requirement {
            kind: kind.into(),
            why: s.why.clone(),
            of,
            to,
            limit: s.rule.limit,
            vias: s.rule.vias,
            layers,
            text: text.into(),
        })
    }
}

impl<P: Part> Placed<P> {
    /// Its reference on the board, once the design has given it one.
    pub fn reference<'a>(&self, c: &Circuit, names: &'a Names) -> &'a str {
        &names.parts[&c.parts[self.id.0].path]
    }
}

impl Pin {
    /// Its pads on the board: "J1.5".
    pub fn pads(self, c: &Circuit, names: &Names) -> Vec<String> {
        let refs: Vec<&str> = c.parts.iter().map(|p| names.parts[&p.path].as_str()).collect();
        c.pads(self, &refs)
    }
}
