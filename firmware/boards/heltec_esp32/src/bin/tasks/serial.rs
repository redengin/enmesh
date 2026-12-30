// // // provide scheduling primitives
// // use enmesh_firmware::prelude::*;

// // provide common cargo
// use common::*;

// // provide access to SoC
// use soc_esp32::*;

// /// convenience structure for serial interface
// pub(crate) struct SerialIo {
//     pub uart: esp_hal::peripherals::UART0<'static>,
//     pub rx: esp_hal::gpio::Input<'static>,
//     pub tx: esp_hal::gpio::Output<'static>,
// }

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
