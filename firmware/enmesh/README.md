Enmesh Firmware
================================================================================
The Enmesh Firmware crate is hardware agnostic - requiring a minimal BSP support
layer to support hardware platforms.

### Demonstration of Enmesh Firmware UX
The following UX demonstrations can be run on your PC.

#### Prerequisites
The demonstration draws the display in a desktop window using the SDL2
development library. Without this library, the build fails with
`unable to find library -lSDL2`.

##### Debian and Ubuntu:
```sh
sudo apt install libsdl2-dev
```
See the [simulator embedded-graphics simulator setup](https://github.com/embedded-graphics/simulator#setup) for other platforms.

#### Small Mono Display (128x64)
```sh
cargo run --example binarycolor_ux
```

#### Large Mono Display (250x122)
```sh
cargo run --example binarycolor_ux --features=example_ux-large
```
