//! CAN, bit by bit (ISO 11898-1, without FD): what goes over a bus is what the transceivers and the wires make of it.
//!
//! All nodes have the same clock here; what a clock that is off does to a frame is not simulated.
use crate::{Machine, Mcu, Other, State, Wire};
use embedded_can::{ErrorKind, ExtendedId, Frame as _, Id, StandardId};
use gruenspan::Node;
use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;

/// Where in a bit it is read.
const SAMPLE: f64 = 0.8;
/// Volts between the lines from which on another node hears a dominant bit: the middle of what ISO 11898-2 allows, 0.5 to 0.9.
const DOMINANT: f64 = 0.7;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Frame {
    id: Id,
    /// None: a frame that asks for one.
    data: Option<Vec<u8>>,
    dlc: usize,
}

impl embedded_can::Frame for Frame {
    fn new(id: impl Into<Id>, data: &[u8]) -> Option<Self> {
        (data.len() <= 8).then(|| Frame { id: id.into(), data: Some(data.into()), dlc: data.len() })
    }

    fn new_remote(id: impl Into<Id>, dlc: usize) -> Option<Self> {
        (dlc <= 8).then(|| Frame { id: id.into(), data: None, dlc })
    }

    fn is_extended(&self) -> bool {
        matches!(self.id, Id::Extended(_))
    }

    fn is_remote_frame(&self) -> bool {
        self.data.is_none()
    }

    fn id(&self) -> Id {
        self.id
    }

    fn dlc(&self) -> usize {
        self.dlc
    }

    fn data(&self) -> &[u8] {
        self.data.as_deref().unwrap_or(&[])
    }
}

fn crc(bits: &[bool]) -> u32 {
    bits.iter().fold(0, |c, &b| {
        let next = c << 1 & 0x7fff;
        if b != (c >> 14 & 1 == 1) { next ^ 0x4599 } else { next }
    })
}

fn number(bits: &[bool]) -> u32 {
    bits.iter().fold(0, |n, &b| n << 1 | u32::from(b))
}

/// The bits of a frame up to its CRC with the stuffing, and how many of them decide who may speak. true is recessive.
fn encode(f: &Frame) -> (Vec<bool>, usize) {
    let mut bits = vec![false];
    let push = |bits: &mut Vec<bool>, n: u32, count: u32| bits.extend((0..count).rev().map(|i| n >> i & 1 == 1));
    match f.id {
        Id::Standard(id) => {
            push(&mut bits, id.as_raw().into(), 11);
            bits.push(f.is_remote_frame());
        }
        Id::Extended(id) => {
            push(&mut bits, id.as_raw() >> 18, 11);
            bits.extend([true, true]);
            push(&mut bits, id.as_raw() & 0x3ffff, 18);
            bits.push(f.is_remote_frame());
        }
    }
    let decides = bits.len();
    bits.extend([false, false]);
    push(&mut bits, f.dlc as u32, 4);
    f.data().iter().for_each(|&b| push(&mut bits, b.into(), 8));
    let sum = crc(&bits);
    push(&mut bits, sum, 15);

    let (mut out, mut same, mut early) = (vec![], 0, 0);
    for (i, &b) in bits.iter().enumerate() {
        same = if out.last() == Some(&b) { same + 1 } else { 1 };
        out.push(b);
        if i + 1 == decides {
            early = out.len();
        }
        if same == 5 {
            out.push(!b);
            same = 1;
        }
    }
    (out, early)
}

/// What the bits so far are. `end`: how many bits there are up to the CRC, once that is known.
enum Heading {
    More,
    Wrong(ErrorKind),
    Whole { end: usize, frame: Frame },
}

fn decode(raw: &[bool]) -> Heading {
    let (mut bits, mut same, mut last): (Vec<bool>, _, _) = (vec![], 0, None);
    let mut wanted = usize::MAX;
    for (i, &b) in raw.iter().enumerate() {
        let stuffed = same == 5;
        same = if last == Some(b) { same + 1 } else { 1 };
        last = Some(b);
        if same == 6 {
            return Heading::Wrong(ErrorKind::Stuff);
        }
        if !stuffed {
            bits.push(b);
            // where the length stands: after RTR, IDE and a bit in reserve, or after the longer identifier
            let at = if bits.get(13) == Some(&true) { 35 } else { 15 };
            if bits.len() == at + 4 {
                let remote = bits[if at == 15 { 12 } else { 32 }];
                let bytes = number(&bits[at..]).min(8) as usize;
                wanted = at + 4 + if remote { 0 } else { 8 * bytes } + 15;
            }
        }
        // (a stuff bit may follow the last bit of the CRC)
        if bits.len() == wanted && same < 5 {
            let long = bits[13];
            let (head, body) = bits.split_at(if long { 35 } else { 15 });
            if number(&body[body.len() - 15..]) != crc(&bits[..wanted - 15]) {
                return Heading::Wrong(ErrorKind::Crc);
            }
            let id = if long {
                Id::Extended(ExtendedId::new(number(&head[1..12]) << 18 | number(&head[14..32])).expect("29 bits"))
            } else {
                Id::Standard(StandardId::new(number(&head[1..12]) as u16).expect("11 bits"))
            };
            let data = &body[4..body.len() - 15];
            let bytes = data.chunks(8).map(|b| number(b) as u8).collect();
            let remote = head[if long { 32 } else { 12 }];
            let frame = Frame { id, data: (!remote).then_some(bytes), dlc: number(&body[..4]).min(8) as usize };
            return Heading::Whole { end: i + 1, frame };
        }
    }
    Heading::More
}

