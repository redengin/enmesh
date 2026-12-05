// provide the common crates via re-export
use common::*;

// provide logging primitives
use log::*;
const TAG: &str = "[Serial Console]";

/// provide scheduling primitives
use embassy_sync::blocking_mutex::raw::NoopRawMutex;
use embassy_sync::rwlock::RwLock;

pub async fn run(
    global_state: &'static RwLock<NoopRawMutex, crate::State>,
    mut serial: impl Serial,
) {
    info!("{TAG} started. You can now send configuration commands");
    let mut command: heapless::String<80> = heapless::String::new();

    loop {
        let mut buffer = [0u8; 1];
        if let Ok(read) = serial.read_async(&mut buffer).await {
            if read > 0 {
                match buffer[0] {
                    b'\r' => {
                        // upon 'carriage return' submit the command
                        const NEWLINE: [u8; 1] = [b'\n'];
                        let _ = serial.write_async(&NEWLINE).await;
                        match handle_command(global_state, command.as_str()).await {
                            Ok(s) => {
                                if let Some(message) = s {
                                    let _ = serial.write_async(message.as_bytes()).await;
                                }
                            }
                            Err(e) => {
                                let _ = serial.write_async(e.as_bytes()).await;
                            }
                        }

                        // clear the command buffer
                        command.clear();

                        // send new prompt to the console
                        let _ = serial.write_async(b"enmesh> ").await;
                    }
                    b'\x08' => {
                        // upon backspace drop the last char
                        if command.pop().is_some() {
                            // clear the character from the serial console
                            const BACKSPACE_SEQUENCE: [u8; 3] = [b'\x08', b' ', b'\x08'];
                            let _ = serial.write_async(&BACKSPACE_SEQUENCE).await;
                        }
                    }
                    b'\x1B' => {
                        // upon 'escape' eat the escaped codes
                        warn!("{TAG} escape codes not supported");
                        let mut buffer: [u8; 5] = [0u8; _];
                        let _ = serial.read_async(&mut buffer).await;

                        // redisplay the command
                        let _ = serial.write_async(b"enmesh> ").await;
                        let _ = serial.write_async(command.as_bytes()).await;
                    }
                    _ => {
                        if command.push(buffer[0] as char).is_err() {
                            debug!("{TAG} command buffer overflow");
                        } else {
                            // echo the character back to the serial console
                            let _ = serial.write_async(&buffer).await;
                        }
                    }
                }
            }
        }
    }
}


async fn handle_command<'a>(
    _global_state: &'static RwLock<NoopRawMutex, crate::State>,
    command: &'a str,
) -> Result<Option<heapless::String<80>>, &'a str> {
    debug!("{TAG} handling command: '{command}'");

    if command.is_empty() {
        return Ok(None);
    }

    Err("not implemented")
}


pub trait Serial {
    #![allow(async_fn_in_trait)]

    type RxError;
    type TxError;

    async fn read_async(&mut self, buffer: &mut [u8]) -> Result<usize, Self::RxError>;

    async fn write_async(&mut self, buffer: &[u8]) -> Result<usize, Self::TxError>;
}
