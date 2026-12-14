<p align="center">
  <img src="assets/header.svg" alt="rusty-dev: a practical toolkit for production Rust" width="100%">
</p>

<p align="center">
  <a href="https://github.com/kerryhatcher/rusty-dev/actions/workflows/bessemer.yml"><img src="https://github.com/kerryhatcher/rusty-dev/actions/workflows/bessemer.yml/badge.svg" alt="Bessemer CI"></a>
  <a href="https://crates.io/crates/bessemer"><img src="https://img.shields.io/crates/v/bessemer?color=059669" alt="Bessemer on crates.io"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-059669" alt="MIT license"></a>
</p>

**rusty-dev** brings together practical Rust project guides, coding agent
skills, and a checker that helps teams build and maintain production software.

## ✨ Features

- **📚 Guides** cover project setup, quality, security, releases, and application types.
- **🤖 Agent skills** give coding agents focused instructions for Rust development.
- **🔎 Bessemer** checks a project's files and reports its production maturity.
- **🌐 Documentation site** publishes the guides and machine-readable Markdown.

## 🚀 Quick start

Browse the [documentation index](index.md) or the
[documentation website](https://kerryhatcher.github.io/rusty-dev/). To check
an existing Rust project, install and run Bessemer:

```bash
cargo install bessemer --locked
cd path/to/your-rust-project
bessemer --target-level 2
```

The report shows findings and suggested fixes. The command exits with a
failure when the project does not meet the requested level. See the
[Bessemer README](tools/bessemer/README.md) for configuration and report formats.

## 🧭 Explore the repo

| Path | What you'll find |
| --- | --- |
| [index.md](index.md) | Entry point and full contents of the guides |
| [enterprise-rust-sources.md](enterprise-rust-sources.md) | Enterprise case studies, coding standards, and public-sector references |
| [skills/](skills/) | General and application-specific agent skills |
| [tools/bessemer/](tools/bessemer/) | Rust project checker, rules, fixtures, and tests |
| [web/](web/) | Astro and Starlight documentation website |
| [docs/](docs/) | Design and implementation notes |
| [docs/research/](docs/research/) | Rust research, licensed papers, and proposed guide changes |

## 🤖 Use the agent skills

Install all skills interactively, or select the ones your project needs:

```bash
npx skills add kerryhatcher/rusty-dev
npx skills add kerryhatcher/rusty-dev --skill rust-dev --skill rust-embedded
```

List the skills without installing them, or install one without prompts for one agent
in your user directory:

```bash
npx skills add kerryhatcher/rusty-dev --list
npx skills add kerryhatcher/rusty-dev --skill rust-dev -a claude-code -g -y
```

The repository includes skills for general Rust projects, CLI and TUI apps,
desktop GUIs, WebAssembly UIs, web APIs, embedded firmware, and optional formal
verification. The CLI and TUI
skill covers `dist` (formerly `cargo-dist`). Each skill's `SKILL.md` describes
its scope and usage.

## 🛠️ Develop locally

To work on Bessemer, install Rust and run its tests:

```bash
cd tools/bessemer
cargo test --locked
```

To build the website, install [Bun](https://bun.sh/) and run:

```bash
cd web
bun install
bun run build
```

See the [website README](web/README.md) for the local development server and
deployment settings.

### Validate agent skills

Run the same check as CI before editing or adding a skill. Use Bun 1.4.3,
which the website also uses.

```bash
cd tools/skill-validation
bun install --frozen-lockfile
bun run check
```

The gate checks the [Agent Skills specification](https://agentskills.io/specification)
for required frontmatter fields, name and directory agreement, and description
length. Relative Markdown links, images, and literal inline paths under
`assets/`, `references/`, `resources/`, or `scripts/` must point to bundled
resources. The check makes no requests to external links and needs no model
credentials.

[Antigravity](https://antigravity.google/docs/skills/#size-limits-and-token-budgets)
can preload up to 24,000 UTF-8 bytes after the frontmatter, so exceeding that
limit fails the check. Going above the Agent Skills recommendation of 500 body
lines produces a warning.

## 🤝 Contributing and support

Issues and pull requests are welcome on
[GitHub](https://github.com/kerryhatcher/rusty-dev/issues). For Bessemer
changes, see its [contribution guide](tools/bessemer/CONTRIBUTING.md). Report
security issues through the process in [SECURITY.md](SECURITY.md).

## 📄 License

The project is available under the [MIT license](LICENSE). Third-party papers
carry the licenses listed in the [research index](docs/research/README.md).
