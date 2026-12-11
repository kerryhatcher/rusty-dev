# Measure Bessemer report generation

This benchmark compares a release build that writes JSON to stdout with the
same build that also writes a JSON file. It checks that both modes produce the
same parsed report and exit status for each fixture, including fixtures that
fail their target level.

Run from the repository root on Linux with Python 3 and GNU time.

```bash
cargo build --release --locked --manifest-path tools/bessemer/Cargo.toml
python3 examples/bessemer-benchmark/run.py tools/bessemer/target/release/bessemer
```

The runner uses the three committed Bessemer fixture trees. It discards the
first run, alternates mode order, and records 20 samples per mode and fixture.
Elapsed time includes process launch and stdout capture. GNU time records peak
RSS for the Bessemer process. The report is written in a temporary directory.
Filesystem caches are warm after the initial run.

## Measured example

[Raw samples](measurements.csv) were captured using Bessemer 0.1.1 at source
revision `bae4be4`, the default release profile, Rust 1.100.0, and Linux x86-64
on an AMD Ryzen 7 5800X.

| Fixture | Stdout median and range (ms) | Stdout + file median and range (ms) |
| --- | ---: | ---: |
| good-l3 | 4.634 (4.235–5.415) | 4.668 (4.103–5.287) |
| bad-l0 | 4.945 (4.523–5.629) | 4.959 (4.171–5.641) |
| nested-repo | 4.774 (4.382–6.125) | 4.761 (4.051–5.526) |

The ranges overlap across modes in every fixture. These samples provide no
clear evidence of a timing difference on this corpus. The fixture trees are
small. Use larger repositories and a controlled storage environment to
measure report costs for production-sized inputs.
