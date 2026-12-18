//! # Shared state for firmware
//! 

// provide the enmesh primitives
use crate::prelude::*;

use common::static_cell;
/// shared global State
/// * NoopRawMutex - constrained to single executor
pub static STATE: static_cell::StaticCell<RwLock<NoopRawMutex, State>> =
    static_cell::StaticCell::new();

#[derive(Default, Clone)]
pub struct State {
    pub firmware_version: &'static str,

    /// persisted in non-volatile memory
    pub settings: crate::Settings,

    // dynamic state
    pub battery_state: BatteryState,
    pub wifi_status: WiFiStatus,
    pub ble_status: BleStatus,
    pub storage_status: StorageStatus,
}
impl State {
    pub fn new() -> Self {
        Self {
            firmware_version: env!("CARGO_PKG_VERSION"),
            ..Default::default()
        }
    }
}

#[derive(Default, Copy, Clone, PartialEq)]
pub enum BatteryState {
    #[default]
    NotAvailable,
    Available {
        percent_charged: u8,
    },
}
impl core::fmt::Display for BatteryState {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::NotAvailable => f.write_str("N/A"),
            Self::Available { percent_charged } => f.write_fmt(format_args!("{}", percent_charged)),
        }
    }
}

#[derive(Default, Copy, Clone, PartialEq)]
pub enum WiFiStatus {
    #[default]
    NotAvailable,
    NotConfigured,
    Connected,
    Disconnected,
}
impl core::fmt::Display for WiFiStatus {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::NotAvailable => f.write_str("N/A"),
            Self::NotConfigured => f.write_str("Not Configured"),
            Self::Connected => f.write_str("connected"),
            Self::Disconnected => f.write_str("connecting..."),
        }
    }
}

#[derive(Default, Copy, Clone, PartialEq)]
pub enum BleStatus {
    #[default]
    NotAvailable,
    Advertising,
    Pairing {
        passkey: u32,
    },
    Connected,
}
impl core::fmt::Display for BleStatus {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::NotAvailable => f.write_str("N/A"),
            Self::Advertising => f.write_str("advertising"),
            Self::Pairing { passkey: _ } => f.write_str("pairing"),
            Self::Connected => f.write_str("connected"),
        }
    }
}

#[derive(Default, Copy, Clone)]
pub struct StorageStatus {
    pub capacity: usize,
    pub used: usize,
}
impl StorageStatus {
    pub fn free_percent(&self) -> usize {
        return if self.capacity <= 0 {
            0
        } else {
            (100 * (self.capacity - self.used)) / self.capacity
        };
    }
}
