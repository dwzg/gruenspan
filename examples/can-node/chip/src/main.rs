//! can-node's firmware with the pins of the chip. All it does is in `../../firmware`; `../../tests/firmware.rs` runs that
//! on the simulated board, set up in the same way.
#![no_std]
#![no_main]

use core::cell::RefCell;

use can_node_firmware::inside::{Act, Hands, know};
use can_node_firmware::know::HANDS;
use can_node_firmware::{Line, Millivolts, Node, TURN, pin};
use esp_backtrace as _;
use esp_hal::analog::adc::{Adc, AdcCalCurve, AdcConfig, AdcPin, Attenuation};
use esp_hal::delay::Delay;
use esp_hal::gpio::{Flex, InputConfig, Level, Output, OutputConfig, Pull};
use esp_hal::peripherals::{ADC1, GPIO0, GPIO1, GPIO2, GPIO3, GPIO4, Peripherals};
use esp_hal::twai::{BaudRate, EspTwaiError, EspTwaiFrame, Twai, TwaiConfiguration, TwaiMode};
use esp_hal::{Blocking, main};

esp_bootloader_esp_idf::esp_app_desc!();

/// Two pins measure in turn, with the one ADC that there is.
struct Measured<'a, 'd, P> {
    adc: &'a RefCell<Adc<'d, ADC1<'d>, Blocking>>,
    pin: AdcPin<P, ADC1<'d>, AdcCalCurve<ADC1<'d>>>,
}

impl<P: esp_hal::analog::adc::AdcChannel> Millivolts for Measured<'_, '_, P> {
    fn millivolts(&mut self) -> u16 {
        nb::block!(self.adc.borrow_mut().read_oneshot(&mut self.pin)).unwrap_or(0)
    }
}

/// The CAN controller, and what it knows of how it goes.
struct Bus<'d>(Twai<'d, Blocking>);

impl Line for Bus<'_> {
    fn errors(&self) -> u8 {
        self.0.transmit_error_count()
    }

    fn is_off(&self) -> bool {
        self.0.is_bus_off()
    }
}

impl embedded_can::nb::Can for Bus<'_> {
    type Frame = EspTwaiFrame;
    type Error = EspTwaiError;

    fn transmit(&mut self, frame: &EspTwaiFrame) -> nb::Result<Option<EspTwaiFrame>, EspTwaiError> {
        self.0.transmit(frame).map(|_| None)
    }

    fn receive(&mut self) -> nb::Result<EspTwaiFrame, EspTwaiError> {
        self.0.receive()
    }
}

type Measures<'d, P> = AdcPin<P, ADC1<'d>, AdcCalCurve<ADC1<'d>>>;

/// The pins while the chip looks at itself, in the order of [`HANDS`]. Nobody else has them yet.
struct Pins<'d> {
    all: [Flex<'d>; 10],
    adc: Adc<'d, ADC1<'d>, Blocking>,
    io0: Measures<'d, GPIO0<'d>>,
    io1: Measures<'d, GPIO1<'d>>,
    io2: Measures<'d, GPIO2<'d>>,
    io3: Measures<'d, GPIO3<'d>>,
    io4: Measures<'d, GPIO4<'d>>,
}

const _: () = {
    let order: [&[u8]; 10] = [b"IO1", b"IO2", b"IO7", b"IO8", b"IO9", b"IO10", b"IO20", b"IO3", b"IO0", b"IO4"];
    assert!(HANDS.len() == order.len());
    let mut n = 0;
    while n < order.len() {
        let (a, b) = (HANDS[n].as_bytes(), order[n]);
        assert!(a.len() == b.len() && a[2] == b[2] && a[a.len() - 1] == b[b.len() - 1], "other pins than here");
        n += 1;
    }
};

