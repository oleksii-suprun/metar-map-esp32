# metar-map-esp32

## ESP-IDF dependency pins

`esp-idf-hal` and `esp-idf-sys` are pinned to Git commit [`c7f26262`][rmt-fix] through `[patch.crates-io]` in
`Cargo.toml`. This includes the upstream RMT encoder fix ([PR #600](https://github.com/esp-rs/esp-idf/pull/600)), which
is missing from the published HAL 0.47.0 release: valid combined encoder flags can trigger a panic inside an interrupt
and reboot the device when driving WS2812 LEDs. The fix lets us use the modern RMT API with ESP-IDF 6.1; `esp-idf-sys`
is pinned alongside the HAL because the upstream workspace uses a path dependency between them. Pinning the exact commit
keeps builds reproducible. Remove these patches once a compatible published HAL release includes the fix, then update
the lockfile and verify both LED outputs on hardware.

## Upgrading ESP-IDF

After changing `ESP_IDF_VERSION` in `.cargo/config.toml`, CMake may still have the previous SDK's bootloader
path cached. If CMake reports that the bootloader's `CMakeLists.txt` does not match the source used to generate
the cache, clear the `esp-idf-sys` release artifacts for the ESP32-C6 and rebuild.

```sh
cargo clean --release --target riscv32imac-esp-espidf -p esp-idf-sys
cargo build --release --locked
```

This leaves debug builds untouched. If a debug build encounters the same error, omit `--release` from both commands.

## Rust toolchain requirements

The `riscv32imac-esp-espidf` target requires building the Rust standard library from source with `build-std = ["std",
"panic_abort"]` in `.cargo/config.toml`. This Cargo feature requires nightly, and the `rust-src` component supplies the
standard library sources. We pin `nightly-2026-10-19` in `rust-toolchain.toml` because it successfully builds this
firmware. Starting with `nightly-2026-10-20`, the standard library's update to `libc` 0.2.191 introduced incompatible
ESP-IDF timestamp fields; testing `nightly-2026-11-14` still failed with missing `st_atime`, `st_mtime`, and `st_ctime`
fields. The fixed date prevents automatic toolchain changes from breaking builds. Before updating it, verify a release
build and the firmware on hardware, and update the CI toolchain pin to match.

[rmt-fix]: https://github.com/esp-rs/esp-idf/commit/c7f262620808e25129f3cb07d9914e5e2188a12e
