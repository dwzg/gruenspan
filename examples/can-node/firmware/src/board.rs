//! Which pin is what, and what the board does to the battery's voltage. Written by `cargo run -p can-node`.

/// `pin!(peripherals.led)` is the pin of the chip on which the board has its LED.
#[macro_export]
macro_rules! pin {
    ($p:ident.ignition) => {
        $p.GPIO0
    };
    ($p:ident.battery) => {
        $p.GPIO3
    };
    ($p:ident.can_tx) => {
        $p.GPIO10
    };
    ($p:ident.can_rx) => {
        $p.GPIO20
    };
    ($p:ident.led) => {
        $p.GPIO7
    };
}

/// The voltage behind the input's diode, in thousandths of the reading.
pub const TIMES: u32 = 15709;
/// About what the diode takes, in mV.
pub const DIODE: u32 = 550;
/// The ignition is on from this reading on, in mV: the line has 3.5 V then.
pub const COUNTS_FROM: u16 = 318;
