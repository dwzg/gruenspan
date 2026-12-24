//! What can-node does: it tells the bus ten times a second whether the ignition is on, and the battery's voltage. The LED
//! shines while the ignition is on. Before all that it looks at itself, and if something is broken it says what ([`inside`]).
//!
//! It knows neither chip nor simulation, only `embedded-hal` and `embedded-can`. `../chip` runs it on the ESP32-C3,
//! `../tests/firmware.rs` on the simulated board.
#![no_std]

pub mod board;
pub mod inside;
pub mod know;

use embedded_can::nb::Can;
use embedded_can::{Frame, StandardId};
use embedded_hal::digital::{InputPin, OutputPin};
use inside::Found;

/// [`Node::turn`] is to be called this often, in ms.
pub const TURN: u32 = 5;
/// Bits a second on the bus.
pub const RATE: u32 = 500_000;
/// Ignition (0 or 1), battery in mV (high byte first), and a count that goes up with each frame.
pub const STATUS: u16 = 0x3a1;
/// What is broken on it, once after the start: see [`Found::told`]. Nothing broken, nothing told.
pub const BROKEN: u16 = 0x3a2;

/// So many turns the ignition has to stay before it counts.
const STEADY: u8 = 6;
/// Turns between two frames.
const EVERY: u8 = 20;

/// An analogue input. `embedded-hal` has none.
pub trait Millivolts {
    fn millivolts(&mut self) -> u16;
}

pub struct Node<I, V, L, C> {
    ignition: I,
    battery: V,
    led: L,
    can: C,
    on: bool,
    /// For how many turns the ignition's pin has said something else.
    other: u8,
    /// The battery's voltage in 1/16 mV, smoothed.
    level: Option<u32>,
    until: u8,
    count: u8,
    found: Found,
    told: bool,
    turns: u32,
}

impl<I: InputPin, V: Millivolts, L: OutputPin, C: Can> Node<I, V, L, C> {
    pub fn new(ignition: I, battery: V, led: L, can: C) -> Self {
        Node {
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
        }
    }

    /// It has looked at itself.
    pub fn knows(self, found: Found) -> Self {
        Node { found, ..self }
    }

    /// One turn. It waits for nothing.
    pub fn turn(&mut self) {
        // the board's transistor pulls the pin down while the ignition is on
        let now = self.ignition.is_low().unwrap_or(self.on);
        self.other = if now == self.on { 0 } else { self.other + 1 };
        if self.other == STEADY {
            (self.on, self.other) = (now, 0);
            self.until = 0; // tell it at once
        }
        let shines = self.found.shines(self.turns).unwrap_or(self.on);
        self.turns = self.turns.saturating_add(1);
        _ = if shines { self.led.set_high() } else { self.led.set_low() };

        let seen = u32::from(self.battery.millivolts()) * board::TIMES / 1000 + board::DIODE;
        let before = self.level.unwrap_or(16 * seen);
        self.level = Some(before - before / 16 + seen);

        if !self.told {
            self.told = match self.found.told() {
                Some((data, long)) => self.send(BROKEN, &data[..long]).is_ok(),
                None => true,
            };
        }

        self.until = self.until.saturating_sub(1);
        if self.until == 0 && self.tell().is_ok() {
            self.until = EVERY;
        }
    }

    /// If the frame before is not out yet, it tries again in the next turn, with what is true then.
    fn tell(&mut self) -> Result<(), ()> {
        let level = (self.level.unwrap_or(0) / 16).min(0xffff) as u16;
        let [high, low] = level.to_be_bytes();
        self.send(STATUS, &[u8::from(self.on), high, low, self.count])?;
        self.count = self.count.wrapping_add(1);
        Ok(())
    }

    fn send(&mut self, id: u16, data: &[u8]) -> Result<(), ()> {
        let frame = C::Frame::new(StandardId::new(id).ok_or(())?, data).ok_or(())?;
        self.can.transmit(&frame).map(|_| ()).map_err(|_| ())
    }
}
