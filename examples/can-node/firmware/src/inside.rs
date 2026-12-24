//! can-node looks at itself, once, before it does anything else.
//!
//! It pulls at its own pins and watches what the others do. What to pull at, what to look at and what that means was not written by anybody: it is in
//! [`know`](crate::know), which gruenspan learned from the circuit with each of its parts broken in turn.
use crate::know::{BLOCKS, FAULTS, LOOKS, READINGS, REST, STEPS};
use embedded_hal::delay::DelayNs;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Act {
    PullUp,
    PullDown,
    High,
    Low,
}

/// An act at a pin (its number in [`know::HANDS`](crate::know::HANDS)), or nothing, for so many microseconds.
pub struct Step(pub Option<(u8, Act)>, pub u32);

/// How it looks with this fault in this situation: between what each reading lies.
pub struct Look(pub u8, pub u8, pub [(i16, i16); READINGS.len()]);

/// The pins, by their numbers in [`know::HANDS`](crate::know::HANDS).
pub trait Hands {
    /// `None`: let go of it.
    fn act(&mut self, pin: u8, act: Option<Act>);
    /// Millivolts where the pin measures, or else 0 for a low and 1 for a high.
    fn read(&mut self, pin: u8) -> i16;
}

/// What it reads, one for each of [`READINGS`].
pub type Read = [i16; READINGS.len()];

pub fn look(hands: &mut impl Hands, delay: &mut impl DelayNs) -> Read {
    let mut read = [0; READINGS.len()];
    for (n, Step(act, long)) in STEPS.iter().enumerate() {
        if let Some((pin, act)) = act {
            hands.act(*pin, Some(*act));
        }
        delay.delay_us(*long);
        for (to, _) in READINGS.iter().enumerate().filter(|(_, r)| usize::from(r.0) == n) {
            read[to] = hands.read(READINGS[to].1);
        }
        if let Some((pin, _)) = act {
            hands.act(*pin, None);
            delay.delay_us(REST);
        }
    }
    read
}

/// Some of [`FAULTS`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Suspects([u32; FAULTS.len().div_ceil(32)]);

impl Suspects {
    pub fn has(&self, fault: u8) -> bool {
        self.0[usize::from(fault / 32)] >> (fault % 32) & 1 == 1
    }

    pub fn all(&self) -> impl Iterator<Item = u8> + '_ {
        (0..FAULTS.len() as u8).filter(|f| self.has(*f))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Found {
    /// It looks like a board with nothing broken. (Some faults do too.)
    Nothing,
    /// One of these is broken.
    OneOf(Suspects),
    /// Something is wrong, and it is nothing that anybody has thought of.
    Unknown,
}

/// What fits what it read.
pub fn found(read: &Read) -> Found {
    let mut all = Suspects([0; _]);
    for Look(fault, _, ranges) in &LOOKS {
        if ranges.iter().zip(read).all(|((from, to), r)| from <= r && r <= to) {
            all.0[usize::from(fault / 32)] |= 1 << (fault % 32);
        }
    }
    match all {
        Suspects(a) if a.iter().all(|a| *a == 0) => Found::Unknown,
        all if all.has(0) => Found::Nothing,
        all => Found::OneOf(all),
    }
}

/// So long after the start, in ms, all on the board has come to rest.
const SETTLED: u32 = 40;
/// And so long after somebody has turned the key.
const TURNED: u32 = 60;

/// Whoever turns the key while it looks breaks nothing: only what is there twice counts.
pub fn know(hands: &mut impl Hands, delay: &mut impl DelayNs) -> Found {
    delay.delay_ms(SETTLED);
    let first = found(&look(hands, delay));
    if first == Found::Nothing {
        return first;
    }
    delay.delay_ms(TURNED);
    found(&look(hands, delay))
}

impl Found {
    /// By their numbers.
    pub fn one_of(all: &[u8]) -> Found {
        let mut out = Suspects([0; _]);
        all.iter().for_each(|f| out.0[usize::from(f / 32)] |= 1 << (f % 32));
        Found::OneOf(out)
    }

    /// Or it is something beyond the plug.
    pub fn or_beyond(self) -> Found {
        let last = FAULTS.len() - 1;
        match self {
            Found::OneOf(Suspects(mut all)) => {
                all[last / 32] |= 1 << (last % 32);
                Found::OneOf(Suspects(all))
            }
            other => other,
        }
    }

    /// For the bus: 1 and how many suspects there are and the first six, or 2 if it knows none. `None`: there is nothing to tell.
    pub fn told(&self) -> Option<([u8; 8], usize)> {
        let mut out = [0; 8];
        match self {
            Found::Nothing => return None,
            Found::Unknown => out[0] = 2,
            Found::OneOf(all) => {
                (out[0], out[1]) = (1, all.all().count() as u8);
                out[2..].iter_mut().zip(all.all()).for_each(|(to, f)| *to = f);
            }
        }
        Some((out, 2 + usize::from(out[1]).min(6)))
    }

    /// For the LED, as the bus may be what is broken: whether it shines in this turn since the start, or `None` once all is said. It blinks
    /// as often as the number of the block (the first of [`BLOCKS`] once), for each that has a suspect. Ten times: it does not know.
    pub fn shines(&self, turn: u32) -> Option<bool> {
        const BLINK: u32 = 40;
        const PAUSE: u32 = 200;
        let has = |block: usize| match self {
            Found::Nothing => false,
            Found::Unknown => block == 9,
            Found::OneOf(all) => all.all().any(|f| usize::from(FAULTS[usize::from(f)].0) == block),
        };
        let mut left = turn;
        for block in (0..BLOCKS.len().max(10)).filter(|b| has(*b)) {
            let long = PAUSE + 2 * BLINK * (block as u32 + 1);
            if left < long {
                return Some(left >= PAUSE && ((left - PAUSE) / BLINK).is_multiple_of(2));
            }
            left -= long;
        }
        None
    }
}
