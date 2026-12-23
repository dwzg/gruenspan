//! can-node's firmware with the pins of the chip. All it does is in `../../firmware`; `../../tests/firmware.rs` runs that
//! on the simulated board, set up in the same way.
#![no_std]
#![no_main]

use can_node_firmware::{Millivolts, Node, TURN, pin};
use esp_backtrace as _;
use esp_hal::analog::adc::{Adc, AdcCalCurve, AdcConfig, AdcPin, Attenuation};
use esp_hal::delay::Delay;
use esp_hal::gpio::{Input, InputConfig, Level, Output, OutputConfig};
use esp_hal::peripherals::ADC1;
use esp_hal::twai::{BaudRate, TwaiConfiguration, TwaiMode};
use esp_hal::{Blocking, main};

esp_bootloader_esp_idf::esp_app_desc!();

struct Battery<'d, P> {
    adc: Adc<'d, ADC1<'d>, Blocking>,
    pin: AdcPin<P, ADC1<'d>, AdcCalCurve<ADC1<'d>>>,
}

impl<P: esp_hal::analog::adc::AdcChannel> Millivolts for Battery<'_, P> {
    fn millivolts(&mut self) -> u16 {
        nb::block!(self.adc.read_oneshot(&mut self.pin)).unwrap_or(0)
    }
}

#[main]
fn main() -> ! {
    let p = esp_hal::init(esp_hal::Config::default());

    // the board has its own pull-up on this pin
    let ignition = Input::new(pin!(p.ignition), InputConfig::default());
    let led = Output::new(pin!(p.led), Level::Low, OutputConfig::default());

    // up to 1.3 V, where this ADC is at its best: the divider makes 1 V of 16 V
    let mut config = AdcConfig::new();
    let Ok(pin) = config.enable_pin_with_cal(pin!(p.battery), Attenuation::_6dB) else {
        panic!("no channel for this pin")
    };
    let Ok(adc) = Adc::new(p.ADC1, config) else { panic!("somebody else has the ADC") };
    let battery = Battery { adc, pin };

    const { assert!(can_node_firmware::RATE == 500_000) };
    let can = TwaiConfiguration::new(p.TWAI0, pin!(p.can_rx), pin!(p.can_tx), BaudRate::B500K, TwaiMode::Normal);

    let mut node = Node::new(ignition, battery, led, can.start());
    let delay = Delay::new();
    loop {
        node.turn();
        delay.delay_millis(TURN);
    }
}
