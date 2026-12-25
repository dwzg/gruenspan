//! Parts and their pins.
use crate::quantity::{Amps, Farads, Henries, Ohms, Seconds, Volts, Watts};
use crate::sim::Spice;

/// What a pin is, in the words of KiCad's symbols.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PinKind {
    Input,
    Output,
    Bidirectional,
    TriState,
    Passive,
    PowerIn,
    PowerOut,
    OpenCollector,
    OpenEmitter,
    Unspecified,
    NoConnect,
}

impl PinKind {
    pub fn name(self) -> &'static str {
        use PinKind::*;
        match self {
            Input => "input",
            Output => "output",
            Bidirectional => "bidirectional",
            TriState => "tri_state",
            Passive => "passive",
            PowerIn => "power_in",
            PowerOut => "power_out",
            OpenCollector => "open_collector",
            OpenEmitter => "open_emitter",
            Unspecified => "unspecified",
            NoConnect => "no_connect",
        }
    }
}

/// One line of a part's pin table. A pin may have several pads.
#[derive(Debug)]
pub struct PinInfo {
    /// Its name in the program.
    pub field: &'static str,
    /// Its name in the datasheet.
    pub name: &'static str,
    pub kind: PinKind,
    pub pads: &'static [&'static str],
}

/// A pin of a part in a circuit.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Pin(pub(crate) u32);

/// The pins of a kind of part, one field each. [`pins!`](crate::pins) writes these.
pub trait Pins: Copy + 'static {
    const TABLE: &'static [PinInfo];
    fn make(next: impl FnMut() -> Pin) -> Self;
}

/// A part without pins: a mark, a hole.
impl Pins for () {
    const TABLE: &'static [PinInfo] = &[];
    fn make(_: impl FnMut() -> Pin) -> Self {}
}

/// The pins of a part: `field: Kind "name in the datasheet" [pads]`.
///
/// ```
/// use gruenspan::prelude::*;
/// pins! {
///     /// A small transistor in SOT-23.
///     pub struct NpnPins { base: Input "B" [1], emitter: Passive "E" [2], collector: Passive "C" [3] }
/// }
/// ```
#[macro_export]
macro_rules! pins {
    ($(#[$doc:meta])* $vis:vis struct $name:ident {
        $($field:ident : $kind:ident $label:literal [$($pad:literal),+]),+ $(,)?
    }) => {
        $(#[$doc])*
        #[derive(Clone, Copy, Debug)]
        $vis struct $name { $(pub $field: $crate::Pin),+ }

        impl $crate::Pins for $name {
            const TABLE: &'static [$crate::PinInfo] = &[$($crate::PinInfo {
                field: stringify!($field),
                name: $label,
                kind: $crate::PinKind::$kind,
                pads: &[$(stringify!($pad)),+],
            }),+];
            fn make(mut next: impl FnMut() -> $crate::Pin) -> Self {
                $(let $field = next();)+
                $name { $($field),+ }
            }
        }
    };
}

/// The voltage from pin `from` to pin `to` has to stay within `volts`.
#[derive(Clone, Copy, Debug)]
pub struct Rating {
    pub from: Pin,
    pub to: Pin,
    pub volts: Volts,
}

/// What a part stands besides voltages. A simulation tells what it sees: [`stands`](crate::sim::stands).
#[derive(Clone, Copy, Debug)]
pub enum Limit {
    /// The voltage from one pin to another, in its mean for good: what stops surges sees more for a moment. Checked against the
    /// voltages of the nets like a [`Rating`].
    Across(Pin, Pin, Volts),
    /// The current into a pin, in its mean for good. What flows out of it is negative.
    Steady(Pin, Amps),
    /// The current into a pin at any moment.
    Peak(Pin, Amps),
    /// The peak of one half sine into a pin, and how long that lasts: 30 A for 8.3 ms. What is shorter may be more, in the way that
    /// makers of rectifiers count: the square of the current, summed over a stretch, grows with the root of its length. Below 0.1 ms
    /// that is not said to hold, and what is allowed for 0.1 ms counts.
    Surge(Pin, Amps, Seconds),
    /// Heat, in its mean for good.
    Heat(Watts),
    /// Heat, in its mean over any stretch so long.
    Pulse(Watts, Seconds),
    /// The same for what flows from one pin to another, where a part has more than one way and each stands so much by itself: the
    /// current into the first pin times the voltage between the two.
    PulseAt(Pin, Pin, Watts, Seconds),
}

/// What has to be around a part for it to work, and for its model to say the truth.
///
/// A converter whose model knows nothing of the switching gives its 3.3 V without a coil as well. The model is right only where its assumptions
/// hold, and here it says them. A circuit in which they do not has failed, whatever the simulation says.
#[derive(Clone, Copy, Debug)]
pub enum Need {
    /// So much from one pin to the other, in capacitors that are good for that ([`Role::Decouples`]) and that count for nobody else. What
    /// counts is what is printed on them.
    Decoupled(Pin, Pin, Farads),
    /// A coil at the first pin, and behind it so much to the second one.
    Choke(Pin, Henries, Pin, Farads),
    /// Something that lets current through from the first pin to the second one, and not back.
    Rectifier(Pin, Pin),
    /// The first pin on the net of the second one, or behind a resistor of so much at the most.
    Tied(Pin, Pin, Ohms),
}

/// What a part can be to others: the answer to a [`Need`].
#[derive(Clone, Copy, Debug)]
pub enum Role {
    /// A capacitor that is quick enough for what switches.
    Decouples(Pin, Pin, Farads),
    Chokes(Pin, Pin, Henries),
    /// From, to.
    Rectifies(Pin, Pin),
    Resists(Pin, Pin, Ohms),
}

/// Something one can buy and solder.
///
/// Only its pins, the letter of its reference and its footprint are asked for. Everything else is an ability it may
/// have, and one it does not have is reported and not taken for granted.
pub trait Part: 'static {
    type Pins: Pins;

    /// The letter of its reference: R, C, U.
    fn prefix(&self) -> &str;

    /// library:name
    fn footprint(&self) -> &str;

    /// Printed beside its reference: 100n, 10k.
    fn value(&self) -> String {
        String::new()
    }

    /// Manufacturer's number, supplier's number, ...
    fn fields(&self) -> Vec<(&str, &str)> {
        vec![]
    }

    /// Which voltages it stands. Checked wherever the voltages of the two nets are known.
    fn ratings(&self, _pins: &Self::Pins) -> Vec<Rating> {
        vec![]
    }

    /// Which currents and how much heat it stands.
    fn limits(&self, _pins: &Self::Pins) -> Vec<Limit> {
        vec![]
    }

    /// What has to be around it, each with who says so.
    fn needs(&self, _pins: &Self::Pins) -> Vec<(Need, &'static str)> {
        vec![]
    }

    /// What it can be to others.
    fn roles(&self, _pins: &Self::Pins) -> Vec<Role> {
        vec![]
    }

    /// What somebody may join on the finished board, with a drop of solder. That is no fault but a setting, and the board has to work either way: [`Circuit::settings`](crate::Circuit::settings).
    fn sets(&self, _pins: &Self::Pins) -> Vec<(Pin, Pin)> {
        vec![]
    }

    /// How it behaves, if anybody has said so.
    fn spice(&self) -> Option<&dyn Spice<Self::Pins>> {
        None
    }
}
