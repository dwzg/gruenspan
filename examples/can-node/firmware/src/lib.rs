//! What can-node does: it tells the bus ten times a second whether the ignition is on, and the battery's voltage. The LED
//! shines while the ignition is on. Before all that it looks at itself, and if something is broken it says what ([`inside`]). And later it listens: whether
//! it hears itself on the bus, and whether the others say the same of the ignition.
//!
//! It knows neither chip nor simulation, only `embedded-hal` and `embedded-can`. `../chip` runs it on the ESP32-C3,
//! `../tests/firmware.rs` on the simulated board.
#![no_std]

pub mod board;
pub mod inside;
pub mod know;

use embedded_can::nb::Can;
use embedded_can::{Frame, Id, StandardId};
use embedded_hal::digital::OutputPin;
use inside::Found;
use know::{ALONE, MUTE, OFF_HERE};

/// [`Node::turn`] is to be called this often, in ms.
pub const TURN: u32 = 5;
/// Bits a second on the bus.
pub const RATE: u32 = 500_000;
/// Ignition (0 or 1), battery in mV (high byte first), and a count that goes up with each frame. There may be 16 nodes on a bus, and each adds its number
/// ([`Node::is`]): no two may say something else by the same name.
pub const STATUS: u16 = 0x3a0;
/// What is broken on it, once it knows: see [`Found::told`]. Nothing broken, nothing told.
pub const BROKEN: u16 = 0x3b0;

/// So many turns the ignition has to stay before it counts.
const STEADY: u8 = 6;
/// Turns between two frames.
const EVERY: u8 = 20;
/// So many turns something has to be strange before it counts: a second. The others may start later, and turn off later.
pub const STRANGE: u16 = 200;

/// An analogue input. `embedded-hal` has none.
pub trait Millivolts {
    fn millivolts(&mut self) -> u16;
}

/// What the CAN controller knows of how it goes. `embedded-can` has no word for it.
pub trait Line {
    /// Its transmit error counter. If nobody confirms what it says, that goes to 128 and stays there.
    fn errors(&self) -> u8;
    fn is_off(&self) -> bool;
}

/// So many errors has whoever is confirmed by nobody.
const UNCONFIRMED: u8 = 128;

pub struct Node<I, V, L, C> {
    who: u16,
    ignition: I,
    battery: V,
    led: L,
    can: C,
    on: bool,
    /// For how many turns the ignition's line has said something else.
    other: u8,
    /// The battery's voltage in 1/16 mV, smoothed.
    level: Option<u32>,
    until: u8,
    count: u8,
    found: Found,
    told: bool,
    turns: u32,
    /// Something is to go out; it was given up; and for how many turns nothing has gone out and nobody was heard.
    waits: bool,
    lost: bool,
    silent: u16,
    /// Something has gone out since the start.
    spoke: bool,
    /// For how many turns the others have said that the ignition is on, while here it looks off, and how long ago the last one spoke.
    on_there: u16,
    deaf: u16,
    /// For how many turns the ignition is on, and nobody confirms what it says.
    alone: u16,
}

impl<I: Millivolts, V: Millivolts, L: OutputPin, C: Can + Line> Node<I, V, L, C> {
    pub fn new(ignition: I, battery: V, led: L, can: C) -> Self {
        Node {
            who: 1,
            ignition,
            battery,
            led,
            can,
            on: false,
            other: 0,
            level: None,
            until: STEADY,
            count: 0,
            found: Found::Nothing,
            told: false,
            turns: 0,
            waits: false,
            lost: false,
            silent: 0,
            spoke: false,
            on_there: 0,
            deaf: 0,
            alone: 0,
        }
    }

    /// Its number on the bus, below 16. Without this it is 1.
    pub fn is(self, who: u16) -> Self {
        Node { who: who % 16, ..self }
    }

    /// It has looked at itself.
    pub fn knows(self, found: Found) -> Self {
        Node { found, ..self }
    }

    /// What it knows of itself so far.
    pub fn found(&self) -> Found {
        self.found
    }

