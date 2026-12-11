# Guidance for AI agents and contributors

`bessemer` checks a Rust project against the rules in the
[rusty-dev](https://github.com/kerryhatcher/rusty-dev) guides. This crate must
meet those guides too. Read [CONTRIBUTING.md](CONTRIBUTING.md) first.

## Checks

Install the tools first: `cargo install --locked just cargo-nextest cargo-audit cargo-deny cargo-vet`. The MSRV
check also needs `rustup toolchain install 1.96 --profile minimal`.

- Run `just ci` before you push. It runs format, clippy (`-D warnings`),
  rustdoc (`-D warnings`), tests with `cargo nextest`, the tests on the MSRV, `cargo audit`, `cargo deny check`, and `cargo vet --locked`.
- Run `cargo run --locked -- --format markdown` in this folder. The crate must
  keep passing its own L1 rules.

## Rules

1. `unsafe` code is forbidden (`unsafe_code = "forbid"`).
2. Keep the MSRV in `Cargo.toml`, `justfile`, `CONTRIBUTING.md`, `README.md`
   and `.github/workflows/bessemer.yml` equal. The MSRV is stable minus four
   releases.
3. The license is `MIT OR Apache-2.0`. Do not add a dependency with another
   license without a decision in an issue.
4. A rule change needs a test that fails before the change. Run
   `cargo insta review` when a snapshot changes and check each change.
5. `src/gate.rs` is formally verified. Refer to [VERIFICATION.md](VERIFICATION.md)
   before you change it.
6. Do not edit `version` or `CHANGELOG.md` by hand. release-plz does it.
7. Use Conventional Commits for pull request titles.
