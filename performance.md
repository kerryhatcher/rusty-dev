# Rust Performance

Start with a slow workload and a target such as lower p99 latency, higher
throughput, or a smaller peak working set. Build with the production release
profile and record the revision, compiler, target, flags, inputs, and machine.

| Observed bottleneck | Measure | Changes to test |
| --- | --- | --- |
| CPU time | Sample a release build with symbols. Use hardware counters to investigate instructions, branches, or cache misses after locating the hot path. | Reduce algorithmic work, improve locality, or remove redundant conversions. |
| Allocation or memory | Record peak RSS and inspect allocation sizes, frequency, and lifetimes with a heap profiler. | Reuse buffers, choose a denser representation, or borrow data where its lifetime permits. |
| Blocking or contention | Measure queue time, time waiting on locks, and worker utilization. | Shorten critical sections, remove blocking work from async workers, or bound concurrent requests. |
| I/O | Compare application timing with syscall, network, or storage timing. Record request sizes and concurrency. | Reuse connections, batch small operations, or move unnecessary work off the request path. |

Measure one change at a time on the same inputs. Report the median and spread
for short repeated runs and tail percentiles for sufficiently large request
samples. Separate warm-up from measured work. Preserve correctness or document
intentional behavior changes. Keep hardware and compiler flags visible when
comparing languages. A fast inner loop can leave end-to-end time unchanged if
the workload spends most of its time outside that loop.

Use the [Bessemer benchmark example](https://github.com/kerryhatcher/rusty-dev/tree/main/examples/bessemer-benchmark) for
a small reproducible CLI measurement. Use workload-specific measurements before
trading ownership checks or observability for performance.

## Sources

- [Rust Without Shortcuts](https://ieeexplore.ieee.org/abstract/document/11723159) compares workloads under a safe-Rust constraint.
- [BHBench-CR](https://doi.org/10.1016/j.softx.2026.103198) reports kernel and end-to-end timing for paired solvers.
- [Cpp2Rust](https://doi.org/10.1145/3808266) measures the workload-dependent cost of runtime ownership checks.