/// What a node heard, with the moments.
#[derive(Clone, Debug, Default)]
pub struct Heard {
    pub frames: Vec<(f64, Frame)>,
    pub errors: Vec<(f64, ErrorKind)>,
}

#[derive(Clone, Copy)]
enum Side {
    /// tx and rx of a controller.
    Chip(Node, Node),
    /// The two lines themselves, and which of the other nodes it is.
    Bus(Node, Node, usize),
}

enum Doing {
    Idle,
    /// In a frame that began at `from`: the bits so far, and those to say.
    Frame {
        from: f64,
        got: Vec<bool>,
        says: Option<Says>,
        sample: bool,
    },
    /// An error frame: dominant until then.
    Flag(f64),
    /// Silent for a while.
    Rest,
    /// It made too many errors and is off the bus.
    Off,
}

struct Says {
    bits: Vec<bool>,
    decides: usize,
    ack: usize,
}

pub struct Controller {
    side: Side,
    bit: f64,
    /// What it is to say, and not before when.
    queue: VecDeque<(f64, Frame)>,
    pub heard: Heard,
    inbox: VecDeque<Frame>,
    wrong: u32,
    /// Whether it says dominant.
    loud: bool,
    /// Whether it heard the others when that could last be told.
    hears: bool,
    /// How long it took until then, in seconds.
    lag: f64,
    doing: Doing,
    due: f64,
}

impl Controller {
    fn new(side: Side, rate: f64) -> Self {
        let (queue, inbox, heard) = (VecDeque::new(), VecDeque::new(), Heard::default());
        Controller {
            side,
            bit: 1.0 / rate,
            queue,
            heard,
            inbox,
            wrong: 0,
            loud: false,
            hears: true,
            lag: 0.0,
            doing: Doing::Rest,
            due: 0.0,
        }
    }

    fn say(&mut self, state: &mut State, recessive: bool) {
        if self.loud == recessive {
            state.news |= !recessive && state.speak == 0 && state.changed.is_some();
            if !recessive && state.speak == 0 {
                state.began = state.now;
            }
            state.speak = if recessive { state.speak - 1 } else { state.speak + 1 };
            state.quiet |= state.speak == 0 && state.changed.is_none();
            self.loud = !recessive;
        }
        match self.side {
            Side::Chip(tx, _) => state.drive(Wire::Pin(tx), Some(recessive)),
            Side::Bus(high, low, n) => state.drive(Wire::Bus(high, low, n), (!recessive).then_some(true)),
        }
    }

    /// true is recessive.
    fn hear(&mut self, state: &mut State) -> bool {
        if state.changed.is_some() {
            return state.speak == 0 || !self.hears;
        }
        let recessive = match self.side {
            Side::Chip(_, rx) => state.level(rx),
            Side::Bus(high, low, _) => state.volts(high) - state.volts(low) < DOMINANT,
        };
        if state.speak > 0 {
            self.hears = !recessive;
        }
        recessive
    }

    /// Nothing to do until somebody begins, or it has something to say.
    fn idle(&mut self, state: &State) {
        let begins = match self.side {
            _ if state.changed.is_some() => {
                if self.hears && state.speak > 0 {
                    state.now.max(state.began + self.lag)
                } else {
                    f64::INFINITY
                }
            }
            Side::Chip(_, rx) => state.first(rx, state.chip.supply, |v, supply| supply / 2.0 - v),
            Side::Bus(high, low, _) => state.first(high, low, |h, l| h - l - DOMINANT),
        };
        let speaks = self.queue.front().map_or(f64::INFINITY, |q| q.0.max(state.now));
        (self.doing, self.due) = (Doing::Idle, begins.min(speaks));
    }

