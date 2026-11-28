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
| **Arduino / 8-bit AVR** | `avr-hal` (`no_std`) | Requires `avr-gcc` and `ravedude`. | Legacy 8-bit boards (Uno, Mega) with tiny RAM. |
| **ARM Cortex-M (STM32, nRF, RP2040/2350)** | `embassy-stm32`, `embassy-nrf`, `embassy-rp`, or vendor HALs | Standard `thumbv6m` / `thumbv7em` / `thumbv8m` targets via `rustup`. | Industrial controllers, wearables, connected sensors. |

## Concurrency and Runtime Selection

- **Embassy (`embassy-executor`)**: Async/await cooperative multitasking for 32-bit MCUs managing networking, USB, timers, and sensors without a traditional RTOS.
- **RTIC**: Real-Time Interrupt-driven Concurrency for hard real-time deadlines; maps tasks to hardware interrupt priorities with compile-time lock checking.
- **Synchronous loops**: On 8-bit AVR (few KB of RAM), use blocking `embedded-hal` traits and minimal ISRs—avoid async executors.
- **Decouple slow peripherals**: Isolate slow I2C/SPI transfers (e.g., displays) from fast input polling using a one-frame mailbox or signal from `embassy-sync`.

## Toolchain, Flashing, and Diagnostics

Pin the compiler channel and cross-compilation targets in `rust-toolchain.toml`:

```toml
[toolchain]
channel = "1.100.0"
components = ["rustfmt", "clippy"]
targets = ["thumbv7em-none-eabihf", "riscv32imc-unknown-none-elf"]
```

Configure the default target and flash runner in `.cargo/config.toml`:

```toml
[build]
target = "thumbv7em-none-eabihf"

[target.thumbv7em-none-eabihf]
runner = "probe-rs run --chip STM32F411RETx"
```

Standard tools:
- **`probe-rs`**: Flash, stream logs, and debug over SWD/JTAG on ARM Cortex-M and RISC-V.
- **`espflash`**: Flash and monitor ESP32 over serial or USB-JTAG.
- **`defmt`**: Compact binary log indices formatted on the host—saves flash and CPU cycles compared to `core::fmt`.

### Flash Layouts, Release Profiles, and Pin Docs

- Commit custom partition tables (e.g., `partitions.csv` on ESP32, passed via `espflash --partition-table partitions.csv`) separating application data from hidden device settings.
- Optimize release builds for size while keeping timing-critical crates fast:

```toml
[profile.release]
opt-level = "s"

# Radio/crypto stacks may require -O2/-O3 for real-time timing.
[profile.release.package.esp-radio]
opt-level = 3
```

- Document pin assignments (module label, voltage level 3.3V/5V, pull resistors, I2C addresses, minimum flash/PSRAM) in `WIRING.md` or `README.md`.

## Memory Safety and `no_std` Controls

- **Avoid dynamic allocation**: Stay `#![no_std]` without `alloc` where possible; use fixed-capacity collections from `heapless` for bounded memory use.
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
3. **Wokwi CI simulation**: Commit `diagram.json` and `wokwi.toml`; run `wokwi-cli` with YAML scenarios (`wait-serial`, `set-control`) in CI. Gate unemulated peripherals behind a feature flag (`--no-default-features --features sim`).
4. **Desktop simulator**: Compile the same `no_std` UI/app crates into a host window (e.g., Tauri or `eframe`) replacing only display, input, storage, and radio drivers.
5. **Target CI & HIL**: Run `cargo build --release --locked` for every target in CI and track flash/RAM usage. Use `defmt-test` + `probe-rs` for hardware-in-the-loop unit tests.
6. **Final hardware check**: Simulators miss real ADC noise, electrical bus timing, and brownouts—always validate init, timing, and thresholds on physical hardware before release.

## Release Artifacts and Compliance

- Build with `--locked` and record the exact compiler version, target triple, and linker script.
- Publish `.elf` symbols (for internal crash analysis), flashable `.bin`/`.hex` images, SHA-256 checksums, and an SBOM.
- For safety-critical IEC 61508 / ISO 26262 products, evaluate a qualified toolchain such as **Ferrocene**.
