---
name: rust-embedded
description: Production embedded Rust firmware development for ESP32, ARM Cortex-M (STM32/nRF/RP2040/RP2350), and AVR using embedded-hal 1.0, Embassy, RTIC, probe-rs, espflash, and defmt. Use when selecting HALs or concurrency runtimes, configuring no_std memory safety (heapless, flip-link, panic handlers), setting up flash partitions and release profiles, securing OTA updates, or testing firmware on host, Wokwi, and hardware-in-the-loop.
license: MIT
metadata:
  author: kerryhatcher
  repository: https://github.com/kerryhatcher/rusty-dev
---

# Rust Embedded Applications

Build reliable, memory-safe, testable firmware for resource-constrained microcontrollers. Pair with `rust-dev` for general Cargo, lint, MSRV, and supply-chain standards.

## Hardware Families and HAL Selection

Target **`embedded-hal` >= 1.0** so drivers remain portable across microcontrollers:

| Target family | Primary HAL | Toolchain notes | Best fit |
|---------------|-------------|-----------------|----------|
| **ESP32 (RISC-V / Xtensa)** | `esp-hal` (`no_std`) | Standard `rustup` for RISC-V; `espup` for Xtensa. | Bare-metal firmware, low power, Embassy async workloads. |
| **ESP32 (`std` on ESP-IDF)** | `esp-idf-svc` | Builds on Espressif ESP-IDF & FreeRTOS. | Full ESP-IDF Wi-Fi, Bluetooth, or OTA stacks. |
| **Arduino / 8-bit AVR** | `avr-hal` (`no_std`) | Tier 3 `avr-none` target: **nightly** with `rust-src` and `build-std`, plus `avr-gcc` and `avrdude`. | Legacy 8-bit boards (Uno, Mega) with tiny RAM. |
| **ARM Cortex-M (STM32, nRF, RP2040/2350)** | `embassy-stm32`, `embassy-nrf`, `embassy-rp`, or vendor HALs | Select the triple from the core and FPU, and add it with `rustup`: `thumbv6m-none-eabi` (Cortex-M0/M0+, such as RP2040 or STM32F0), `thumbv7em-none-eabi` (Cortex-M4/M7 without an FPU, such as nRF52810), `thumbv7em-none-eabihf` (Cortex-M4F/M7F with an FPU, such as STM32F4 or nRF52840), `thumbv8m.main-none-eabihf` (Cortex-M33 with an FPU, such as RP2350). | Industrial controllers, wearables, connected sensors. |

No single triple covers the Cortex-M parts. The `eabihf` triples pass `f32`/`f64` in floating-point registers and need a hardware FPU; the `eabi` triples use the soft-float ABI. A part number does not decide it: STM32F0 is Cortex-M0, and nRF52810 is a Cortex-M4 without an FPU although other nRF52 parts have one. Check the datasheet core and FPU.

### ESP32 target triples

| Chips | Target triple |
|-------|---------------|
| ESP32, ESP32-S2, ESP32-S3 | `xtensa-esp32-none-elf`, `xtensa-esp32s2-none-elf`, `xtensa-esp32s3-none-elf` |
| ESP32-C2, ESP32-C3 | `riscv32imc-unknown-none-elf` |
| ESP32-C5, ESP32-C6, ESP32-C61, ESP32-H2 | `riscv32imac-unknown-none-elf` |
| ESP32-H4, ESP32-P4 | `riscv32imafc-unknown-none-elf` |

`riscv32imc-unknown-none-elf` is correct **only** for ESP32-C2 and ESP32-C3; C5, C6, C61 and H2 are RV32IMAC, and H4 and P4 are RV32IMAFC. RP2350 Cortex-M33 cores use `thumbv8m.main-none-eabihf`; each core can be swapped at run time for a RISC-V Hazard3 core (`riscv32imac-unknown-none-elf`).

## Concurrency and Runtime Selection

- **Embassy (`embassy-executor`)**: Async/await cooperative multitasking for 32-bit MCUs managing networking, USB, timers, and sensors without a traditional RTOS.
- **RTIC**: Real-Time Interrupt-driven Concurrency for hard real-time deadlines; maps tasks to hardware interrupt priorities with compile-time lock checking.
- **Synchronous loops**: On 8-bit AVR (few KB of RAM), use blocking `embedded-hal` traits and minimal ISRs—avoid async executors.
- **Decouple slow peripherals**: Isolate slow I2C/SPI transfers (e.g., displays) from fast input polling using a one-frame mailbox or signal from `embassy-sync`.

