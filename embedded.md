# Embedded Applications

Embedded Rust firmware operates on resource-constrained microcontrollers without
a host operating system. Select the hardware abstraction layer (HAL),
concurrency model, memory safeguards, hardware security controls, and test
strategy before you ship firmware to devices.

## Hardware families and HAL selection

Target [`embedded-hal`](https://docs.rs/embedded-hal) version 1.0 or later so
sensor and bus drivers stay portable across microcontrollers.

| Target family | Primary HAL | Toolchain notes | Best fit |
|---------------|-------------|-----------------|----------|
| ESP32 (RISC-V and Xtensa) | [`esp-hal`](https://docs.rs/esp-hal) (`no_std`) | RISC-V uses standard `rustup` targets. Xtensa uses `espup`. | Bare-metal firmware, low power, and Embassy async workloads |
| ESP32 (`std` on ESP-IDF) | [`esp-idf-svc`](https://docs.rs/esp-idf-svc) | Builds on Espressif ESP-IDF and FreeRTOS | Projects that need full ESP-IDF Wi-Fi, Bluetooth, or OTA stacks |
| Arduino and 8-bit AVR | [`avr-hal`](https://github.com/Rahix/avr-hal) (`no_std`) | Tier 3 `avr-none` target: nightly toolchain with `rust-src` and `build-std`, plus `avr-gcc` and `avrdude`. See [AVR firmware needs a nightly toolchain](#avr-firmware-needs-a-nightly-toolchain). | Legacy 8-bit boards such as Arduino Uno and Mega with small RAM |
| ARM Cortex-M (STM32, nRF, RP2040, RP2350) | `embassy-stm32`, `embassy-nrf`, `embassy-rp`, or vendor HALs | `rustup` targets selected by core and FPU: `thumbv6m-none-eabi` (Cortex-M0/M0+), `thumbv7em-none-eabi` (Cortex-M4/M7 without an FPU), `thumbv7em-none-eabihf` (Cortex-M4F/M7F with an FPU), `thumbv8m.main-none-eabihf` (Cortex-M33 with an FPU). See [Cortex-M target triples](#cortex-m-target-triples). | Industrial controllers, wearables, and connected sensors |

### ESP32 target triples

The ESP32 family needs one target triple per chip, not one per family:

| Chips | Target triple |
|-------|---------------|
| ESP32, ESP32-S2, ESP32-S3 | `xtensa-esp32-none-elf`, `xtensa-esp32s2-none-elf`, `xtensa-esp32s3-none-elf` |
| ESP32-C2, ESP32-C3 | `riscv32imc-unknown-none-elf` |
| ESP32-C5, ESP32-C6, ESP32-C61, ESP32-H2 | `riscv32imac-unknown-none-elf` |
| ESP32-H4, ESP32-P4 | `riscv32imafc-unknown-none-elf` |

`riscv32imc-unknown-none-elf` covers only ESP32-C2 and ESP32-C3. ESP32-C5,
ESP32-C6, ESP32-C61, and ESP32-H2 are RV32IMAC parts, and ESP32-H4 and
ESP32-P4 are RV32IMAFC parts, so add the matching triple to the `targets` list
in `rust-toolchain.toml` before you build for them.

### Cortex-M target triples

No single triple covers the Cortex-M parts, so pick it from the core and its
FPU. The `eabihf` triples pass `f32` and `f64` in floating-point registers and
therefore need a hardware FPU, while the `eabi` triples use the soft-float ABI.

| Core | Target triple | Representative parts |
|------|---------------|----------------------|
| Cortex-M0, M0+, M1 | `thumbv6m-none-eabi` | RP2040, STM32F0 |
| Cortex-M4 or M7 without an FPU | `thumbv7em-none-eabi` | nRF52810 |
| Cortex-M4F or M7F with an FPU | `thumbv7em-none-eabihf` | STM32F4, nRF52840 |
| Cortex-M33 with an FPU | `thumbv8m.main-none-eabihf` | RP2350, nRF9160 |

A part number alone does not determine the triple: STM32F0 is Cortex-M0, and
nRF52810 is a Cortex-M4 without an FPU even though other nRF52 parts have one.
Check the datasheet core and FPU before you add a target to
`rust-toolchain.toml`.

The RP2350 has two Arm Cortex-M33 cores, so build for
`thumbv8m.main-none-eabihf`. Each core can be swapped at run time for a RISC-V
Hazard3 core; that mode needs `riscv32imac-unknown-none-elf`.

## Concurrency and runtime selection

Select the concurrency model that matches your hardware limits and timing
requirements.

- **[Embassy](https://embassy.dev/)**: Use `embassy-executor` for async/await
  cooperative multitasking on 32-bit microcontrollers. It fits connected devices
  that manage networking, USB, timers, and sensors without a traditional RTOS.
- **[RTIC](https://rtic.rs/)**: Use Real-Time Interrupt-driven Concurrency for
  hard real-time systems with strict deadlines. RTIC maps tasks directly to
  hardware interrupt priorities and checks resource locks at compile time.
- **Synchronous loops**: On 8-bit AVR boards with a few kilobytes of RAM, use
  blocking `embedded-hal` traits and small interrupt handlers. Avoid async
  executors on 8-bit targets.

Decouple slow peripheral transfers (such as I2C or SPI display writes) from fast
input polling. Use a one-frame mailbox or signal from `embassy-sync` so a slow
bus transfer does not stall input sampling.

## Toolchain, flashing, and diagnostics

Pin the compiler channel and cross-compilation targets in
[`rust-toolchain.toml`](scaffolding.md#toolchain-pinning-rust-toolchaintoml).

```toml
# rust-toolchain.toml
[toolchain]
channel = "1.100.1"
components = ["rustfmt", "clippy"]
targets = [
  "thumbv7em-none-eabihf",       # Cortex-M4F or M7F with an FPU only
  "riscv32imc-unknown-none-elf", # ESP32-C2 and ESP32-C3 only
]
```

Configure the default target and flash runner in `.cargo/config.toml`.

```toml
# .cargo/config.toml
[build]
target = "thumbv7em-none-eabihf"

[target.thumbv7em-none-eabihf]
runner = "probe-rs run --chip STM32F411RETx"
```

### AVR firmware needs a nightly toolchain

`avr-none` is a
[Tier 3 target](https://doc.rust-lang.org/rustc/platform-support/avr-none.html),
so `rustup` ships no prebuilt `core` for it. Build the core crate from source
with `build-std`, which is a nightly-only Cargo feature, and install the
`rust-src` component. Select the MCU with `-C target-cpu`:

```toml
# .cargo/config.toml
[build]
target = "avr-none"
rustflags = ["-C", "target-cpu=atmega328p"]

[unstable]
build-std = ["core"]
```

- Build with `--release` to get `target/avr-none/release/<name>.elf`. The
  [rustc book](https://doc.rust-lang.org/rustc/platform-support/avr-none.html)
  recommends release builds because debug builds run out of flash and RAM space
  on 8-bit parts.
- Install `avr-gcc`, because a few intrinsics (32-bit multiplication, for
  example) come from libgcc. Install `avrdude` and
  [`ravedude`](https://github.com/Rahix/avr-hal/tree/main/ravedude) to flash the
  board.
- [`avr-hal`](https://github.com/Rahix/avr-hal) and
  [`avr-hal-template`](https://github.com/Rahix/avr-hal-template) pin their own
  nightly compiler in `rust-toolchain.toml`. A nightly pin conflicts with the
  stable pin that the rest of the workspace uses, so keep AVR firmware in its
  own workspace instead of as a member of a stable workspace.

### Diagnostic tools

- **[`probe-rs`](https://probe.rs/)**: Flash firmware, stream logs, and debug
  over SWD or JTAG on ARM Cortex-M, RISC-V, and Xtensa targets.
- **[`espflash`](https://github.com/esp-rs/espflash)**: Flash and monitor ESP32
  devices over serial or USB-JTAG.
- **[`defmt`](https://defmt.ferrous-systems.com/)**: Send compact binary log
  indices from the microcontroller and format strings on the host. This saves
  flash memory and CPU cycles compared to `core::fmt`.

### Flash layouts and release profiles

- Commit custom flash partition tables (for example, `partitions.csv` on ESP32)
  and pass `--partition-table partitions.csv` to `espflash`. Keep application
  data and hidden device settings in separate partitions.
- Set `opt-level = "s"` or `opt-level = "z"` in `[profile.release]` to reduce
  flash usage. Override `opt-level = 3` for timing-critical radio or
  cryptography crates that require high speed.
- Document pin assignments by module label, voltage levels (for example, 3.3 V
  or 5 V), pull resistors, I2C addresses, and minimum flash or PSRAM sizes in
  `WIRING.md` or `README.md`.

Cargo recognizes `[profile.*]` sections only in the workspace root manifest and
ignores them in member crates, so put this block in the root `Cargo.toml`, not
in the firmware member's manifest.

```toml
[profile.release]
opt-level = "s"

# Radio stacks can require -O2 or higher for real-time timing.
[profile.release.package.esp-radio]
opt-level = 3

# The radio blobs need -O2 or higher in debug builds as well.
[profile.dev.package.esp-radio]
opt-level = 3
```

`esp-radio` states that its radio blobs need `opt-level` 2 or 3 in every
profile. Below that level, Wi-Fi can fail to connect and BLE can fail to
advertise. Set the debug override as well as the release override; the release
override alone leaves debug runs and on-target debug sessions without a working
radio.

## Memory safety and `no_std` controls

Bare-metal firmware has no virtual memory manager. Prevent memory exhaustion and
silent corruption at compile time and link time.

- **Avoid dynamic allocation**: Keep firmware in `#![no_std]` without `alloc`
  where possible. Use fixed-capacity collections from
  [`heapless`](https://docs.rs/heapless) so memory use stays bounded and
  predictable.
- **Size the radio heap**: `esp-radio` needs a global heap from
  [`esp-alloc`](https://docs.rs/esp-alloc), so the no-`alloc` rule does not hold
  for firmware that uses Wi-Fi, BLE, or IEEE 802.15.4. The driver allocates most
  of its buffers at runtime, and peak use grows during a Wi-Fi transmit burst or
  a burst of BLE traffic. Wi-Fi data buffers must stay in internal memory, so
  adding PSRAM to the heap does not lower the internal-memory peak. Measure the
  peak with the `internal-heap-stats` feature of `esp-alloc`, then reserve
  headroom above it. When an allocation fails, BLE panics with an `out of memory`
  message that reports the free internal heap.
- **Detect stack overflows**: On ARM Cortex-M targets, use
  [`flip-link`](https://github.com/knurling-rs/flip-link) as the linker wrapper.
  `flip-link` puts the stack at the start of RAM so a stack overflow triggers
  a hardware fault instead of silent corruption of static variables.
- **Select a production panic handler**: Use `panic-probe` during development so
  `probe-rs` prints a backtrace. In production firmware, use a handler that
  records fault metadata and resets the device (or triggers a hardware watchdog)
  into a safe state.
- **Isolate `unsafe` register access**: Prefer HAL drivers over direct
  peripheral access crate (PAC) calls. Keep unavoidable `unsafe` blocks in small
  reviewed modules with `// SAFETY:` comments. Refer to
  [Restrict `unsafe` code](scaffolding.md#restrict-unsafe-code).

For a firmware migration, choose a component with a narrow interface and a
testable contract. Keep a thin wrapper for the existing ABI and verify the
allocator, panic behavior, and `no_std` feature graph on the real target.
Where the same logic runs on an embedded device and a host service, keep
platform I/O in adapters and test the common behavior on both builds.

[Google's incremental firmware migration](https://security.googleblog.com/2024/09/deploying-rust-in-existing-firmware.html) ·
[Samsung SmartThings Rule Engine](https://developer.samsung.com/smartthings/blog/en/2021/10/21/accelerating-home-automation-at-smartthings-with-rule-engine)

## Security and firmware updates

Connected microcontrollers are exposed to both network and physical attackers.

- **Enable hardware protections**: Configure Secure Boot and Flash Encryption
  before manufacturing so devices reject unsigned firmware and protect stored
  keys.
- **Sign over-the-air (OTA) updates**: Sign every firmware image with an offline
  key. Check the cryptographic signature on the device before activation, and
  keep an A/B partition scheme for automatic rollback if boot fails.
- **Disable debug ports in production**: Lock JTAG and SWD read-out protection
  on production units so an attacker cannot dump firmware or credentials from
  flash memory.
- **Use hardware entropy**: Seed cryptographic operations and TLS sessions from
  the microcontroller hardware random number generator (TRNG).

Refer to [Secure development lifecycle](secure-development.md) for threat models
and security controls.

## Testing and simulation

Separate hardware-independent logic from board-specific initialization so most
tests operate on standard CI runners. Refer to [Testing strategy](testing.md).

### Host tests in an embedded workspace

When the root `.cargo/config.toml` sets an embedded build target, `cargo test`
targets the microcontroller by default. Use these patterns to check `no_std`
logic on the host:

1. Put protocol parsers, state machines, and `embedded-hal` device drivers in
   separate workspace crates under `crates/`. Start host tests with an explicit
   host target and exclude the firmware package:

```bash
cargo nextest run --locked --workspace --exclude my-firmware --target x86_64-unknown-linux-gnu
```

2. For host-only integration tests (such as filesystem or storage image tests),
   create a separate Cargo package with its own `.cargo/config.toml` that sets
   the host target. Because Cargo ignores a member package's `.cargo/config.toml`
   when invoked from the workspace root, start those tests from that package's
   directory (`cargo nextest run --locked`) or select the package explicitly with
   an explicit host target from the workspace root
   (`cargo nextest run --locked -p <test-package> --target x86_64-unknown-linux-gnu`).
3. Use [`embedded-hal-mock`](https://docs.rs/embedded-hal-mock) to simulate I2C,
   SPI, and GPIO transactions without physical boards.

### Hardware and desktop simulation

Combine firmware simulation with host desktop simulators to detect regressions
before you flash hardware.

- **Wokwi CI simulation**: Define the board circuit in `diagram.json` and
  `wokwi.toml`. Use [`wokwi-cli`](https://docs.wokwi.com/wokwi-ci/cli-installation)
  with YAML test scenarios (`wait-serial` and `set-control`) to automate smoke
  checks in CI. `wokwi-cli` reads its API token from the `WOKWI_CLI_TOKEN`
  environment variable, so store the token as a repository secret and map it
  into that variable on the job step. Use a Cargo feature flag (for example,
  `--no-default-features --features sim`) for peripherals that the simulator
  cannot emulate.
- **Desktop simulator**: Compile the same `no_std` UI and application crates
  into a host desktop window (for example, with Tauri or `eframe`) that replaces
  only display, input, storage, and radio drivers. Optional localhost-only
  control endpoints let automated scripts or coding agents send inputs and
  capture screen frames.
- **Final hardware check**: Simulators do not model real ADC noise, display
  electrical timing, or brownout behavior. Always check initialization, timing,
  and thresholds on physical hardware before a release.

### Target builds and hardware-in-the-loop (HIL)

- Add a CI job that compiles the firmware crate for every embedded target with
  `cargo build --release --locked` and tracks flash and RAM usage.
- For hardware-in-the-loop (HIL) checks, use
  [`embedded-test`](https://github.com/probe-rs/embedded-test) 0.7.x with
  `probe-rs run`. The harness reads the test list from the ELF file, flashes the
  tests in one go, and resets the device between test cases. It supports Arm,
  RISC-V, and Xtensa targets, and `esp-hal` uses it for its own HIL suite. Set
  `harness = false` on the test target and add the `-Tembedded-test.x` link
  argument that the harness documentation gives.

  The harness README puts that argument in `build.rs` as
  `println!("cargo::rustc-link-arg=-Tembedded-test.x")`, and Cargo applies such
  an argument to every build of the crate, test builds and firmware builds
  alike. The script file and its link search path come from
  [`embedded-test-linker-script`](https://crates.io/crates/embedded-test-linker-script),
  a regular dependency of `embedded-test`. If `embedded-test` itself sits in
  `[dev-dependencies]`, Cargo does not build it for a normal build, so add
  `embedded-test-linker-script = "0.1"` to `[dependencies]` as well; otherwise
  `cargo build --release` stops at the linker with
  `cannot find linker script embedded-test.x`. Keeping `embedded-test` in
  `[dependencies]` instead needs no extra crate.
- Xtensa test builds also need the `xtensa-semihosting` feature of
  `embedded-test`, which is not enabled by default. It turns on the
  `openocd-semihosting` feature of the `semihosting` crate, the interface that
  `probe-rs` speaks on Xtensa; without it the crate stops with a compile error
  that asks you to select a semihosting interface. Enable the feature for
  Xtensa targets only, because `semihosting` rejects `openocd-semihosting` on
  other architectures with a compile error.

  ```toml
  # Cargo.toml of the Xtensa firmware crate only.
  [dependencies]
  # Keeps the linker script reachable from every build; see the bullet above.
  embedded-test-linker-script = "0.1"

  [dev-dependencies]
  embedded-test = { version = "0.7", features = ["xtensa-semihosting"] }
  ```

- `defmt-test` is no longer the recommended harness. It moved into the
  [`defmt`](https://github.com/knurling-rs/defmt) repository, and the standalone
  [`knurling-rs/defmt-test`](https://github.com/knurling-rs/defmt-test)
  repository is archived.

## Release artifacts and compliance

- Build firmware with `--locked` and record the exact compiler version, target
  triple, and linker script for each release.
- Publish the `.elf` symbols (for internal crash analysis), flashable `.bin` or
  `.hex` images, SHA-256 checksums, and a software bill of materials (SBOM).
  Refer to [Release automation](releases.md).
- For safety-critical industrial, automotive, or medical products (for example,
  IEC 61508 or ISO 26262), evaluate a qualified Rust compiler toolchain such as
  [Ferrocene](https://ferrocene.dev/). Refer to
  [Safety-critical Rust](safety-critical.md).

## Operating-system and POSIX references

Some Rust firmware runs on a small operating system or targets a POSIX
interface. These references were checked against their own pages. Standards
that could not be read are not listed here. Refer to
[issue #42](https://github.com/kerryhatcher/rusty-dev/issues/42).

- **POSIX.1-2024.** "POSIX.1-2024 is simultaneously IEEE Std 1003.1-2024 and
  The Open Group Standard Base Specifications, Issue 8." Read it at
  [The Open Group](https://pubs.opengroup.org/onlinepubs/9799919799/). Use the
  Issue 8 text when you state which interfaces your Rust code needs. ISO
  publishes the same edition as ISO/IEC/IEEE 9945:2026 (2026-03-18). The
  earlier ISO/IEC/IEEE 9945:2009 (Issue 7) is withdrawn.
- **POSIX realtime profiles.** IEEE 1003.13-2003 defines the realtime and
  embedded profiles (PSE51 to PSE54). The Open Group lists certification
  for the PSE52 and PSE54 profiles. Get the standard from IEEE.
- **VSX-PCTS2016.** The Open Group's POSIX conformance test suite lists
  1003.1-2016 System Interfaces as its product standard. Another Open Group
  page for the suite names the 2017 edition, so confirm the edition before
  you cite it. It is free for organizations that submit a
  product for certification. The Open Group also gives open source projects a
  twelve-month free licence. Refer to
  [VSX-PCTS2016](https://www.opengroup.org/testing/testsuites/vsxpcts2016.htm).
- **UNIX trademark.** The Open Group states that only systems that are fully
  compliant and certified to the Single UNIX Specification may use the UNIX
  trademark. Test against POSIX without claiming the brand. Refer to
  [UNIX certification](https://www.opengroup.org/certifications/unix) for the
  terms.
- **Linux testing.** The [Linux Test Project](https://github.com/linux-test-project/ltp)
  (LTP) is a joint project that SGI, OSDL, and Bull started. LTP includes the
  [Open POSIX Test Suite](https://github.com/linux-test-project/ltp/tree/master/testcases/open_posix_testsuite).
  It can pre-test an implementation, but it is not the certification suite.
- **AUTOSAR Adaptive Platform.** AUTOSAR states that the platform runs on a
  POSIX-based operating system and recommends the PSE51 profile for
  safety-relevant, real-time embedded systems. Refer to the
  [AUTOSAR Adaptive Platform](https://www.autosar.org/standards/adaptive-platform).
- **ARINC 653.** SAE lists "Avionics Application Software Standard Interface,
  Part 1, Required Services" (ARINC 653P1-6, published December 16, 2024,
  status Current) on
  [SAE Mobilus](https://saemobilus.sae.org/standards/arinc653p1-6-653p1-6-avionics-application-software-standard-interface-part-1-required-services).
  The ARINC 653 family defines the application interface for partitioned
  avionics operating systems. The other parts and their current revisions are
  not checked here. Get the documents from SAE.
- **Filesystem and configuration conventions.** The Filesystem Hierarchy
  Standard 3.0 (PDF publication date March 19, 2015; the Linux Foundation index
  page says June 3, 2015) is at
  [refspecs.linuxfoundation.org](https://refspecs.linuxfoundation.org/fhs.shtml).
  The [XDG Base Directory Specification](https://specifications.freedesktop.org/basedir-spec/latest/)
  is at version 0.8 (8 May 2021). Check both when your system targets Linux
  userland.
- **FACE.** The [FACE Technical Standard](https://www.opengroup.org/face) is
  The Open Group's Future Airborne Capability Environment standard.
- **Boot requirements.** Arm's
  [EBBR](https://github.com/ARM-software/ebbr) specification defines boot
  requirements for embedded systems.
- **Related projects.** [Eclipse S-CORE](https://github.com/eclipse-score) is
  an open-source core stack for software-defined vehicles and includes a safe
  async runtime for Rust. [seL4 Microkit](https://github.com/seL4/microkit)
  lets system designers create static software systems.
  [HAMR](https://hamr.sireum.org) generates Rust, C, and Slang code from models
  of critical systems. [Veecle OS](https://github.com/veecle) is written in
  Rust. [ELISA](https://elisa.tech) (Enabling Linux in Safety
  Applications) is a project that works on using Linux in safety-critical
  systems.

## Further reading

- [The Embedded Rust Book](https://docs.rust-embedded.org/book/)
- [The Rust on ESP Book](https://docs.espressif.com/projects/rust/book/)
- [embedded-hal documentation](https://docs.rs/embedded-hal)
- [Embassy documentation](https://embassy.dev/book/)
- [RTIC book](https://rtic.rs/)
- [avr-hal repository](https://github.com/Rahix/avr-hal)
- [`avr-none` platform support](https://doc.rust-lang.org/rustc/platform-support/avr-none.html)
- [esp-radio documentation](https://docs.rs/esp-radio)
- [embedded-test harness](https://github.com/probe-rs/embedded-test)
- [probe-rs documentation](https://probe.rs/docs/)
- [defmt book](https://defmt.ferrous-systems.com/)
- [Wokwi CLI documentation](https://docs.wokwi.com/wokwi-ci/cli-installation)
