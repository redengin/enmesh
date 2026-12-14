//! # Bare-metal HAL for all Espressif ESP32 devices
//! https://docs.rs/esp-hal/latest/esp_hal/
//!
//! [embassy.rs](https://github.com/embassy-rs/embassy) support
//!

// firmware runs in no_std environments
#![cfg_attr(not(test), no_std)]

// populates the application descriptor of esp32 bootloader
esp_bootloader_esp_idf::esp_app_desc!();

// re-export esp32 crates
pub use esp_alloc;
pub use esp_backtrace;
pub use esp_bootloader_esp_idf;
pub use esp_hal;
pub use esp_println;
pub use esp_radio;
pub use esp_rtos;
pub use esp_storage;

/// provide onchip storage
pub mod onchip_storage;

// provide the shared crates via re-export
use common::*;

/// provide logging timestamps
#[unsafe(no_mangle)]
pub extern "Rust" fn _esp_println_timestamp() -> u64 {
    // Returns milliseconds since power on
    esp_hal::time::Instant::now()
        .duration_since_epoch()
        .as_millis()
}

/// provide a less verbose panic handler
#[cfg(not(feature = "esp-backtrace-panic"))]
#[panic_handler]
fn panic(info: &core::panic::PanicInfo) -> ! {
    // provide logging primitives
    use log::*;
    // display location
    if let Some(location) = info.location() {
        error!(
            "PANIC at {} {}:{}",
            location.file(),
            location.line(),
            location.column()
        );
    }
    // display message
    error!("{}", info.message());

    loop {
        // wait for logging message to publish
        let delay = esp_hal::delay::Delay::new();
        delay.delay_millis(1000);

        // if release build, soft-reboot the system
        #[cfg(not(debug_assertions))]
        esp_hal::system::software_reset()
    }
}

/// reclaim bootloader RAM to provide 64K heap
pub fn init_heap() {
    use esp_hal::ram;
    esp_alloc::heap_allocator!(#[ram(reclaimed)] size: 64 * 1024);
}

/// Configure pin as an InputPin
#[macro_export]
macro_rules! InputPin {
    ($pin:expr) => {
        esp_hal::gpio::Input::new($pin, esp_hal::gpio::InputConfig::default())
    };
}

/// Configure pin as an OutputPin
#[macro_export]
macro_rules! OutputPin {
    ($pin:expr) => {
        esp_hal::gpio::Output::new(
            $pin,
            esp_hal::gpio::Level::Low,
            esp_hal::gpio::OutputConfig::default(),
        )
    };
    ($pin:expr, $level:expr) => {
        esp_hal::gpio::Output::new($pin, $level, esp_hal::gpio::OutputConfig::default())
    };
}

/// Configure pin for use as both an InputPin and OutputPin
#[macro_export]
macro_rules! FlexPin {
    ($pin:expr) => {{
        let mut pin = esp_hal::gpio::Flex::new($pin);
        pin.apply_output_config(
            &esp_hal::gpio::OutputConfig::default()
                .with_drive_mode(esp_hal::gpio::DriveMode::OpenDrain),
        );
        pin.set_input_enable(true);
        pin.set_output_enable(true);

        pin
    }};
}
