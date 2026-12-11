# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.2](https://github.com/kerryhatcher/rusty-dev/compare/bessemer-v0.1.1...bessemer-v0.1.2) - 2026-12-11

### Fixed

- *(bessemer)* add cargo binstall metadata for the dist archives ([#147](https://github.com/kerryhatcher/rusty-dev/pull/147))
- *(bessemer)* add the dist build profile ([#144](https://github.com/kerryhatcher/rusty-dev/pull/144))

## [0.1.1](https://github.com/kerryhatcher/rusty-dev/compare/bessemer-v0.1.0...bessemer-v0.1.1) - 2026-12-11

### Added

- *(bessemer)* add checks for Verus projects ([#137](https://github.com/kerryhatcher/rusty-dev/pull/137))
- *(bessemer)* prove the pass or fail decision for every threshold ([#134](https://github.com/kerryhatcher/rusty-dev/pull/134))
- *(bessemer)* check undocumented_unsafe_blocks when unsafe_code is deny ([#108](https://github.com/kerryhatcher/rusty-dev/pull/108))
- *(bessemer)* verify the gate decision with Charon, Aeneas, and Lean ([#106](https://github.com/kerryhatcher/rusty-dev/pull/106))
- *(bessemer)* add verification rules for projects with a Lean proof project ([#105](https://github.com/kerryhatcher/rusty-dev/pull/105))
- *(bessemer)* check coverage and advanced testing ([#60](https://github.com/kerryhatcher/rusty-dev/pull/60))
- add bessemer CLI to measure project maturity against the guides ([#10](https://github.com/kerryhatcher/rusty-dev/pull/10))

### Fixed

- *(bessemer)* recommend actions/attest in the provenance fix text ([#107](https://github.com/kerryhatcher/rusty-dev/pull/107))
- *(bessemer)* replace unmaintained YAML parser ([#61](https://github.com/kerryhatcher/rusty-dev/pull/61))
- *(bessemer)* discover repository files for nested crates ([#47](https://github.com/kerryhatcher/rusty-dev/pull/47))
- *(bessemer)* attribute missing inherited keys to workspace ([#57](https://github.com/kerryhatcher/rusty-dev/pull/57))
- *(bessemer)* check Clippy lint group priorities ([#52](https://github.com/kerryhatcher/rusty-dev/pull/52))

### Other

- *(bessemer)* keep the version out of the SARIF snapshot and the vet policy ([#138](https://github.com/kerryhatcher/rusty-dev/pull/138))
- *(bessemer)* add coverage, property tests, and mutation testing ([#132](https://github.com/kerryhatcher/rusty-dev/pull/132))
- *(bessemer)* add dist release builds, an SBOM, attestations, and a weekly run ([#131](https://github.com/kerryhatcher/rusty-dev/pull/131))
- *(bessemer)* add cargo-deny, cargo-audit, cargo-vet, and a minimum publish age ([#124](https://github.com/kerryhatcher/rusty-dev/pull/124))
- *(bessemer)* meet the guides for MSRV, license, justfile, and AGENTS.md ([#123](https://github.com/kerryhatcher/rusty-dev/pull/123))
- separate project README from guide index ([#36](https://github.com/kerryhatcher/rusty-dev/pull/36))
- add a full README and project policies for bessemer ([#11](https://github.com/kerryhatcher/rusty-dev/pull/11))
