---
name: rust-web-ui-wasm
description: Production Rust Web UI and WebAssembly (WASM) application development with Leptos, Dioxus, Yew, wasm-bindgen, Trunk, and wasm-pack. Use when configuring wasm32-unknown-unknown toolchains, optimizing .wasm bundle sizes, writing Content Security Policy headers for WASM, sharing domain crates with a backend, or running wasm-bindgen-test and Playwright checks.
license: MIT
metadata:
  author: kerryhatcher
  repository: https://github.com/kerryhatcher/rusty-dev
---

# Rust Web UI (WebAssembly) Applications

Build type-safe, compact, and secure browser frontends compiled from Rust to WebAssembly. Pair with `rust-dev` for general Cargo, lint, MSRV, testing, and supply-chain standards (and `rust-web-api` when sharing types with a Rust backend).

The full guide is [web-ui-wasm.md](https://github.com/kerryhatcher/rusty-dev/blob/main/web-ui-wasm.md). It has more detail than this skill. Installed skills cannot read the repository files, so use the link.

## Framework Selection & Shared Workspace Architecture

| Framework | Reactivity model | Build tool | Best fit |
|-----------|------------------|------------|----------|
| **Leptos** | Fine-grained reactive signals (no Virtual DOM) | `cargo-leptos` or `trunk` | High-performance web apps, SSR + hydration, full-stack Rust. |
| **Dioxus** | Virtual DOM with `rsx!` components | `dx` (Dioxus CLI) | Multi-platform apps sharing UI across web, desktop, and mobile. |
| **Yew** | Component and hook model | `trunk` | Mature SPAs; pre-1.0 (0.23), so expect breaking changes between minor versions. |

- Put shared request/response DTOs and validation logic in a dedicated workspace crate compiled for both `wasm32-unknown-unknown` and the server target so client and server models never drift.

## Toolchain and Build Pipeline

Pin the `wasm32-unknown-unknown` target in `rust-toolchain.toml`:

```toml
[toolchain]
channel = "1.100.1"
components = ["rustfmt", "clippy"]
targets = ["wasm32-unknown-unknown"]
```

Standard tooling:
- **`wasm-bindgen`**: Generates JS glue and `web-sys`/`js-sys` bindings. **Pin `wasm-bindgen-cli` in CI to the exact `wasm-bindgen` crate version in `Cargo.lock`** to avoid version-mismatch build failures.
- **`Trunk`**: Builds, bundles, content-hashes, and serves client-side WASM apps from `index.html`.
- **`wasm-pack`**: Packages Rust crates as npm modules for JS/TS consumers.
- **`cargo-leptos`**: Builds both the server binary and client WASM bundle for full-stack Leptos apps.

## Binary Size and Performance Optimization

Configure a dedicated WASM release profile in `Cargo.toml`:

```toml
[profile.wasm-release]
inherits = "release"
opt-level = "z"
lto = true
codegen-units = 1
panic = "abort"
strip = true
```

Select the custom profile explicitly so builds do not fall back to `release`:
- **`cargo-leptos`**: Set `lib-profile-release = "wasm-release"` in `[package.metadata.leptos]` (single-package) or `[[workspace.metadata.leptos]]` (multi-package workspace with separate frontend and server crates).
- **Cargo**: Pass `--profile wasm-release`.
- **`Trunk`**: Pass `trunk build --release --cargo-profile wasm-release`, or set `data-cargo-profile-release="wasm-release"` on the `rust` `<link>` in `index.html` (together with `--release`). A `data-cargo-profile` attribute in `index.html` overrides the `--cargo-profile` command-line flag.

Additional size and load-time controls:
- Post-process release `.wasm` files with Binaryen's `wasm-opt` (`-Oz` for minimum size, `-O3` for throughput); `Trunk` and `wasm-pack` can run it automatically. `Trunk` runs `wasm-opt` only in `--release` builds, so a custom cargo profile without `--release` silently skips it; `data-wasm-opt` only selects the optimization level (for example `data-wasm-opt="z"`) and is ignored outside release. `cargo-leptos` already runs `wasm-opt` with `-Oz` on release builds.
- Keep `console_error_panic_hook` for readable panic diagnostics in development; avoid heavy formatting crates where bundle size matters.
- Serve `.wasm` files with `Content-Type: application/wasm` to enable `WebAssembly.instantiateStreaming`.
- Compress static `.wasm`, `.js`, and `.css` assets with Brotli or gzip at the server/CDN.
- Track `.wasm` bundle size in CI so unexpected dependency bloat fails review.

## Security Controls

Browser code runs in an untrusted client environment:

### Content Security Policy (CSP)

Use `'wasm-unsafe-eval'` in `script-src` to allow WebAssembly compilation **without** enabling JavaScript `eval()`:

```http
Content-Security-Policy: default-src 'self'; script-src 'self' 'wasm-unsafe-eval'; object-src 'none'; base-uri 'self'; frame-ancestors 'none';
```

- Do not use `'unsafe-eval'` when `'wasm-unsafe-eval'` satisfies browser support requirements.
- Add a `connect-src` directive for API calls (`connect-src 'self' https://api.example.com`); `default-src 'self'` does not cover `fetch`/`WebSocket` to other origins once you enumerate other directives.
- Trunk injects an inline `<script type="module">` bootstrap into `index.html`. Under a strict `script-src` without `'unsafe-inline'`, that inline script is blocked: either set `create_nonce = true` in `Trunk.toml` so Trunk emits a `nonce="{{__TRUNK NONCE__}}"` placeholder that your server replaces per response with the nonce sent in the `script-src` header, or set `inject_scripts = false` and ship your own external init module (external `'self'` scripts pass strict CSP).
- **Never embed API secrets, private keys, or privileged tokens in a `.wasm` binary**—downloaded bytes are trivially inspectable and disassembleable.
- Treat raw HTML injection sinks (e.g., `inner_html`) as high-risk; sanitize untrusted HTML on the server before rendering.
- Apply Subresource Integrity (SRI) hashes to any third-party scripts or stylesheets.

## Testing Strategy

Combine fast host tests with headless browser and end-to-end tests:

1. **Pure logic on host**: Keep state reducers, validators, and domain logic independent of `web-sys` and run them natively with `cargo nextest run --locked`.
2. **Browser API unit tests**: Use `wasm-bindgen-test` for DOM, storage, and `fetch` wrappers:
   ```bash
   wasm-pack test --headless --chrome
   ```
3. **End-to-end tests**: Run Playwright against the production bundle served with the **real CSP headers**; assert zero console errors and zero CSP violations.

## Deployment and Caching

- Content-hash `.wasm`, `.js`, and `.css` filenames. `Trunk` enables file hashing by default; `cargo-leptos` defaults `hash-files` to `false`, so set `hash-files = true` in `[package.metadata.leptos]` (or `[[workspace.metadata.leptos]]` for multi-package workspaces), enable `LEPTOS_HASH_FILES=true` / `hash_files` at runtime, and deploy the generated `hash.txt` alongside the server executable (or configure its runtime path) before applying an immutable cache policy.
- Serve hashed assets with `Cache-Control: public, max-age=31536000, immutable`.
- Serve `index.html` with `Cache-Control: no-cache` so browsers pick up new asset hashes immediately after a release.
