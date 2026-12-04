# CLI and TUI Applications

Command-line interface (CLI) and terminal user interface (TUI) programs give users
fast, scriptable tools that operate in a terminal. Configure argument parsing,
output streams, terminal state recovery, tests, and release packages before you
publish a binary.

## Crate stack

Select pure-Rust crates that operate on Linux, macOS, and Windows.

| Purpose | Crate | Notes |
|---------|-------|-------|
| Argument parser | [`clap`](https://docs.rs/clap) | Use the `derive` feature for typed flags and subcommands. |
| Shell completions | [`clap_complete`](https://docs.rs/clap_complete) | Generate completion scripts for Bash, Zsh, Fish, and PowerShell. |
| Manual pages | [`clap_mangen`](https://docs.rs/clap_mangen) | Generate `man` pages from the `clap` command definition. |
| TUI layout | [`ratatui`](https://docs.rs/ratatui) | Render terminal widgets with an immediate-mode frame loop. |
| Terminal backend | [`crossterm`](https://docs.rs/crossterm) | Control raw mode, the alternate screen, and keyboard events across operating systems. |
| Diagnostics | [`miette`](https://docs.rs/miette) or [`thiserror`](https://docs.rs/thiserror) | Use `thiserror` for library errors and `miette` for rich user diagnostics. |
| ANSI styles and color detection | [`anstyle`](https://docs.rs/anstyle) + [`anstream`](https://docs.rs/anstream) | Define styles, then adapt them to each output stream and its terminal capabilities. |

Use `ratatui::crossterm` for event types so they stay in sync with Ratatui's Crossterm version; a separate `crossterm` dependency can drift.

Keep the core logic in `src/lib.rs` and keep only the entry point in `src/main.rs`.
Refer to [Binary and library targets](scaffolding.md#binary-and-library-targets).

## Argument parsing and configuration

Define arguments with `clap` derive macros. Enable the `env` feature so users can
set options with environment variables.

```rust
use clap::Parser;
use std::path::PathBuf;

#[derive(Debug, Parser)]
#[command(version, about = "Inspect project manifests")]
pub struct Cli {
    /// Path to the configuration file.
    #[arg(short, long, env = "MY_TOOL_CONFIG")]
    pub config: Option<PathBuf>,

    /// Write output as JSON.
    #[arg(long)]
    pub json: bool,
}
```

Use this order of priority for configuration values.

1. Command-line flags
2. Environment variables
3. Configuration file
4. Default values

Refer to [Configuration priority](testing.md#configuration-priority) for tests of
each pair of sources.

## Output streams, colors, and exit codes

Follow the [Command Line Interface Guidelines](https://clig.dev/) so scripts and
human users can both use the tool reliably.

- Write primary data to `stdout`. Write diagnostics, progress messages, and errors
  to `stderr`.
- Add a `--json` flag or structured output mode when scripts consume the output.
- Decide whether to emit color separately for `stdout` and `stderr`. Check each
  stream independently so piping `stdout` does not remove useful color from
  terminal diagnostics on `stderr`. Support `NO_COLOR`, `CLICOLOR_FORCE`, and a
  `--color=auto|always|never` option; `clap::ColorChoice` provides the flag's
  `Auto`, `Always`, and `Never` values. `anstyle` defines styles, while
  `anstream` and `anstyle-query` provide stream-aware color handling. In auto
  mode, a nonempty `NO_COLOR` takes precedence over a nonempty
  `CLICOLOR_FORCE`; explicit `always` or `never` choices override auto detection.
- Return standard exit codes: `0` for success, `1` for runtime errors, and `2` for
  command-line usage errors.
- Do not panic on malformed files, invalid UTF-8, or broken pipes. Return a clear
  error message and a non-zero exit code.

## TUI architecture and terminal recovery

Separate application state from rendering in a TUI. Use a Model-View-Update
structure:

- **Model**: A struct holds the application state, selection indices, and data
  buffers.
- **View**: A pure function draws widgets onto a `ratatui::Frame` from the model.
- **Update**: An event loop reads `crossterm::event::Event` values and updates the
  model.

If a TUI stops or panics while raw mode is active, the user terminal can stay in
an unusable state. Always restore the terminal on normal exit and on panic.

Install any other panic hook before initializing Ratatui. `ratatui::try_init`
returns setup errors instead of panicking and installs a hook that restores the
terminal; `ratatui::try_restore` lets the program handle cleanup errors.

```rust
use ratatui::{
    DefaultTerminal,
    crossterm::event::{self, Event, KeyCode, KeyEventKind},
};
use std::io;

fn main() -> io::Result<()> {
    // Install any other panic hooks before this call.
    let mut terminal = match ratatui::try_init() {
        Ok(terminal) => terminal,
        Err(init_error) => {
            let _ = ratatui::try_restore();
            return Err(init_error);
        }
    };
    let app_result = app(&mut terminal);
    let restore_result = ratatui::try_restore();
    app_result.and(restore_result)
}

fn app(terminal: &mut DefaultTerminal) -> io::Result<()> {
    loop {
        terminal.draw(|frame| frame.render_widget("q to quit", frame.area()))?;
        match event::read()? {
            Event::Key(key)
                if key.kind == KeyEventKind::Press && key.code == KeyCode::Char('q') =>
            {
                return Ok(());
            }
            _ => {}
        }
    }
}
```

If the TUI reads network data or large files, move that work to a background
thread or a `tokio` task. Send updates to the render loop through a bounded
channel so the interface stays responsive.

## Security considerations

- Do not pass secrets such as API tokens as command-line arguments. Other local
  users can inspect command-line arguments in the process table. Authorized
  same-user processes can read the initial environment through Linux's
  `/proc/<pid>/environ`, and child processes inherit environment variables by
  default. Prefer permission-restricted files or `stdin` for long-lived secrets.
  Before spawning a child, remove secret variables with
  `Command::env_remove`, or use `Command::env_clear` and add back an allowlist of
  required variables.
- Validate file paths before you write or extract archives to prevent path
  traversal.
- Do not pass untrusted input to a shell command. Use `std::process::Command` with
  explicit argument arrays.

Refer to [Secure development lifecycle](secure-development.md) for threat models
and input validation rules.

## Testing CLI and TUI code

- Use [`assert_cmd`](https://docs.rs/assert_cmd) or `env!("CARGO_BIN_EXE_<name>")`
  in `tests/` to check flags, exit codes, `stdout`, and `stderr`. Refer to
  [Integration and CLI tests](testing.md#integration-and-cli-tests).
- Use [`insta`](https://insta.rs/) to save snapshots of help text, JSON output,
  and rendered terminal frames.
- Use [`ratatui::backend::TestBackend`](https://docs.rs/ratatui/latest/ratatui/backend/struct.TestBackend.html)
  to render TUI screens into an in-memory buffer during unit tests. Assert on the
  buffer text without a real terminal. `TestBackend::assert_buffer_lines` provides
  a direct line assertion, and `insta` can snapshot `terminal.backend()`.

```rust
#[cfg(test)]
mod tests {
    use ratatui::{Terminal, backend::TestBackend};

    #[test]
    fn renders_title_bar() {
        let backend = TestBackend::new(40, 10);
        let mut terminal = Terminal::new(backend).expect("create test terminal");
        terminal
            .draw(|frame| {
                frame.render_widget(ratatui::widgets::Paragraph::new("Status: OK"), frame.area());
            })
            .expect("draw frame");

        let buffer = terminal.backend().buffer();
        let line: String = (0..10).map(|x| buffer[(x, 0)].symbol()).collect();
        assert_eq!(line, "Status: OK");
    }
}
```

## Packaging and distribution

- Build precompiled archives for `x86_64` and `aarch64` targets on Linux, macOS,
  and Windows. [`dist` (formerly `cargo-dist`)](https://axodotdev.github.io/cargo-dist/)
  generates GitHub Actions workflows, shell installers, PowerShell installers, and
  Homebrew formulas.
- Include generated shell completions and `man` pages in each release archive.
- Publish SHA-256 checksums, build provenance attestations, and a software bill of
  materials (SBOM) with each release. Refer to
  [Release automation](releases.md).
- Configure `[package.metadata.binstall]` if users install the binary with
  [`cargo-binstall`](https://github.com/cargo-bins/cargo-binstall).
- For Linux packages, Homebrew, winget, Scoop, and code signing, refer to
  [Packaging and distribution](packaging.md).

## Further reading

- [Command Line Interface Guidelines](https://clig.dev/)
- [Rust CLI Working Group Book](https://rust-cli.github.io/book/)
- [NO_COLOR standard](https://no-color.org/)
- [clap documentation](https://docs.rs/clap)
- [Ratatui documentation](https://ratatui.rs/)
- [dist documentation](https://axodotdev.github.io/cargo-dist/)