impl<'d> Pins<'d> {
    fn new(p: &'d mut Peripherals) -> Self {
        let mut config = AdcConfig::new();
        // SAFETY: each of these pins is there twice, for the ADC and for its resistors. The ADC only reads it.
        let (io0, io1, io2, io3, io4) = unsafe {
            (
                p.GPIO0.clone_unchecked(),
                p.GPIO1.clone_unchecked(),
                p.GPIO2.clone_unchecked(),
                p.GPIO3.clone_unchecked(),
                p.GPIO4.clone_unchecked(),
            )
        };
        let all = [
            Flex::new(p.GPIO1.reborrow()),
            Flex::new(p.GPIO2.reborrow()),
            Flex::new(p.GPIO7.reborrow()),
            Flex::new(p.GPIO8.reborrow()),
            Flex::new(p.GPIO9.reborrow()),
            Flex::new(p.GPIO10.reborrow()),
            Flex::new(p.GPIO20.reborrow()),
            Flex::new(p.GPIO3.reborrow()),
            Flex::new(p.GPIO0.reborrow()),
            Flex::new(p.GPIO4.reborrow()),
        ];
        // up to 2.5 V
        let (Ok(io0), Ok(io1), Ok(io2), Ok(io3), Ok(io4)) = (
            config.enable_pin_with_cal(io0, Attenuation::_11dB),
            config.enable_pin_with_cal(io1, Attenuation::_11dB),
            config.enable_pin_with_cal(io2, Attenuation::_11dB),
            config.enable_pin_with_cal(io3, Attenuation::_11dB),
            config.enable_pin_with_cal(io4, Attenuation::_11dB),
        ) else {
            panic!("no channel for one of these pins")
        };
        let Ok(adc) = Adc::new(p.ADC1.reborrow(), config) else { panic!("somebody else has the ADC") };
        let mut it = Pins { all, adc, io0, io1, io2, io3, io4 };
        for pin in [2, 3, 4, 5, 6] {
            it.all[pin].set_input_enable(true);
        }
        it
    }
}

impl Hands for Pins<'_> {
    fn act(&mut self, pin: u8, act: Option<Act>) {
        let pin = &mut self.all[usize::from(pin)];
        pin.set_output_enable(false);
        let pull = match act {
            Some(Act::PullUp) => Pull::Up,
            Some(Act::PullDown) => Pull::Down,
            _ => Pull::None,
        };
        pin.apply_input_config(&InputConfig::default().with_pull(pull));
        if let Some(Act::High | Act::Low) = act {
            pin.set_level(if act == Some(Act::High) { Level::High } else { Level::Low });
            pin.set_output_enable(true);
        }
    }

    fn read(&mut self, pin: u8) -> i16 {
        let read = match pin {
            0 => nb::block!(self.adc.read_oneshot(&mut self.io1)),
            1 => nb::block!(self.adc.read_oneshot(&mut self.io2)),
            7 => nb::block!(self.adc.read_oneshot(&mut self.io3)),
            8 => nb::block!(self.adc.read_oneshot(&mut self.io0)),
            9 => nb::block!(self.adc.read_oneshot(&mut self.io4)),
            _ => Ok(self.all[usize::from(pin)].is_high().into()),
        };
        read.unwrap_or(0) as i16
    }
}

#[main]
fn main() -> ! {
    let mut p = esp_hal::init(esp_hal::Config::default());
    let mut delay = Delay::new();
    let found = know(&mut Pins::new(&mut p), &mut delay);

    let led = Output::new(pin!(p.led), Level::Low, OutputConfig::default());

    // up to 1.3 V, where this ADC is at its best: the divider makes 1 V of 16 V
    let mut config = AdcConfig::new();
    let Ok(battery) = config.enable_pin_with_cal(pin!(p.battery), Attenuation::_6dB) else {
        panic!("no channel for this pin")
    };
    // up to 2.5 V: 16 V at the ignition are 1.5 V here
    let Ok(ignition) = config.enable_pin_with_cal(pin!(p.ignition), Attenuation::_11dB) else {
        panic!("no channel for this pin")
    };
    let Ok(adc) = Adc::new(p.ADC1, config) else { panic!("somebody else has the ADC") };
    let adc = RefCell::new(adc);
    let (ignition, battery) = (Measured { adc: &adc, pin: ignition }, Measured { adc: &adc, pin: battery });

    const { assert!(can_node_firmware::RATE == 500_000) };
    let can = TwaiConfiguration::new(p.TWAI0, pin!(p.can_rx), pin!(p.can_tx), BaudRate::B500K, TwaiMode::Normal);

    let mut node = Node::new(ignition, battery, led, Bus(can.start())).knows(found);
    loop {
        node.turn();
        delay.delay_millis(TURN);
    }
}
