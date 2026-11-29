Enmesh Firmware
================================================================================
The Enmesh Firmware crate is hardware agnostic - requiring a minimal BSP support
layer to support hardware platforms.

### Demonstration of Enmesh Firmware UX
The following UX demonstrations can be run on your PC.

#### Small Mono Display (128x64)
```sh
cargo run --example binarycolor_ux
```

#### Large Mono Display (250x122)
```sh
cargo run --example binarycolor_ux --features=example_ux-large
```
