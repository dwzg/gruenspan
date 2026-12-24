//! What can-node does: it tells the bus ten times a second whether the ignition is on, and the battery's voltage. The LED
//! shines while the ignition is on. Before all that it looks at itself, and if something is broken it says what ([`inside`]). And later it listens: whether
//! it hears itself on the bus, whether anybody confirms what it says, and whether the others say the same of the ignition.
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
use know::{ALONE, MUTE, OFF_HERE, ON_HERE, UNHEARD};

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
/// Errors after which a CAN controller has given up on being heard. If nobody confirms what it says it stays there, and if it does not hear itself it goes on
/// until it is off the bus.
const GIVEN_UP: u8 = 128;

/// An analogue input. `embedded-hal` has none.
pub trait Millivolts {
    fn millivolts(&mut self) -> u16;
}

/// What the CAN controller knows of how it goes. `embedded-can` has no word for it.
pub trait Line {
    fn errors(&self) -> u8;
    /// It has made so many that it is off the bus.
    fn is_off(&self) -> bool;
}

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
    /// For how many turns it has not been confirmed, has heard nobody, and has heard that the ignition is not as it looks here.
    alone: u16,
    deaf: u16,
    other_key: u16,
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
            alone: 0,
            deaf: 0,
            other_key: 0,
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
        let more = |n: u16, strange: bool| if strange { n.saturating_add(1) } else { 0 };
        self.deaf = more(self.deaf, true);
        while let Ok(frame) = self.can.receive() {
            self.deaf = 0;
            let Id::Standard(id) = frame.id() else { continue };
            if id.as_raw() & !0xf == STATUS && id.as_raw() != STATUS + self.who {
                let same = frame.data().first() == Some(&u8::from(self.on));
                self.other_key = if same { 0 } else { self.other_key.max(1) };
            }
        }
        self.other_key = more(self.other_key, self.other_key > 0 && self.deaf < STRANGE);
        self.alone = more(self.alone, self.on && self.can.errors() >= GIVEN_UP);
        if self.found != Found::Nothing {
            return;
        }
        let found = match () {
            _ if self.can.is_off() => MUTE,
            _ if self.alone >= STRANGE && self.deaf >= STRANGE => ALONE,
            _ if self.alone >= STRANGE => UNHEARD,
            _ if self.other_key >= STRANGE && self.on => ON_HERE,
            _ if self.other_key >= STRANGE => OFF_HERE,
            _ => return,
        };
        self.found = Found::one_of(found);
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
        self.can.transmit(&frame).map(|_| ()).map_err(|_| ())
    }
}
