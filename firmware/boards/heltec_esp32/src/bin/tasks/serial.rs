// provide enmesh primitives
use enmesh_firmware::prelude::*;
/// logging tag
const TAG: &str = "[serial]";

// provide access to ESP32 SoC
use soc_esp32::*;

/// convenience structure for serial interface
pub(crate) struct SerialIo {
    pub uart: esp_hal::peripherals::UART0<'static>,
    pub rx: esp_hal::gpio::Input<'static>,
    pub tx: esp_hal::gpio::Output<'static>,
}

pub(crate) struct Serial {
    serial: esp_hal::uart::Uart<'static, esp_hal::Blocking>,
}
impl Serial {
    pub fn new(serial_io: SerialIo) -> Self {
        Self {
            serial: esp_hal::uart::Uart::new(serial_io.uart, esp_hal::uart::Config::default())
                .unwrap()
                .with_rx(serial_io.rx)
                .with_tx(serial_io.tx),
        }
    }
}
impl embedded_io::ErrorType for Serial {
    type Error = embedded_io::ErrorKind;
}
impl embedded_io::Write for Serial {
    fn write(&mut self, buf: &[u8]) -> Result<usize, Self::Error> {
        return match self.serial.write(buf) {
            Ok(size) => Ok(size),
            Err(_) => {
                debug_assert!(false, "serial write should never fail");
                Err(embedded_io::ErrorKind::BrokenPipe)
            }
        };
    }

    fn flush(&mut self) -> Result<(), Self::Error> {
        return match self.serial.flush() {
            Ok(_) => Ok(()),
            Err(e) => {
                debug!("{TAG} failed flush: {:?}", e);
                Err(embedded_io::ErrorKind::BrokenPipe)
            }
        };
    }
}

impl embedded_io::Read for Serial {
    fn read(&mut self, buf: &mut [u8]) -> Result<usize, Self::Error> {
        return if self.serial.read_ready() {
            return match self.serial.read(buf) {
                Ok(size) => Ok(size),
                Err(e) => {
                    debug!("{TAG} failed read: {:?}", e);
                    Err(embedded_io::ErrorKind::BrokenPipe)
                }
            };
        } else {
            // no data available
            Ok(0)
        };
    }
}

// pub(crate) struct Serial
// {

// }
// impl Serial {
//     pub fn init(serial_io: SerialIo) -> Self
//     {
//         Self {

//         }
//     }
// }
// impl embedded_io::ErrorType for Serial {
//     type Error = embedded_io::ErrorKind;
// }
// impl embedded_io::Write for Serial {

//     fn write(&mut self, buf: &[u8]) -> Result<usize, Self::Error> {
//         todo!()
//     }

//     fn flush(&mut self) -> Result<(), Self::Error> {
//         todo!()
//     }
// }
// unsafe impl Send for Serial {
// }

// // pub(crate) fn init_logger(
// //     usb_serial_io: &UsbSerialIo
// // ) {
// //     let serial = esp_hal::uart::Uart::new(
// //         usb_serial_io.uart,
// //         esp_hal::uart::Config::default(),
// //     )
// //     .unwrap()
// //     .with_tx(usb_serial_io.tx);
// //     use esp_hal::uart::Uart;
// //     use esp_hal::Blocking;
// //     static WRITER: static_cell::StaticCell<Uart<'static, Blocking>> = static_cell::StaticCell::new();
// //     esp_log::init(WRITER.init(serial));
// // }

// // // #[embassy_executor::task]
// // // pub(crate) async fn task_usb_serial(
// // //     global_state: &'static RwLock<NoopRawMutex, enmesh_firmware::State>,
// // //     usb_serial_io: UsbSerialIo,
// // // ) {
// // //     let esp_serial = esp_hal::uart::Uart::new(
// // //         usb_serial_io.uart,
// // //         esp_hal::uart::Config::default().with_baudrate(115_200), // match Meshcore baudrate
// // //     )
// // //     .unwrap()
// // //     .with_rx(usb_serial_io.rx)
// // //     .with_tx(usb_serial_io.tx)
// // //     .into_async();
// // //     debug!("usb serial initialized");

// // //     let serial = EnmeshSerial::new(esp_serial);
// // //     enmesh_firmware::serial::run(&global_state, serial).await;

// // //     error!("usb serial thread ended");
// // // }

// // // struct EnmeshSerial {
// // //     serial: esp_hal::uart::Uart<'static, esp_hal::Async>,
// // // }
// // // impl EnmeshSerial {
// // //     fn new(serial: esp_hal::uart::Uart<'static, esp_hal::Async>) -> Self {
// // //         Self { serial }
// // //     }
// // // }
// // // impl enmesh_firmware::serial::Serial for EnmeshSerial {
// // //     type RxError = esp_hal::uart::RxError;
// // //     type TxError = esp_hal::uart::TxError;

// // //     async fn read_async(&mut self, buffer: &mut [u8]) -> Result<usize, Self::RxError> {
// // //         self.serial.read_async(buffer).await
// // //     }

// // //     async fn write_async(&mut self, buffer: &[u8]) -> Result<usize, Self::TxError> {
// // //         self.serial.write_async(buffer).await
// // //     }
// // // }
