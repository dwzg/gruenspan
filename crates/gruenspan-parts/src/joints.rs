//! Where one circuit meets another. A joint joins the nets and says what the way between the two has to be like, so that no
//! board has to say it again. The grounds are joined too.
use crate::circuits::*;
use crate::supply::SupplyPorts;
use gruenspan::prelude::*;

impl CarInputPorts {
    /// The two pins at which the car's lead comes in.
    pub fn comes_in(&self, c: &mut Circuit, battery: Pin, gnd: Pin) {
        c.join((self.lead, battery));
        c.join((self.gnd, gnd));
        let surge = "the surge goes through the diode to the TVS before it reaches the rest";
        c.require(path(self.reverse.anode, battery, 12.0), surge);
        let back = "the TVS sends its surge back into the lead, not through the ground of the rest";
        c.require(path(self.surge.anode, gnd, 20.0), back);
    }

    /// Feeds a converter.
    pub fn feeds(&self, c: &mut Circuit, converter: &SupplyPorts) {
        c.join((self.rail, converter.vin));
        c.join((self.gnd, converter.gnd));
        let why = "the converter is fed from the bulk capacitor, not by way of other loads";
        c.require(path(converter.input, self.bulk.a, 25.0).vias(1), why);
    }

    /// Its voltage is measured.
    pub fn is_seen_by(&self, c: &mut Circuit, sense: &SupplySensePorts) {
        c.join((self.rail, sense.rail));
        c.join((self.gnd, sense.gnd));
    }
}

impl SupplyPorts {
    /// Feeds the controller.
    pub fn feeds(&self, c: &mut Circuit, mcu: &ControllerPorts) {
        c.join((self.vout, mcu.supply));
        c.join((self.gnd, mcu.gnd));
        let why = "345 mA in transmit bursts: no long way round";
        c.require(path(self.output, mcu.ic.v33, 45.0).vias(2), why);
    }
}

impl ControllerPorts {
    /// Measures a supply at one of its pins.
    pub fn measures(&self, c: &mut Circuit, pin: Pin, sense: &SupplySensePorts) {
        c.join((pin, sense.out));
        c.join((self.gnd, sense.gnd));
        c.require(near(sense.filter.a, pin, 8.0), "an ADC input behind 1 M: its filter at the pin");
        let why = "Espressif ESP32-C3 series, v2.5, page 57, table 5-5: the ADC is as good as that with 100 nF";
        c.need(Need::Decoupled(pin, self.ic.gnd, farads(100e-9)), why);
    }

    /// USB goes to these two pads.
    pub fn talks_usb(&self, c: &mut Circuit, minus: Pin, plus: Pin) {
        for (pad, pin) in [(minus, self.ic.io18), (plus, self.ic.io19)] {
            c.join((pad, pin));
            c.volts(pin, volts(0.0).to(3.6).source("USB 2.0, table 7-7: a high is 3.6 V at the most"));
            c.require(near(pad, pin, 6.0), "USB without a long stub");
        }
    }
}
