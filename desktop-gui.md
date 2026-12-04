# Desktop GUI Applications

Desktop graphical user interface (GUI) applications in Rust use either a system
webview or a native GPU renderer. Select a framework that matches your platform
targets, licensing terms, and accessibility requirements.

## Framework selection

Compare the main production frameworks before you create the repository.

| Framework | Architecture | Best fit | Notes |
|-----------|--------------|----------|-------|
| [Tauri v2](https://v2.tauri.app/) | Rust backend with system webview frontend | Consumer desktop and mobile applications | Small binaries, web UI ecosystem, strict IPC permissions. |
| [Iced](https://iced.rs/) | Pure-Rust retained mode (Elm architecture) on `wgpu` | Native cross-platform desktop applications | Type-safe message loop. Powers System76 COSMIC. |
| [egui](https://www.egui.rs/) (`eframe`) | Pure-Rust immediate mode on `wgpu` or `glow` | Developer tools, debuggers, and internal dashboards | Fast to write. `eframe` enables AccessKit accessibility by default; immediate-mode layout is quick but less flexible. |
| [Slint](https://slint.dev/) | Declarative `.slint` UI language compiled to Rust | Commercial desktop and embedded interfaces | Clear split between UI and logic. Triple licensed: GPLv3, royalty-free, or commercial. |
| [GPUI](https://www.gpui.rs/) | Pure-Rust GPU-accelerated retained and immediate hybrid | High-frame-rate editors and power-user tools | Built for Zed. Smaller general widget ecosystem. |

Check the license of each framework and its transitive dependencies with
`cargo-deny`. Refer to [Supply chain security](supply-chain.md).

### Slint licensing

Slint is triple-licensed: you choose one of three options, described in the
[Slint license documentation](https://github.com/slint-ui/slint/blob/master/LICENSE.md).

- **Royalty-free license**: use in proprietary desktop, mobile, and web
  applications at no cost, provided you disclose the use of Slint (for example
  with the `AboutSlint` widget). Embedded use is excluded.
- **GNU GPLv3**: use in open-source applications under GPL-compatible terms,
  including embedded systems.
- **Commercial license**: use in proprietary applications, including embedded
  systems. It is the only option for proprietary embedded products.

Slint crates declare the expression
`GPL-3.0-only OR LicenseRef-Slint-Royalty-free-2.0 OR LicenseRef-Slint-Software-3.0`.
The `LicenseRef-Slint-*` identifiers are not in the SPDX license list, so
`cargo-deny` only accepts them when you list them explicitly: either allow
`GPL-3.0-only` (which satisfies the whole expression) or add the
`LicenseRef-Slint-*` identifier for the terms you select to the `allow` list
(or a per-crate `[[licenses.exceptions]]` entry). A `[[licenses.clarify]]`
entry only corrects the license expression `cargo-deny` detects for a crate;
the corrected expression is still checked against `allow`, so clarify alone
does not permit anything.

## Architecture and thread safety

Never block the UI thread with disk I/O, network requests, or heavy computation.
A blocked UI thread freezes window redraws and causes the operating system to mark
the application as unresponsive.

- Keep domain state and business logic in a separate library crate that does not
  depend on GUI types.
- Start background tasks on a `tokio` runtime or worker thread pool.
- Send results back to the UI thread through typed messages, commands, or async
  channels.
- Store user configuration and data in operating system standard directories with
  [`directories`](https://docs.rs/directories) instead of hardcoded paths.

## Security controls

Desktop applications operate with the privileges of the local user. Apply least
privilege to every boundary.

### Tauri v2 capabilities and CSP

In Tauri v2, define granular capability files in `src-tauri/capabilities/`. Grant
each window only the commands and plugin permissions that it needs.

```json
{
  "$schema": "../gen/schemas/desktop-schema.json",
  "identifier": "default",
  "description": "Permissions for the main window",
  "windows": ["main"],
  "permissions": [
    "core:default"
  ]
}
```

Set a strict Content Security Policy (CSP) in `tauri.conf.json` to block
cross-site scripting (XSS) in the webview. Tauri applies the CSP only when
`app.security.csp` is set in the configuration; without it, the webview has no
policy protection. Tauri appends nonces and hashes for its own bundled scripts
to the policy automatically, so you only list what your application needs:

```json
{
  "app": {
    "security": {
      "csp": {
        "default-src": "'self'",
        "script-src": "'self' 'wasm-unsafe-eval'",
        "connect-src": "'self' ipc: http://ipc.localhost"
      }
    }
  }
}
```

Frontends written in Rust, or any frontend that uses WebAssembly, need
`'wasm-unsafe-eval'` in `script-src`. IPC requires `ipc:` and
`http://ipc.localhost` in `connect-src`. Do not expose arbitrary filesystem or
shell commands to the frontend. Validate every IPC command argument in Rust.

### Secrets and updates

- Store tokens and credentials in the operating system keychain, not in plain-text
  configuration files.
- Sign auto-update packages with an offline signing key and check signatures
  before installation. In Tauri v2, use `tauri-plugin-updater` with a pinned
  public key.
- Prefer pure-Rust TLS (`rustls`). Since reqwest 0.13, `rustls` is the default
  TLS backend and it verifies server certificates with
  `rustls-platform-verifier`, so the operating system trust store is used by
  default. To restrict a client to an explicit enterprise CA bundle, call
  `tls_certs_only` with your roots. `rustls` with bundled public roots alone
  does not trust enterprise proxy CAs installed only in the operating system
  store.

## Accessibility

Support keyboard navigation, high-contrast themes, and screen readers from the
start of the project.

- Webview frameworks such as Tauri inherit browser accessibility trees when the
  frontend uses semantic HTML and ARIA attributes.
- Native Rust toolkits integrate with [AccessKit](https://accesskit.dev/),
  which maps Rust UI trees to UI Automation on Windows, NSAccessibility on
  macOS, and AT-SPI on Linux. `eframe` enables its AccessKit integration by
  default (the `accesskit` feature is in the default feature set), and Slint
  exposes the operating system accessibility APIs through its default
  `accessibility` feature. For raw `winit` applications you integrate AccessKit
  yourself.
- Enable the integration and give every interactive widget an accessible name;
  an unnamed widget is invisible to screen readers and to automated tests that
  query the accessibility tree.
- Test keyboard focus order and screen reader announcements on each target
  operating system.

## Testing GUI applications

Split tests into fast headless tests and focused UI tests.

1. Do tests of all business logic, state transitions, and persistence in the core
   library crate with `cargo nextest run --locked`. Refer to [Testing strategy](testing.md).
2. For Elm-architecture frameworks such as Iced, write unit tests that send
   `Message` values to the `update` function and assert on the new state.
3. For headless widget tests, use [`iced_test`](https://docs.rs/iced_test) to
   simulate clicks and key presses against an iced program, and
   [`egui_kittest`](https://docs.rs/egui_kittest) for egui harness tests.
   `egui_kittest` supports snapshot testing and checks that every input widget
   has an accessible name through AccessKit.
4. For Tauri applications, enable the `test` feature
   (`tauri = { version = "2", features = ["test"] }` in `[dev-dependencies]`),
   build the application with `tauri::test::mock_builder()`, and run IPC
   commands with `tauri::test::get_ipc_response`. Mock `invoke` calls in
   frontend tests with the `mockIPC` helper from `@tauri-apps/api/mocks`. For
   end-to-end tests, drive the application over WebDriver with `tauri-driver`
   (Windows and Linux) or the WebdriverIO Tauri service (all desktop
   platforms).
5. Start platform builds in CI on Linux, macOS, and Windows runners to detect
   platform-specific linker or system-library errors early. Refer to
   [CI/CD pipeline](ci-cd.md).

## Packaging, code signing, and notarization

Operating systems warn users or block unsigned desktop binaries. Automate
packaging and signing in your release workflow.

| Platform | Package formats | Signing requirement |
|----------|-----------------|---------------------|
| macOS | `.app`, `.dmg` | Sign with a Developer ID Application certificate (`codesign`) and notarize with Apple (`notarytool`). |
| Windows | `.msi`, NSIS `.exe`, MSIX | Sign with an Authenticode code-signing certificate in a cloud HSM such as [Azure Artifact Signing](https://learn.microsoft.com/en-us/azure/artifact-signing/) (formerly Azure Trusted Signing). SmartScreen gives no immediate reputation bypass for OV or EV certificates: [reputation accumulates](https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/smartscreen-reputation) over download volume and time. |
| Linux | `.deb`, `.rpm`, AppImage, Flatpak | Sign package repositories or publish GPG signatures and SHA-256 checksums. |

Store signing certificates and Apple API keys in protected CI secrets with
environment approval gates. Publish checksums, SBOMs, and provenance attestations
for every installer. Refer to [Release automation](releases.md).

For package formats, store channels, signing costs, and Flatpak or App Sandbox
confinement, refer to [Packaging and distribution](packaging.md) and
[Sandboxing and confinement](sandboxing.md).

## Further reading

- [Tauri v2 documentation](https://v2.tauri.app/)
- [Tauri v2 security guide](https://v2.tauri.app/security/)
- [Iced documentation](https://iced.rs/)
- [egui documentation](https://www.egui.rs/)
- [Slint documentation](https://slint.dev/)
- [Slint license documentation](https://github.com/slint-ui/slint/blob/master/LICENSE.md)
- [Tauri v2 testing guide](https://v2.tauri.app/develop/tests/)
- [AccessKit documentation](https://accesskit.dev/)
- [Apple: Notarizing macOS Software Before Distribution](https://developer.apple.com/documentation/security/notarizing-macos-software-before-distribution)
