//! # Button Abstraction
//!
//! provides support for buttons of either ACTIVE-HIGH or ACTIVE-LOW

pub trait ButtonState {
    type Error;

    /// Check if the button is pressed
    fn is_active(&mut self) -> Result<bool, Self::Error>;
}

pub struct Button<PIN> {
    pin: PIN,
    active_high: bool,
}

// Provide support for embedded_hal InputPin
//------------------------------------------------------------------------------
impl<PIN: embedded_hal::digital::InputPin> Button<PIN> {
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

impl<PIN: embedded_hal::digital::InputPin> ButtonState for Button<PIN> {
    type Error = PIN::Error;

    /// Returns the current state of the PIN
    /// - no debouncing is implemented
    fn is_active(&mut self) -> Result<bool, Self::Error> {
        if self.active_high {
            self.pin.is_high()
        } else {
            self.pin.is_low()
        }
    }
}
//------------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    struct HighPin;
    impl embedded_hal::digital::ErrorType for HighPin {
        type Error = core::convert::Infallible;
    }

    impl embedded_hal::digital::InputPin for HighPin {
        fn is_high(&mut self) -> Result<bool, Self::Error> {
            Ok(true)
        }

        fn is_low(&mut self) -> Result<bool, Self::Error> {
            Ok(false)
        }
    }

    struct LowPin;
    impl embedded_hal::digital::ErrorType for LowPin {
        type Error = core::convert::Infallible;
    }

    impl embedded_hal::digital::InputPin for LowPin {
        fn is_high(&mut self) -> Result<bool, Self::Error> {
            Ok(false)
        }

        fn is_low(&mut self) -> Result<bool, Self::Error> {
            Ok(true)
        }
    }

    #[test]
    fn test_active_high_button() {
        let mut high_button = Button::active_high(HighPin);
        assert!(high_button.is_active().unwrap());
        let mut low_button = Button::active_high(LowPin);
        assert!(!low_button.is_active().unwrap());
    }

    #[test]
    fn test_active_low_button() {
        let mut high_button = Button::active_low(HighPin);
        assert!(!high_button.is_active().unwrap());
        let mut low_button = Button::active_low(LowPin);
        assert!(low_button.is_active().unwrap());
    }
}
