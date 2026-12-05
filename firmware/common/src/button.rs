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
