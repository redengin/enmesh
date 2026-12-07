//! # LED Abstraction
//!
//! provides support for LEDs of either ACTIVE_HIGH or ACTIVE-LOW


pub trait LedState {
    type Error;
    fn on(&mut self) -> Result<(), Self::Error>;
    fn off(&mut self) -> Result<(), Self::Error>;
}

pub struct Led<PIN> {
    pin: PIN,
    active_high: bool,
}

impl<PIN: embedded_hal::digital::OutputPin> Led<PIN> {
    pub fn active_high(pin: PIN) -> Self {
        Self {
            pin,
            active_high: true,
        }
    }

    pub fn active_low(pin: PIN) -> Self {
        Self {
            pin,
            active_high: false,
        }
    }
}

impl<PIN: embedded_hal::digital::OutputPin> LedState for Led<PIN> {
    type Error = PIN::Error;

    fn on(&mut self) -> Result<(), Self::Error> {
        match self.active_high {
            true => self.pin.set_high(),
            false => self.pin.set_low(),
        }
    }

    fn off(&mut self) -> Result<(), Self::Error> {
        match self.active_high {
            true => self.pin.set_low(),
            false => self.pin.set_high(),
        }
    }
}
//------------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use mockall::mock;

    mock! {
        pub Led {}

        impl embedded_hal::digital::ErrorType for Led {
            type Error = core::convert::Infallible;
        }

        impl embedded_hal::digital::OutputPin for Led {
            fn set_low(&mut self) -> Result<(), core::convert::Infallible>;
            fn set_high(&mut self) -> Result<(), core::convert::Infallible>;
        }
    }

    #[test]
    fn active_high_led_on() {
        let mut pin = MockLed::new();
        pin.expect_set_high().times(1).return_const(Ok(()));
        let mut led = Led::active_high(pin);
        led.on().unwrap();
    }

    #[test]
    fn active_high_led_off() {
        let mut pin = MockLed::new();
        pin.expect_set_low().times(1).return_const(Ok(()));
        let mut led = Led::active_high(pin);
        led.off().unwrap();
    }

    #[test]
    fn active_low_led_on() {
        let mut pin = MockLed::new();
        pin.expect_set_low().times(1).return_const(Ok(()));
        let mut led = Led::active_low(pin);
        led.on().unwrap();
    }

    #[test]
    fn active_low_led_off() {
        let mut pin = MockLed::new();
        pin.expect_set_high().times(1).return_const(Ok(()));
        let mut led = Led::active_low(pin);
        led.off().unwrap();
    }
}
