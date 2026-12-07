Enmesh firmware for Heltec ESP32 platforms
================================================================================

### Prerequisites
* Espressif Rust (esp-rs) - see [Espressif Rust](https://github.com/esp-rs/awesome-esp-rust) documentation.
    * [Toolchain Installation](https://docs.espressif.com/projects/rust/book/getting-started/tooling/index.html) - required to build
    * [ESP-FLASH](https://docs.espressif.com/projects/rust/book/getting-started/tooling/espflash.html) - required to flash (i.e. cargo run)

### Flash the device
```sh
cargo run --release --features="<platform name>"
```
Where *platform name* is one of the **features** of [Cargo.toml](Cargo.toml).