pub mod prelude {
    pub use super::battery::BatteryWidget;
    pub use super::ble_pairing_dialog::BlePairingDialog;
    pub use super::tab_bar::TabBar;
}

mod tab_bar;

mod battery;

mod ble_pairing_dialog;
