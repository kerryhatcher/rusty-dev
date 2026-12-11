# Testing Strategy

Use different types of tests to find regressions, panics, and changes in
behavior before a release. Line coverage shows which code the tests execute.

## Test commands

For each test binary, `cargo test` uses one process for all tests. Changes to
global state or environment variables can affect other tests in that process.
Use [`cargo-nextest`](https://nexte.st/) for the main test suite. If the crate
has a library target, use `cargo test --doc` for doctests.

```bash
cargo nextest run --locked
# If the package has a library target (src/lib.rs), start the doctests.
# If the package has only a binary target, omit this command.
cargo test --doc --locked
```

### Why `cargo-nextest`?

- `cargo-nextest` uses one operating system process for each test. A panic,
  abort, working directory change, or thread leak stays in that process.
- `cargo-nextest` can complete tests up to three times faster on multi-core
  runners. It also gives slow-test warnings, detects leaks, and writes JUnit XML.
- `cargo test --doc --locked` compiles and executes the applicable examples
  in the API documentation of a library target.

## Test classes

Put each test in the class that matches what it checks. The class does not
depend on the technique that made the input.

| Class | Other names | What it checks |
| --- | --- | --- |
| positive | happy path | Valid input and normal conditions give the specified result. |
| negative | error path | Invalid input or conditions are rejected, or fail in the specified way. |
| robustness | | The code survives, and stays correct, with input or conditions that the code was not written for. |

Placement rule: if the specification says that the input is invalid, the test is
`negative`. If the specification does not cover the input or the condition, and
the test checks that the code survives and cleans up, the test is `robustness`.

Property-based tests, fuzzing, boundary-value analysis, and fault injection are
techniques. They make inputs and conditions. A test from any technique belongs
to one of the three classes.

These definitions are working definitions from general sources
([TechTarget](https://www.techtarget.com/searchsoftwarequality/tip/Positive-vs-negative-testing-Differences-and-examples),
[Wikipedia: Robustness testing](https://en.wikipedia.org/wiki/Robustness_testing),
[SEI/CMU](https://www.sei.cmu.edu/library/robustness-testing-of-software-intensive-systems-explanation-and-guide)).
They are not copied from the ISTQB glossary, which this guide did not check.
To select one class in CI, use a name filter, for example
`cargo nextest run rejects_` for tests whose names contain `rejects_`. The filter matches a part of the name, so choose name words that only one class uses.

## Unit tests

Put unit tests in a `mod tests` block next to the code.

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

1. Write assertions for inputs and outputs. A test in `mod tests` can call
   private functions in the parent module.
2. If possible, use one test for each behavior. For example,
   `name_defaults_when_missing` checks the default for a missing name.
   Name a test with the scenario and the expected result, for example
   `rejects_a_pool_larger_than_16_mib`. Name a property test for the property, for
   example `clip_is_always_inside_the_display`.
3. Add tests for empty strings, zero, limit values, incorrect UTF-8, incorrect types, and missing fields.
4. Add a test for each fallback branch.
5. If an assertion compares exact floating-point values, add
   `#[expect(clippy::float_cmp, reason = "...")]`. In `reason`, record why the test uses exact equality.

## Integration and CLI tests

Put integration tests in `tests/`. These tests use the public API or start the
compiled binary.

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

### Integration test methods

- Use `env!("CARGO_BIN_EXE_<name>")`, [`assert_cmd`](https://docs.rs/assert_cmd),
  or [`snapbox`](https://docs.rs/snapbox) to start the test binary that Cargo compiled.
- Use [`insta`](https://insta.rs/) to save snapshots for large JSON, diagnostic messages, or CLI output.
  Review snapshots with `cargo insta review`.
- Set the environment on the child `Command`. Use `.env()`, `.env_remove()`,
  or `.env_clear()` for `HOME`, `XDG_CONFIG_HOME`, `APPDATA`, and application variables.
- Do not call `std::env::set_var` or `std::env::remove_var` in multithreaded tests.
  In Edition 2024, these functions are `unsafe`. Changes to process-wide
  environment variables can cause a race condition.
- Use `tempfile::tempdir()` in filesystem tests. It removes a temporary
  directory when its handle goes out of scope.
- Keep a dependency that only an integration test uses in `[dev-dependencies]`.
  The Cargo lint `cargo::unused_dependencies` does not examine that table. Do
  not set `unused_crate_dependencies` to find it: that `rustc` lint reports the
  dev-dependency as unused in the library and binary targets. Use
  `cargo machete --with-metadata` instead. Refer to
  [Unused dependencies](dependencies.md#unused-dependencies).

Bessemer checks test use with `testing/nextest` (L2) and `testing/coverage` (L2).

### Fault injection

Rule 4 asks for a test for each fallback branch. To make the code take that
branch, inject the fault. Make the file path, the reader, or the process
spawner a parameter, so that the test can replace it with one that fails.

```rust
use std::io;

#[derive(Debug, PartialEq)]
enum PoolError {
    Unreadable,
    Invalid,
}

/// The reader is a parameter, so that a test can make it fail.
fn pool_size(read: impl Fn(&str) -> io::Result<String>) -> Result<usize, PoolError> {
    let text = read("/proc/pool_size").map_err(|_| PoolError::Unreadable)?;
    text.trim().parse().map_err(|_| PoolError::Invalid)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reports_an_unreadable_file_as_unreadable() {
        let missing = |_: &str| Err(io::Error::from(io::ErrorKind::NotFound));
        assert_eq!(pool_size(missing), Err(PoolError::Unreadable));
    }

    #[test]
    fn rejects_a_truncated_value() {
        let truncated = |_: &str| Ok("12x".to_string());
        assert_eq!(pool_size(truncated), Err(PoolError::Invalid));
    }
}
```

Faults to inject:

- A missing executable or file.
- A file that is truncated after it is opened.
- An unreadable `/proc` or `/sys` entry.
- A peer that disconnects during an operation.
- A spawner or a path that fails.

A test with an injected fault is `negative` if the specification names the
failure, and `robustness` if it does not.

### Reproduce stateful and concurrent failures

Make randomized tests replayable. Capture the seed, revision, and relevant
runtime configuration on failure. Route random choices and, where practical,
scheduling and fault injection through test-controlled inputs. Use a simple
reference model to check externally visible state after operations complete,
time out, or are cancelled. For a critical service, consider running a
model-backed canary across deployments to check behavior over time.

[Dropbox sync testing](https://dropbox.tech/infrastructure/-testing-our-new-sync-engine) ·
[AWS ShardStore](https://www.amazon.science/publications/using-lightweight-formal-methods-to-validate-a-key-value-storage-node-in-amazon-s3) ·
[AWS S3 Express](https://www.amazon.science/publications/validating-a-high-performance-cloud-object-store-with-lightweight-formal-methods)

## Property-based testing

Use [`proptest`](https://docs.rs/proptest) for parsers, state machines, and
calculations at limits. It generates many inputs and reduces a failure to a
small example. For example, `any::<f64>()` can generate `NaN` and `±Infinity`.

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

`proptest` draws random values. It can miss a bug that only one input value
triggers, because a random draw reaches one value with a very low probability.
A coverage-guided fuzzer such as [`cargo-fuzz`](https://rust-fuzz.github.io/book/)
can find such a case. Use both for parsers and decoders. This is a possibility,
not a measured rate. Refer to [Secure development](secure-development.md) for the
fuzzing rules.

Bessemer checks for a dev-dependency with `testing/property-tests` (L3).

## Mutation testing, coverage, and `unsafe` verification

- [`cargo-mutants`](https://mutants.rs/) changes the code and checks if the test
  suite detects the change. For example, it can change `<` to `<=`, remove a
  branch, or make a function return early. Use it at intervals or for a
  change with `cargo mutants --in-diff git.diff`. This can identify defects in
  a test suite with high line coverage.
- [`cargo-llvm-cov`](https://github.com/taiki-e/cargo-llvm-cov) measures code coverage.
  Use `cargo llvm-cov nextest` to find error paths and edge cases that the
  tests do not execute. `cargo llvm-cov nextest` does not run doctests, so its
  report leaves them out, and `cargo llvm-cov nextest --doctests` stops with an
  error. To include doctests, run nightly Rust and merge the data:
  `cargo llvm-cov clean --workspace` (so that data from an earlier run does not
  appear in the report), then `cargo llvm-cov --no-report nextest`, then `cargo llvm-cov --no-report --doc`,
  then `cargo llvm-cov report --doctests --lcov --output-path lcov.info`.
  `cargo-llvm-cov` marks `--doctests` as unstable.
- If the crate contains `unsafe` blocks, use `cargo +nightly miri test` in CI.
  Miri can identify aliasing violations, uninitialized reads, and incorrect
  pointer provenance. For critical invariants, you can use bounded model checking
  with [Kani](https://model-checking.github.io/kani/).
- To prove that a small safe function is correct for all inputs, use a verified
  core with Charon, Aeneas, and Lean 4. The assurance ladder is: property tests
  and fuzzing, then Miri, then Kani, then a Lean proof. Each step costs more and
  covers a different class of defect. Stop at the first step that covers the
  risk. Refer to [Formal verification](formal-verification.md).

Bessemer checks mutation testing with `testing/mutation` (L3).

## API contracts and migration comparisons

Turn each precondition into an assertion. For a parse API that accepts up to
64 KiB, test one byte below the limit, at the limit, and one byte over it.
Assert the returned error variant and that rejection leaves state intact.
When a production input exposes a defect, reduce it to the smallest input
that still fails and run the regression against the fixed build. For a port,
run the same inputs against both versions as described in the
[migration guide](rust-migrations.md#validate-the-migration).

[RustGTC](https://doi.org/10.1145/3832783.3837531) · [RICE](https://doi.org/10.1145/3832277)

## Regression tests

1. Write a regression test that detects the defect.
2. Make sure that the test fails before the code correction.
3. Correct the code.
4. Make sure that the test gives a satisfactory result.

Include the test and the code change in the same pull request.

### Never panic on untrusted input

A panic on malformed external input can cause a denial of service.
`unwrap`, `expect`, and a slice index outside its limits can cause panics.

Add tests for hostile, truncated, empty, and incorrectly typed inputs. Make
sure that each test gives the expected exit code. Make sure that the output
contains no Rust panic backtrace.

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

### Configuration priority

Use this order of priority for configuration.

1. Command-line flags
2. Environment variables
3. Configuration file
4. Default values

Add a test for each pair of sources to make sure that the higher-priority source takes effect.

## Further reading

- [The Rust Book: Writing Automated Tests](https://doc.rust-lang.org/book/ch11-00-testing.html)
- [cargo-nextest documentation](https://nexte.st/)
- [proptest book](https://proptest-rs.github.io/proptest/)
- [cargo-mutants documentation](https://mutants.rs/)
- [Miri: Undefined Behavior detector for Rust](https://github.com/rust-lang/miri)
