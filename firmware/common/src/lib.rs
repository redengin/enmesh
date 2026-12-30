//! # Common crates used for firmware implementations
//!
//! [embassy.rs](https://github.com/embassy-rs/embassy) based
//!

// firmware runs in no_std environments
#![cfg_attr(not(test), no_std)]

/// provide logging
/// - defmt isn't used, as the serial port is used for CLI configuration
pub use log;

// embedded primitives
//------------------------------------------------------------------------------
pub use embedded_io;
pub use embedded_hal;
pub use embedded_hal_async;
pub use embedded_hal_bus;
pub use embedded_storage;
pub use heapless;
pub use static_cell;
//------------------------------------------------------------------------------

// embassy RTOS support
//------------------------------------------------------------------------------
pub use embassy_embedded_hal;
pub use embassy_executor;
pub use embassy_futures;
pub use embassy_sync;
pub use embassy_time;
pub use embassy_usb;
//------------------------------------------------------------------------------

// LoRa support
//------------------------------------------------------------------------------
pub use lora_modulation;
pub use lora_phy;
//------------------------------------------------------------------------------

// graphics support
//------------------------------------------------------------------------------
pub use display_interface;
pub use embedded_graphics;
pub use embedded_layout;
pub use profont;
pub use tinyqoi;
//------------------------------------------------------------------------------

// bluetooth support
//------------------------------------------------------------------------------
pub use trouble_host;
//------------------------------------------------------------------------------

// hardware support
//------------------------------------------------------------------------------
pub mod button;
pub mod led;
//------------------------------------------------------------------------------