    fn rest(&mut self, state: &mut State, till: f64) {
        self.say(state, true);
        (self.doing, self.due) = (Doing::Rest, till);
    }

    fn fail(&mut self, state: &mut State, kind: ErrorKind, spoke: bool) {
        self.heard.errors.push((state.now, kind));
        let passive = self.wrong >= 128;
        // whoever nobody confirms does not count that for ever: it may just be alone
        if spoke && !(passive && kind == ErrorKind::Acknowledge) {
            self.wrong += 8;
        }
        if self.wrong >= 256 {
            self.say(state, true);
            (self.doing, self.due) = (Doing::Off, f64::INFINITY);
            return;
        }
        self.say(state, passive);
        let till = state.now + 6.0 * self.bit;
        (self.doing, self.due) = (Doing::Flag(till), till);
    }

    /// The end of a bit's first part: what is on the bus?
    fn sample(&mut self, state: &mut State, from: f64, mut got: Vec<bool>, says: Option<Says>) {
        let i = got.len();
        let mut says = says;
        let bit = self.hear(state);
        if i == 0 && bit && says.is_none() {
            // it was over before anybody read it (CAN Specification 2.0, Bosch, 1991: a level counts at the sample point)
            return self.idle(state);
        }
        got.push(bit);
        if let Some(s) = &says {
            let own = s.bits[i];
            if i == s.ack && bit {
                return self.fail(state, ErrorKind::Acknowledge, true);
            } else if i != s.ack && bit != own {
                if i >= s.decides || !own {
                    return self.fail(state, ErrorKind::Bit, true);
                }
                says = None; // somebody more important speaks as well: listen
            } else if i + 1 == s.bits.len() {
                self.queue.pop_front();
                self.wrong = self.wrong.saturating_sub(1);
                return self.rest(state, from + (i as f64 + 1.0 + 3.0) * self.bit);
            }
        }
        if says.is_none() {
            match decode(&got) {
                Heading::Wrong(kind) => return self.fail(state, kind, false),
                Heading::Whole { end, frame } if got.len() == end + 10 => {
                    self.heard.frames.push((state.now, frame.clone()));
                    self.inbox.push_back(frame);
                    return self.rest(state, from + (i as f64 + 1.0 + 3.0) * self.bit);
                }
                Heading::Whole { end, .. } if got.len() > end && got.len() != end + 2 && !bit => {
                    return self.fail(state, ErrorKind::Form, false);
                }
                _ => {}
            }
        }
        self.due = from + (i as f64 + 1.0) * self.bit;
        self.doing = Doing::Frame { from, got, says, sample: false };
    }
}

impl Machine for Controller {
    fn due(&self) -> f64 {
        self.due
    }

    fn hears_news(&mut self, state: &State) {
        if matches!(self.doing, Doing::Idle) {
            self.idle(state);
        }
    }

    fn hears_silence(&mut self) {
        // had it heard anything, it would be in a frame
        self.hears &= !matches!(self.doing, Doing::Idle);
    }

    fn is_loud(&self) -> bool {
        self.loud
    }

    fn is_chips(&self) -> bool {
        matches!(self.side, Side::Chip(..))
    }

    fn go(&mut self, state: &mut State) {
        match std::mem::replace(&mut self.doing, Doing::Idle) {
            Doing::Idle if state.haunted() => {
                (state.changed, state.news) = (Some(state.now), true);
                self.idle(state);
            }
            Doing::Idle => {
                let from = state.now;
                let own = self.queue.front().filter(|q| q.0 <= from).map(|(_, frame)| {
                    let (mut bits, decides) = encode(frame);
                    let ack = bits.len() + 1;
                    bits.extend([true; 10]);
                    Says { bits, decides, ack }
                });
                if own.is_none() && state.changed.is_none() && state.speak > 0 {
                    self.lag = from - state.began;
                }
                self.doing = Doing::Frame { from, got: vec![], says: own, sample: false };
                self.go(state);
            }
            Doing::Frame { from, got, says, sample: true } => self.sample(state, from, got, says),
            Doing::Frame { from, got, says, .. } => {
                let recessive = match &says {
                    Some(s) => s.bits[got.len()],
                    // whoever got it right confirms it in the second bit after the CRC
                    None => !matches!(decode(&got), Heading::Whole { end, .. } if got.len() == end + 1),
                };
                self.say(state, recessive);
                self.due = from + (got.len() as f64 + SAMPLE) * self.bit;
                self.doing = Doing::Frame { from, got, says, sample: true };
            }
            Doing::Flag(till) => {
                let more = if self.wrong >= 128 { 8.0 } else { 0.0 };
                self.rest(state, till + (8.0 + 3.0 + more) * self.bit);
            }
            Doing::Rest => self.idle(state),
            Doing::Off => (self.doing, self.due) = (Doing::Off, f64::INFINITY),
        }
    }
}