### Incremental firmware migration

Start with a narrowly scoped, testable component. Preserve the existing ABI
with a thin wrapper and check allocator behavior, panic handling, and the
`no_std` feature graph on the real target. If device and host builds share
business logic, keep platform I/O in adapters and verify both builds.

[Google firmware case study](https://security.googleblog.com/2024/09/deploying-rust-in-existing-firmware.html) ·
[Samsung SmartThings Rule Engine](https://developer.samsung.com/smartthings/blog/en/2021/10/21/accelerating-home-automation-at-smartthings-with-rule-engine)

## Toolchain, Flashing, and Diagnostics

Pin the compiler channel and cross-compilation targets in `rust-toolchain.toml`:

```toml
[toolchain]
channel = "1.100.1"
components = ["rustfmt", "clippy"]
targets = [
  "thumbv7em-none-eabihf",       # Cortex-M4F or M7F with an FPU only
  "riscv32imc-unknown-none-elf", # ESP32-C2 and ESP32-C3 only
]
```

Configure the default target and flash runner in `.cargo/config.toml`:

```toml
[build]
target = "thumbv7em-none-eabihf"

[target.thumbv7em-none-eabihf]
runner = "probe-rs run --chip STM32F411RETx"
```

**AVR needs a nightly toolchain in its own workspace**: `avr-none` is a [Tier 3 target](https://doc.rust-lang.org/rustc/platform-support/avr-none.html), so no prebuilt `core` exists. Install `rust-src`, select the MCU, and build `core` from source (`build-std` is nightly-only):

```toml
# .cargo/config.toml
[build]
target = "avr-none"
rustflags = ["-C", "target-cpu=atmega328p"]

[unstable]
build-std = ["core"]
```

- Build with `--release` (`target/avr-none/release/<name>.elf`); debug builds can run out of flash and RAM space on 8-bit parts.
- `avr-gcc` supplies libgcc intrinsics such as 32-bit multiply; install `avrdude` and [`ravedude`](https://github.com/Rahix/avr-hal/tree/main/ravedude) to flash.
- `avr-hal` and `avr-hal-template` pin their own nightly in `rust-toolchain.toml`, which conflicts with a workspace-wide stable pin. Keep AVR firmware in a separate workspace.

Standard tools:
- **`probe-rs`**: Flash, stream logs, and debug over SWD/JTAG on ARM Cortex-M, RISC-V, and Xtensa.
- **`espflash`**: Flash and monitor ESP32 over serial or USB-JTAG.
- **`defmt`**: Compact binary log indices formatted on the host—saves flash and CPU cycles compared to `core::fmt`.

### Flash Layouts, Release Profiles, and Pin Docs

- Commit custom partition tables (e.g., `partitions.csv` on ESP32, passed via `espflash --partition-table partitions.csv`) separating application data from hidden device settings.
- Optimize release builds for size while keeping timing-critical crates fast. `esp-radio` states its radio blobs need `opt-level` 2 or 3 in **every** profile: below that, Wi-Fi can fail to connect and BLE can fail to advertise, so the release override alone leaves `cargo run` and on-target debug sessions with a dead radio. Cargo reads `[profile.*]` only from the workspace root manifest and ignores it in member crates, so place all three sections below in the root `Cargo.toml`, not in a firmware member's manifest:

```toml
[profile.release]
opt-level = "s"

# Radio/crypto stacks may require -O2/-O3 for real-time timing.
[profile.release.package.esp-radio]
opt-level = 3

# Radio blobs need -O2 or higher in debug builds as well.
[profile.dev.package.esp-radio]
opt-level = 3
```

- Document pin assignments (module label, voltage level 3.3V/5V, pull resistors, I2C addresses, minimum flash/PSRAM) in `WIRING.md` or `README.md`.

## Memory Safety and `no_std` Controls

- **Avoid dynamic allocation**: Stay `#![no_std]` without `alloc` where possible; use fixed-capacity collections from `heapless` for bounded memory use.
- **Size the radio heap**: `esp-radio` requires a global heap from `esp-alloc`, so the no-`alloc` rule does not apply to Wi-Fi/BLE/IEEE 802.15.4 firmware. Buffers are allocated at runtime and peak use grows with Wi-Fi transmit bursts and BLE traffic. Wi-Fi data buffers must live in internal memory, so PSRAM does not lower the internal-memory peak. Measure the peak with `esp-alloc`'s `internal-heap-stats` feature and reserve headroom; a failed BLE allocation panics with `out of memory`.
- **Stack overflow protection**: On ARM Cortex-M, use **`flip-link`** so the stack sits at the start of RAM and overflows trigger a hardware fault instead of silently corrupting statics.
- **Panic handlers**: Use `panic-probe` during development for `probe-rs` backtraces. In production, record fault metadata and reset (or trigger a hardware watchdog) into a safe state.
- **Isolate `unsafe` register access**: Prefer HAL drivers over direct PAC calls. Confine unavoidable `unsafe` blocks to small reviewed modules with `// SAFETY:` comments.

## Security and Firmware Updates

- Enable **Secure Boot** and **Flash Encryption** before manufacturing to reject unsigned firmware and protect keys in flash.
- **Sign OTA updates** with an offline key, verify signatures on-device before activation, and use an **A/B partition scheme** with automatic rollback on boot failure.
- **Lock debug ports** (JTAG/SWD read-out protection) on production units to prevent flash/key dumping.
- Seed crypto and TLS from the MCU's **hardware TRNG**.

## Testing and Simulation

Separate hardware-independent logic from board init so most tests run on standard CI runners:

1. **Host unit tests in an embedded workspace**: Place protocol parsers, state machines, and `embedded-hal` drivers in separate crates under `crates/`. Run them on the host target while excluding the firmware binary:
   ```bash
   cargo nextest run --locked --workspace --exclude my-firmware --target x86_64-unknown-linux-gnu
   ```
   For host-only integration tests (e.g., storage images), give that test package its own `.cargo/config.toml` setting the host target. Because Cargo ignores a member package's `.cargo/config.toml` when invoked from the workspace root, run those tests from that package's directory or pass `-p <test-package> --target <host-triple>` from the root.
2. **Mock peripherals**: Use `embedded-hal-mock` to test I2C, SPI, and GPIO transactions without hardware.
3. **Wokwi CI simulation**: Commit `diagram.json` and `wokwi.toml`; run `wokwi-cli` with YAML scenarios (`wait-serial`, `set-control`) in CI. `wokwi-cli` reads its API token from the `WOKWI_CLI_TOKEN` environment variable, so store the token as a CI secret and map it into that variable. Gate unemulated peripherals behind a feature flag (`--no-default-features --features sim`).
4. **Desktop simulator**: Compile the same `no_std` UI/app crates into a host window (e.g., Tauri or `eframe`) replacing only display, input, storage, and radio drivers.
5. **Target CI & HIL**: Run `cargo build --release --locked` for every target in CI and track flash/RAM usage. For hardware-in-the-loop tests use [`embedded-test`](https://github.com/probe-rs/embedded-test) 0.7.x with `probe-rs run`: it reads the test list from the ELF, flashes once, and resets the device between cases on Arm, RISC-V, and Xtensa. Set `harness = false` and add the `-Tembedded-test.x` link argument: Cargo applies a `build.rs` `cargo::rustc-link-arg` to every build, and the script and its link-search path come from `embedded-test-linker-script`, a regular dependency of `embedded-test`, so if `embedded-test` stays in `[dev-dependencies]` also add `embedded-test-linker-script = "0.1"` to `[dependencies]`, or the firmware build fails with `cannot find linker script embedded-test.x`. Xtensa builds also need `embedded-test`'s `xtensa-semihosting` feature, which is off by default: it enables the `semihosting` crate's `openocd-semihosting` feature, the interface `probe-rs` speaks on Xtensa, and without it the crate fails to compile with "you have to select implementation". Enable it for Xtensa targets only, because `semihosting` rejects `openocd-semihosting` on other architectures with a compile error. Avoid `defmt-test`: it moved into the `defmt` repository and the standalone repo is archived.
6. **Final hardware check**: Simulators miss real ADC noise, electrical bus timing, and brownouts—always validate init, timing, and thresholds on physical hardware before release.

## Release Artifacts and Compliance

- Build with `--locked` and record the exact compiler version, target triple, and linker script.
- Publish `.elf` symbols (for internal crash analysis), flashable `.bin`/`.hex` images, SHA-256 checksums, and an SBOM.
- For safety-critical IEC 61508 / ISO 26262 products, evaluate a qualified toolchain such as **Ferrocene**. See [safety-critical.md](https://github.com/kerryhatcher/rusty-dev/blob/main/safety-critical.md) for coding guidelines (MISRA C:2025 Addendum 6, MISRust), vendor qualification claims to check, and verification tools.
