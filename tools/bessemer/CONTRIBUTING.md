# Contributing to bessemer

Thank you for helping. This guide shows you how to build the tool, run the
checks, add a rule, and send a pull request.

By taking part, you agree to follow the [Code of Conduct](CODE_OF_CONDUCT.md).
To report a security problem, use [SECURITY.md](SECURITY.md), not a public
issue.

## Set up

You need a Rust toolchain. The file `rust-toolchain.toml` selects the stable
channel with `rustfmt` and `clippy`. The minimum supported Rust version (MSRV)
is **1.96**. It is the `rust-version` in `Cargo.toml`.

```bash
git clone https://github.com/kerryhatcher/rusty-dev
cd rusty-dev/tools/bessemer
cargo build --locked
cargo run --locked -- --help
```

This crate is in the `tools/bessemer` folder of the
[rusty-dev](https://github.com/kerryhatcher/rusty-dev) repository. Run every
command in this guide from that folder.

## Run the checks

CI runs these checks on Linux, macOS, and Windows. Run them before you open a
pull request. Each one must pass with no warnings.

```bash
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --locked
```

To run all checks with one command (`just ci`), install `just` and
`cargo-nextest`:

```bash
cargo install --locked just cargo-nextest cargo-audit cargo-deny cargo-vet
```

CI also runs the tests on the MSRV. To do the same on your machine:

```bash
rustup toolchain install 1.96 --profile minimal
RUSTUP_TOOLCHAIN=1.96 cargo test --locked
```

## How the code is organized

| Path | Contents |
|------|----------|
| `src/project.rs` | Reads the project files into a `Project` and detects the project type |
| `src/rule.rs` | The `Rule` trait, tiers, severities, and findings |
| `src/rules/` | One module for each area of rules (`cargo`, `ci`, `supply_chain`, ...) |
| `src/engine.rs` | Runs the rules, applies the config, and computes levels and the gate |
| `src/report/` | The human, JSON, SARIF, and Markdown renderers |
| `src/cli.rs`, `src/lib.rs` | Arguments and the `run` function. `main.rs` only calls `run`. |
| `tests/fixtures/` | A project that reaches L3 (`good-l3`) and one that does not (`bad-l0`) |

The tool must stay safe on hostile projects. Do not start other programs. Do
not read a file without a size limit (use `read_bounded` in `src/project.rs`).
Do not follow symlinks while you walk directories.

## Add a rule

1. Write the failing test first. Use `testutil::project` to make a small
   project in a temporary folder. Test one passing and one failing project.
2. Add the function to the module for its area in `src/rules/`:

   ```rust
   fn my_rule(p: &Project) -> Outcome {
       // Outcome::Pass, Outcome::fail(message, fix), or Outcome::Skipped(reason)
   }
   ```

3. Register it in that module's `rules()` function with an ID (`area/name`),
   a tier (L1, L2, or L3), and the guide file that explains the rule:

   ```rust
   FnRule::new("area/name", Tier::L2, "ci-cd.md", my_rule)
   ```

   A rule runs on every project type unless you limit it. For a rule that is
   only for one type, add `.only(...)`:

   ```rust
   FnRule::new("web-api/dockerfile", Tier::L2, "web-api.md", dockerfile)
       .only(&[ProjectType::WebApi])
   ```

   For a type-specific rule, also test a project of a different type. The
   rule must not appear in its report.

4. Keep the `good-l3` fixture at level 3. If the new rule needs a new file,
   add the file to `tests/fixtures/good-l3`.
5. Run the checks. The test `catalogue_has_every_area_and_unique_ids` fails if
   two rules share an ID.

Write messages in short, active sentences. A `fix` text must tell the reader
what to do. A rule must say what is wrong and not blame the reader.

## Snapshot tests

The report renderers use [insta](https://insta.rs) snapshots in
`tests/snapshots/`. If you change the output on purpose, review the new
snapshots with `cargo insta review` (install `cargo-insta` first), or run
`INSTA_UPDATE=always cargo test` and read the diff. Commit the snapshot files.

## Fix a bug

1. Write a test that fails because of the bug.
2. Run it and confirm that it fails for the reason you expect.
3. Fix the bug.
4. Run the test again, then the full set of checks.
5. Put the test and the fix in the same pull request.

## Send a pull request

- Keep one change in one pull request.
- The pull request **title** must follow
  [Conventional Commits](https://www.conventionalcommits.org/):
  `type(scope)!: description`. The types are `feat`, `fix`, `docs`, `chore`,
  `ci`, `refactor`, and `test`. Add `!` for a breaking change. A check on the
  pull request rejects other titles.
- The repository uses squash merges. The title becomes the commit on `main`.
- Do not change `version` in `Cargo.toml` or edit `CHANGELOG.md`. The release
  workflow (release-plz) does that.
- Make sure all the CI checks pass. Reply to review comments and resolve the
  threads when you fix them.

## Find something to work on

Look at the
[open issues](https://github.com/kerryhatcher/rusty-dev/issues). If you want
to add a rule that the [rusty-dev guides](https://github.com/kerryhatcher/rusty-dev)
do not cover, open an issue first so that we can agree on the tier.