/// The chip's CAN controller as the firmware sees it.
pub struct Port<'a> {
    mcu: Mcu<'a>,
    controller: Rc<RefCell<Controller>>,
}

impl<'a> Port<'a> {
    pub(crate) fn new(mcu: &Mcu<'a>, tx: Node, rx: Node, rate: f64) -> Self {
        let mut controller = Controller::new(Side::Chip(tx, rx), rate);
        let mut state = mcu.state.borrow_mut();
        controller.say(&mut state, true);
        controller.idle(&state);
        let controller = Rc::new(RefCell::new(controller));
        state.machines.push(controller.clone());
        drop(state);
        Port { mcu: mcu.clone(), controller }
    }
}

impl Port<'_> {
    /// How often something went wrong with what it said: 8 more for each time, one less for each frame that got through. If only nobody confirms it, it stops at 128.
    pub fn errors(&self) -> u32 {
        self.mcu.state.borrow_mut().look();
        self.controller.borrow().wrong
    }

    /// With 256 of them it is off the bus.
    pub fn is_off(&self) -> bool {
        self.mcu.state.borrow_mut().look();
        matches!(self.controller.borrow().doing, Doing::Off)
    }
}

impl embedded_can::nb::Can for Port<'_> {
    type Frame = Frame;
    type Error = ErrorKind;

    /// There is room for one frame. The one before has to be out.
    fn transmit(&mut self, frame: &Frame) -> nb::Result<Option<Frame>, ErrorKind> {
        let (mut c, mut state) = (self.controller.borrow_mut(), self.mcu.state.borrow_mut());
        state.look();
        if matches!(c.doing, Doing::Off) {
            return Err(nb::Error::Other(ErrorKind::Other));
        } else if !c.queue.is_empty() {
            return Err(nb::Error::WouldBlock);
        }
        c.queue.push_back((state.now, frame.clone()));
        if matches!(c.doing, Doing::Idle) {
            c.idle(&state);
        }
        Ok(None)
    }

    fn receive(&mut self) -> nb::Result<Frame, ErrorKind> {
        self.mcu.state.borrow_mut().look();
        self.controller.borrow_mut().inbox.pop_front().ok_or(nb::Error::WouldBlock)
    }
}

/// Another node, straight on the bus.
pub(crate) fn other(mcu: &Mcu, n: usize, o: &Other) -> Rc<RefCell<Controller>> {
    let mut controller = Controller::new(Side::Bus(o.high, o.low, n), o.rate);
    controller.queue.extend(o.says.iter().cloned());
    let controller = Rc::new(RefCell::new(controller));
    mcu.state.borrow_mut().machines.push(controller.clone());
    controller
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_frame_comes_out_of_its_bits_as_it_went_in() {
        let long = ExtendedId::new(0x1234_5678).unwrap();
        for (id, data) in [
            (Id::Standard(StandardId::ZERO), &[][..]),
            (Id::Standard(StandardId::new(0x7ff).unwrap()), &[0xff; 8]),
            (Id::Standard(StandardId::new(0x123).unwrap()), &[0, 0, 0, 0]),
            (Id::Extended(long), &[1, 2, 3]),
        ] {
            for f in [Frame::new(id, data).unwrap(), Frame::new_remote(id, data.len()).unwrap()] {
                let (bits, _) = encode(&f);
                let longest = bits.chunk_by(|a, b| a == b).map(<[bool]>::len).max();
                assert!(longest <= Some(5), "{f:?}: {longest:?} equal bits");
                assert!(matches!(decode(&bits), Heading::Whole { end, frame } if end == bits.len() && frame == f));
                assert!(matches!(decode(&bits[..bits.len() - 1]), Heading::More));
                for i in 1..bits.len() {
                    let mut wrong = bits.clone();
                    wrong[i] = !wrong[i];
                    let same = matches!(decode(&wrong), Heading::Whole { frame, .. } if frame == f);
                    assert!(!same, "bit {i} of {f:?} may be wrong and nobody notices");
                }
            }
        }
    }

    #[test]
    fn the_crc_is_that_of_can() {
        let bits: Vec<bool> = b"123456789".iter().flat_map(|b| (0..8).rev().map(move |i| b >> i & 1 == 1)).collect();
        assert_eq!(crc(&bits), 0x059e); // CRC-15/CAN in the catalogue of reveng.sourceforge.io
    }
}