    /// One turn. It waits for nothing.
    pub fn turn(&mut self) {
        let now = self.ignition.millivolts() >= board::COUNTS_FROM;
        self.other = if now == self.on { 0 } else { self.other + 1 };
        if self.other == STEADY {
            (self.on, self.other) = (now, 0);
            self.until = 0; // tell it at once
        }
        self.listen();
        let shines = self.found.shines(self.turns).unwrap_or(self.on);
        self.turns = self.turns.saturating_add(1);
        _ = if shines { self.led.set_high() } else { self.led.set_low() };

        let seen = u32::from(self.battery.millivolts()) * board::TIMES / 1000 + board::DIODE;
        let before = self.level.unwrap_or(16 * seen);
        self.level = Some(before - before / 16 + seen);

        if !self.told {
            self.told = match self.found.told() {
                Some((data, long)) => self.send(BROKEN + self.who, &data[..long]).is_ok(),
                None => true,
            };
        }

        self.until = self.until.saturating_sub(1);
        if self.until == 0 && self.tell().is_ok() {
            self.until = EVERY;
        }
    }

    /// What the bus can tell of itself. Only if its own pins told it nothing: then it knows more already.
    fn listen(&mut self) {
        self.deaf = self.deaf.saturating_add(1);
        self.silent = if self.waits { self.silent.saturating_add(1) } else { 0 };
        while let Ok(frame) = self.can.receive() {
            self.silent = 0; // others have more important things to say
            let Id::Standard(id) = frame.id() else { continue };
            if id.as_raw() & !0xf == STATUS && id.as_raw() != STATUS + self.who {
                self.deaf = 0;
                // if only one of them says the same as this one, that is enough
                let on = !self.on && frame.data().first() == Some(&1);
                self.on_there = if on { self.on_there.max(1) } else { 0 };
            }
        }
        if self.on || self.deaf >= STRANGE {
            self.on_there = 0;
        }
        self.on_there = self.on_there.saturating_add(self.on_there.min(1));
        // (with the ignition on somebody is awake)
        let alone = self.on && self.deaf > 0 && self.can.errors() >= UNCONFIRMED;
        self.alone = if alone { self.alone.saturating_add(1) } else { 0 };
        if self.found != Found::Nothing {
            return;
        }
        self.found = match () {
            // A wire is cut, and its own word goes on when it is long over. In the first bits of a frame a CAN controller takes that for somebody more important, and gives way.
            // So it never gets anything out, and does not even count that as an error. If they were only asleep, it would count.
            _ if self.can.is_off() => Found::Unknown,
            _ if self.silent >= STRANGE && self.can.errors() < UNCONFIRMED => match Found::one_of(MUTE) {
                // it was right once, so its own pins have not seen what is wrong now: somebody may hold the bus
                found if self.spoke => found.or_beyond(),
                found => found,
            },
            _ if self.on_there >= STRANGE => Found::one_of(OFF_HERE),
            // it hears itself, as it has one end of the bus or the wire is cut behind that. Its own wire or one further on, or it is the only one that is there
            _ if self.alone >= STRANGE => Found::one_of(ALONE),
            _ => return,
        };
        // and now it says so
        (self.told, self.turns) = (false, 0);
    }

    /// If the frame before is not out yet, it tries again in the next turn, with what is true then.
    fn tell(&mut self) -> Result<(), ()> {
        let level = (self.level.unwrap_or(0) / 16).min(0xffff) as u16;
        let [high, low] = level.to_be_bytes();
        self.send(STATUS + self.who, &[u8::from(self.on), high, low, self.count])?;
        self.count = self.count.wrapping_add(1);
        Ok(())
    }

    fn send(&mut self, id: u16, data: &[u8]) -> Result<(), ()> {
        let frame = C::Frame::new(StandardId::new(id).ok_or(())?, data).ok_or(())?;
        match self.can.transmit(&frame) {
            Ok(_) => {
                // there is room for one: so the last one has gone out, or was given up
                if self.waits && !self.lost {
                    (self.silent, self.spoke) = (0, true);
                }
                (self.waits, self.lost) = (true, false);
                Ok(())
            }
            Err(nb::Error::WouldBlock) => Err(()),
            Err(nb::Error::Other(_)) => {
                self.lost = true;
                Err(())
            }
        }
    }
}
