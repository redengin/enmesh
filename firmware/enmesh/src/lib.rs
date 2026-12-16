//! # Enmesh Firmware implementation (Hardware Agnostic)
//! `boards` map hardware and then leverage this crate to run Enmesh
//! 

// firmware runs in no_std environments
#![cfg_attr(not(test), no_std)]

// FIXME does this need alloc?
extern crate alloc;

/// provide primitives necessary to use enmesh firmware
pub mod prelude {
    pub use common::embassy_sync::blocking_mutex::raw::NoopRawMutex;
    pub use common::embassy_sync::rwlock::RwLock;
    pub use common::embassy_time::{Delay, Duration, Instant, Ticker, Timer};
    pub use common::log::*;
}

/// globally shared state (settings, status, etc.)
pub mod state;
pub use state::{STATE, State};

/// persistable settings
mod settings;
pub use settings::Settings;
pub mod persisted_settings;
pub mod storage;

/// LoRa protocol implementation
pub mod lora;

/// serial console support
pub mod serial;

/// UX experience
pub mod ux;

/// BLE support
pub mod ble;

/// support boards that allow turning off peripherals (i.e. save power)
pub trait PowerControl {
    /// returns true if power enabled
    fn is_powered(&self) -> bool {
        true
    }

    fn power_off(&mut self);

    #[allow(async_fn_in_trait)] // usage should never use Send()
    /// must reinitialize the hardware as necessary
    async fn power_on(&mut self);
}
