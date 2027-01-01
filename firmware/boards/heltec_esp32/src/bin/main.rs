//! # Heltec Platform Support
//! (see Cargo.toml **features** to choose platform)

#![no_std]
#![no_main]

use common::static_cell;
/// provide enmesh firmware primitives
use enmesh_firmware::prelude::*;

/// provide access to esp32 hardware (and panic handler)
use soc_esp32::*;

/// provide task implementations
mod tasks;

#[soc_esp32::esp_rtos::main]
async fn main(spawner: embassy_executor::Spawner) {
    // create a heap for alloc support
    soc_esp32::init_heap();

    // initialize the SoC
    let peripherals = if cfg!(feature = "disable-esp32-radio") {
        // use default clock tickrate to save power
        esp_hal::init(esp_hal::Config::default())
    } else {
        // max clock tickrate required for WiFI/BLE
        esp_hal::init(esp_hal::Config::default().with_cpu_clock(esp_hal::clock::CpuClock::max()))
    };

    // map the serial port
    let serial_io = tasks::serial::SerialIo {
        uart: peripherals.UART0,
        rx: InputPin!(peripherals.GPIO44),
        tx: OutputPin!(peripherals.GPIO43),
    };
    static LOG_WRITER: static_cell::StaticCell<tasks::serial::Serial> =
        static_cell::StaticCell::new();
    let serial = tasks::serial::Serial::new(serial_io);
    // initialize logging (per ESP_LOG environment)
    esp_log::init(LOG_WRITER.init(serial));

    // initialize RTOS
    debug!("initializing RTOS...");
    use esp_hal::timer::timg::TimerGroup;
    let timg0 = TimerGroup::new(peripherals.TIMG0);
    esp_rtos::start(timg0.timer0);
    // TODO by default idle hook simply runs WFI - but perhaps we want to do more to save power?
    // esp_rtos::start_with_idle_hook(timg0.timer0, sw_int.software_interrupt0, idle_hook);

    // initialize global state
    debug!("initializing global state...");
    // create globally shared state
    let global_state = enmesh_firmware::STATE.init(RwLock::new(enmesh_firmware::State::new()));

    // Map the LoRa hardware interfaces to peripherals
    //--------------------------------------------------------------------------------
    // debug!("creating LoRa peripheral interface...");
    // #[cfg(feature = "wireless_stick_v3")]
    // let lora_io = tasks::lora::LoraIo {
    //     reset: OutputPin!(peripherals.GPIO7),
    //     dio: InputPin!(peripherals.GPIO26),
    //     // FIXME no PIN identified for BUSY in schematic
    //     busy: InputPin!(peripherals.GPIO13),
    //     spi: peripherals.SPI2,
    //     nss: OutputPin!(peripherals.GPIO18, esp_hal::gpio::Level::High),
    //     sck: OutputPin!(peripherals.GPIO5),
    //     mosi: OutputPin!(peripherals.GPIO27),
    //     miso: InputPin!(peripherals.GPIO19),
    // };
    // #[cfg(not(feature = "wireless_stick_v3"))]
    // let lora_io = tasks::lora::LoraIo {
    //     // use standard LoRa pins
    //     reset: OutputPin!(peripherals.GPIO12),
    //     dio: InputPin!(peripherals.GPIO14),
    //     busy: InputPin!(peripherals.GPIO13),
    //     spi: peripherals.SPI2,
    //     nss: OutputPin!(peripherals.GPIO8, esp_hal::gpio::Level::High),
    //     sck: OutputPin!(peripherals.GPIO9),
    //     mosi: OutputPin!(peripherals.GPIO10),
    //     miso: InputPin!(peripherals.GPIO11),
    // };

    // Map the UX hardware interfaces to peripherals
    //--------------------------------------------------------------------------------
    #[cfg(not(feature = "disable-ux"))]
    debug!("creating UX peripherals interface...");
    #[cfg(all(not(feature = "disable-ux"), feature = "wifi_lora_32-v3",))]
    let ux_io = tasks::ux::UxIo {
        button: InputPin!(peripherals.GPIO0),
        led: OutputPin!(peripherals.GPIO35),
        // start with screen powered off
        n_vext_control: Some(OutputPin!(peripherals.GPIO36, esp_hal::gpio::Level::High)),
        // start screen in RESET
        n_reset: OutputPin!(peripherals.GPIO21),
        i2c: peripherals.I2C0,
        scl: FlexPin!(peripherals.GPIO18),
        sda: FlexPin!(peripherals.GPIO17),
    };
    #[cfg(all(not(feature = "disable-ux"), feature = "wifi_lora_32-v4",))]
    let ux_io = tasks::ux::UxIo {
        button: InputPin!(peripherals.GPIO0),
        led: OutputPin!(peripherals.GPIO35),
        // start with screen powered off
        n_vext_control: Some(OutputPin!(peripherals.GPIO40, esp_hal::gpio::Level::High)),
        // start screen in RESET
        n_reset: OutputPin!(peripherals.GPIO21),
        i2c: peripherals.I2C0,
        scl: FlexPin!(peripherals.GPIO18),
        sda: FlexPin!(peripherals.GPIO17),
    };
    #[cfg(all(not(feature = "disable-ux"), feature = "wireless_stick_v3",))]
    let ux_io = tasks::ux::UxIo {
        button: InputPin!(peripherals.GPIO0),
        led: OutputPin!(peripherals.GPIO25),
        n_vext_control: None,
        // start screen in RESET
        n_reset: OutputPin!(peripherals.GPIO16, esp_hal::gpio::Level::High),
        i2c: peripherals.I2C0,
        scl: FlexPin!(peripherals.GPIO18),
        sda: FlexPin!(peripherals.GPIO17),
    };
    #[cfg(all(not(feature = "disable-ux"), feature = "wireless_paper"))]
    let ux_io = tasks::ux::UxIo {
        button: InputPin!(peripherals.GPIO0),
        led: OutputPin!(peripherals.GPIO18),
        // start with screen powered off
        n_vext_control: Some(OutputPin!(peripherals.GPIO45, esp_hal::gpio::Level::High)),
        // start screen in RESET
        n_reset: OutputPin!(peripherals.GPIO6, esp_hal::gpio::Level::High),
        n_busy: InputPin!(peripherals.GPIO7),
        spi: peripherals.SPI3,
        dc: OutputPin!(peripherals.GPIO5),
        cs: OutputPin!(peripherals.GPIO4),
        clk: OutputPin!(peripherals.GPIO3),
        sdi: OutputPin!(peripherals.GPIO2),
    };

    // create the tasks
    //================================================================================
    debug!("starting Persisted Settings task...");
    let mut storage = soc_esp32::onchip_storage::OnchipStorage::open(peripherals.FLASH);
    let persisted_settings_manager =
        enmesh_firmware::persisted_settings::PersistedSettingsManager::init(
            global_state,
            storage.settings_partition_a.as_mut(),
            storage.settings_partition_b.as_mut(),
        )
        .await;
    spawner.spawn(
        tasks::settings::task_persisted_settings(
            global_state,
            persisted_settings_manager,
            storage.settings_partition_a,
            storage.settings_partition_b,
        )
        .unwrap(),
    );

    // debug!("starting LoRa task...");
    // spawner.spawn(tasks::lora::task_lora(global_state, lora_io).unwrap());

    #[cfg(not(feature = "disable-ux"))]
    {
        debug!("starting UX task...");
        spawner.spawn(tasks::ux::task_ux(global_state, ux_io).unwrap());
    }

    // Wifi and BLE pin mapping & tasks
    //--------------------------------------------------------------------------------
    if cfg!(not(feature = "disable-esp32-radio")) {
        // debug!("creating enmesh WiFi bridge task...");
        // spawner.spawn(tasks::wifi::task_wifi_bridge(global_state, peripherals.WIFI).unwrap());
        // debug!("enmesh WiFi bridge task created");

        // debug!("creating enmesh ble compantion task...");
        // spawner.spawn(tasks::ble::task_ble_companion(global_state, peripherals.BT).unwrap());
        // debug!("enmesh ble companion task created");
    }

    //--------------------------------------------------------------------------------
    // debug!("creating usb serial task...");
    // hold off on starting up the serial interface (to allow boot logging to complete)
    // Timer::after_secs(2).await;
    // let usb_serial_io = tasks::usb_serial::UsbSerialIo {
    //     uart: peripherals.UART0,
    //     rx: InputPin!(peripherals.GPIO44),
    //     tx: OutputPin!(peripherals.GPIO43),
    // };
    // spawner.spawn(tasks::usb_serial::task_usb_serial(global_state, WRITER).unwrap());
    // debug!("usb serial task created");
    //--------------------------------------------------------------------------------

    info!("enmesh firmware running...");
}
