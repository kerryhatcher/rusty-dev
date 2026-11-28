# Testing Strategy

A Rust project needs tests at different levels.
Use these tests to find regressions, boundary-case panics, and unexpected behavior changes before a release.
A line-coverage percentage alone is not sufficient.

## Fast, isolated execution: `cargo-nextest` + doctests

Standard `cargo test` executes the tests in one shared process for each test binary.
Changes to global state or the environment can cause interference between tests.
Use [`cargo-nextest`](https://nexte.st/) as the primary runner.
Also use `cargo test --doc`, because `nextest` does not execute rustdoc doctests:

```bash
cargo nextest run --locked
# Run doctests when the package has a library target (`src/lib.rs`);
# binary-only packages without `src/lib.rs` should omit this step.
cargo test --doc --locked
```

### Why `cargo-nextest`?

- Each test has its own OS process.
  Panics, aborts, directory changes, and leaked threads do not affect other test processes.
- On multi-core runners, execution can be up to three times faster.
  `cargo-nextest` supplies slow-test warnings, leak detection, timeouts, and JUnit XML output for CI records.
- For crates with a library target, keep `cargo test --doc --locked`.
  This command verifies that the `///` documentation examples compile and pass.

## Unit tests

Put unit tests in a `mod tests` block beside the applicable code:

```rust
// src/config.rs

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn name_defaults_when_missing() {
        let cfg: Config = serde_json::from_str("{}").unwrap();
        assert_eq!(cfg.display_name(), "default");
    }

    #[test]
    fn name_uses_configured_value_when_present() {
        let cfg: Config = serde_json::from_str(r#"{"name":"alpha"}"#).unwrap();
        assert_eq!(cfg.display_name(), "alpha");
    }
}
```

### Rules for unit tests

1. Verify observable behavior through inputs and outputs.
   A `mod tests` child module can also call private helpers. Do not make tests depend on internal structure unnecessarily.
2. Where possible, verify one behavior in each test.
   For example, `name_defaults_when_missing` verifies the default for an absent name.
3. Include empty strings, zero values, boundary values, malformed UTF-8, incorrect types, and absent fields.
   Add a test for each fallback branch.
4. For exact float comparisons, use `#[expect(clippy::float_cmp, reason = "...")]`.
   Explain why exact equality is correct.

## Integration and CLI tests

Put integration tests in `tests/`. These tests use the public library API or compiled binary:

```rust
// tests/cli.rs

use std::io::Write;
use std::process::{Command, Stdio};

#[test]
fn valid_input_prints_configured_name() {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_my-crate"));
    cmd.env_clear()
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    let mut child = cmd.spawn().expect("failed to spawn binary");
    child
        .stdin
        .take()
        .expect("child stdin handle")
        .write_all(br#"{"name":"alpha"}"#)
        .expect("failed to write to child stdin");

    let output = child.wait_with_output().expect("failed to wait on child");
    assert!(output.status.success());
    assert_eq!(String::from_utf8_lossy(&output.stdout), "alpha\n");
}
```

### Key patterns

- Use `env!("CARGO_BIN_EXE_<name>")` to start the binary that Cargo compiled for the test.
  Alternatively, use [`assert_cmd`](https://docs.rs/assert_cmd) or [`snapbox`](https://docs.rs/snapbox) for CLI assertions.
- Use [`insta`](https://insta.rs/) for snapshots of large JSON output, diagnostics, or CLI output.
  Review expected output with `cargo insta review`.
- Set the environment on the child `Command` with `.env()`, `.env_remove()`, or `.env_clear()`.
  Control `HOME`, `XDG_CONFIG_HOME`, `APPDATA`, and application variables there.
  Do not call `std::env::set_var` or `remove_var` in multi-threaded tests.
  In Edition 2024, these functions are `unsafe` because process-wide environment changes can cause races between threads.
- Use `tempfile::tempdir()` for file tests. The directory is removed automatically on drop.

## Property-based testing

For parsers, state machines, and boundary arithmetic, use [`proptest`](https://docs.rs/proptest).
Property-based testing examines thousands of generated inputs.
For example, `any::<f64>()` includes `NaN` and `±Infinity`.
The tool reduces failed inputs to small reproducers:

```rust
use proptest::prelude::*;

proptest! {
    #[test]
    fn percent_stays_within_0_to_100(used in any::<f64>(), total in any::<f64>()) {
        let pct = compute_percent(used, total);
        prop_assert!((0..=100).contains(&pct));
    }
}
```

## Mutation testing, coverage, and `unsafe` verification

- **Mutation testing ([`cargo-mutants`](https://mutants.rs/))** makes small changes to program behavior.
  Examples include a change from `<` to `<=`, a removed branch, or an early return.
  The tool verifies that tests fail after these changes.
  Use it at specified intervals or on changed lines with `cargo mutants --in-diff git.diff`.
  This finds weak tests that high line coverage can hide.
- **Code coverage ([`cargo-llvm-cov`](https://github.com/taiki-e/cargo-llvm-cov))** uses LLVM source-based instrumentation.
  Use `cargo llvm-cov nextest` to find error paths and boundary cases that tests do not execute.
  Use coverage to find gaps in tests.
- **Miri and Kani** examine undefined behavior and invariants.
  If the crate has `unsafe` blocks, start `cargo +nightly miri test` in CI.
  Miri detects aliasing violations, uninitialized reads, and incorrect pointer provenance.
  For critical invariants, also consider [Kani](https://model-checking.github.io/kani/) bounded model checking.

## Testing philosophy

### A bug fix ships with the regression test that would have caught it

1. Write a test that reproduces the defect.
2. Verify that the test fails.
3. Correct the code.
4. Verify that the test passes.

The PR diff supplies evidence of the defect and its correction.

### Never panic on untrusted input

A panic on malformed external input can cause denial of service in a library or CLI tool.
Possible causes include `unwrap`, `expect`, and out-of-bounds slice indexing.
Verify that hostile, truncated, empty, and incorrectly typed inputs return structured exit codes.
Make sure that these inputs do not cause a Rust panic backtrace:

```rust
#[test]
fn invalid_json_returns_usage_error_without_panicking() {
    let out = run_with_stdin("not json");
    assert_eq!(out.status.code(), Some(2));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("invalid configuration"));
    assert!(!stderr.contains("panicked at"));
}
```

### Test precedence and fallback chains

If configuration has different sources, do a test of each override pair.
Use this sequence of precedence: CLI flags, environment variables, configuration file, then built-in defaults.

## Further reading

- [The Rust Book: Writing Automated Tests](https://doc.rust-lang.org/book/ch11-00-testing.html)
- [cargo-nextest documentation](https://nexte.st/)
- [proptest book](https://proptest-rs.github.io/proptest/)
- [cargo-mutants documentation](https://mutants.rs/)
- [Miri: Undefined Behavior detector for Rust](https://github.com/rust-lang/miri)
