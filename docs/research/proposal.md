# Proposed guide changes from the Rust research scan

The [source index](README.md) records the original publication, available
PDFs, and first-hand reports behind this proposal.

## 1. Performance and benchmarking

Use [#139](https://github.com/kerryhatcher/rusty-dev/issues/139) to add a
`performance.md` guide organized by observed bottleneck. Start with CPU,
allocation and memory, blocking and contention, and I/O. For each, show how to
measure it, what comparable evidence looks like, and which intervention the
measurement supports. Explain which costs an ownership or data-layout change
can move elsewhere in the system. Use the benchmark papers to illustrate how
workload, target, compiler options, and implementation choices affect results.
Include Cpp2Rust as a case where run-time safety checks have workload-dependent
cost. [Rust Without Shortcuts](https://ieeexplore.ieee.org/abstract/document/11723159) ·
[BHBench-CR](https://doi.org/10.1016/j.softx.2026.103198) ·
[Cpp2Rust](https://doi.org/10.1145/3808266)

Use [#140](https://github.com/kerryhatcher/rusty-dev/issues/140) for a measured
Bessemer example. Benchmark a release build against a fixed corpus of
repositories. Record the commit, compiler, build profile, hardware, input sizes,
and cache conditions. Publish raw measurements, the command to reproduce them,
and the spread across runs. Compare the baseline and one change against the
same corpus and validate that the tool produces equivalent findings. Record
end-to-end time and peak memory first. Add a targeted profile if those
measurements point to a specific bottleneck.
[BHBench-CR software and experiment data](https://doi.org/10.5281/zenodo.23286007)

## 2. Observability and operational validation

Use [#142](https://github.com/kerryhatcher/rusty-dev/issues/142) to add production
instrumentation guidance linked from [web-api.md](../../web-api.md). Cover trace
propagation, meaningful span boundaries, metric cardinality, sampling,
exporter failure, flushing at shutdown, and what operators can observe when
export fails. Use [#141](https://github.com/kerryhatcher/rusty-dev/issues/141)
for the Rust and OpenObserve example. Run the same load with instrumentation
disabled and enabled, report the sampling configuration, and compare request
latency, throughput and resource use. Treat runtime deadlock monitoring as
a distinct diagnostic technique with workload-specific costs.
[OpenTelemetry Rust SDK](https://opentelemetry.io/docs/languages/rust/) ·
[Deloxide](https://doi.org/10.1016/j.infsof.2026.108343)

## 3. Migration guide and validation workflow

Add a `rust-migrations.md` guide, with links from [design-docs.md](../../design-docs.md)
and [index.md](../../index.md). Give readers a way to choose between adding new
Rust code alongside an existing system, replacing a bounded component, and
porting a whole application. Use Android, Discord, Pingora, fish, and Remacs to
show how boundaries and coupling affected each decision. Describe the Cloudflare
FL2 outage alongside the shipped migrations so readers can see how a successful
port can still fail in production. The public case reports support these
examples and provide no basis for estimating the success rate of rewrites.
[Android firmware](https://security.googleblog.com/2024/09/deploying-rust-in-existing-firmware.html) ·
[Discord Read States](https://discord.com/blog/why-discord-is-switching-from-go-to-rust) ·
[Pingora](https://blog.cloudflare.com/how-we-built-pingora-the-proxy-that-connects-cloudflare-to-the-internet/) ·
[fish port](https://fishshell.com/blog/rustport/) ·
[Remacs retrospective](https://emacsconf.org/2024/talks/rust/) ·
[FL2 incident](https://blog.cloudflare.com/18-november-2025-outage/)

Give the guide a worked validation sequence.

1. Pick a component boundary and write down the problem, the baseline and the
   acceptance thresholds. Include the people and tooling needed to maintain
   both implementations during the transition.
2. Record external behavior and contracts before porting. Run both versions on
   representative and malformed inputs. Compare outputs, errors, externally
   visible side effects, and persisted data. Document intended differences.
3. Design ownership at the Rust interface. Record allocator ownership,
   lifetimes, thread rules, and error behavior across FFI. Apply targeted
   dynamic checks to mixed-language tests. For generated translations, review
   ownership and runtime costs before relying on the new implementation.
4. Run both builds on representative loads. Compare tail latency, throughput,
   memory, and failures. Canary with observable rollback thresholds and
   exercise rollback before completing the cutover.

Sources for this sequence include the
[NDSS translation user study](https://www.ndss-symposium.org/ndss-paper/translating-c-to-rust-lessons-from-a-user-study/),
[&inator](https://doi.org/10.1145/3808270),
[SafeFFI](https://www.usenix.org/conference/usenixsecurity26/presentation/braunsdorf), and the
[joint guidance on memory-safe roadmaps](https://www.cyber.gov.au/publication/the-case-for-memory-safe-roadmaps).

Update [testing.md](../../testing.md) with compact examples of converting a
discovered failure into a regression test and using explicit API
preconditions to choose test inputs. Link back to the migration guide for
comparisons against the legacy implementation.
[RICE](https://doi.org/10.1145/3832277) · [RustGTC](https://doi.org/10.1145/3832783.3837531)

## 4. Formal verification and safety-critical evidence

Extend [formal-verification.md](../../formal-verification.md) with a worked
decision about which invariant warrants a proof. Cite VerusBelt for the scope
of Verus's formal model, RefinedRust for verifying selected real-world unsafe
subsystems, and C2VR for keeping legacy contracts with the code through a port.
Identify the exact function or invariant being proved and the assumptions the
proof relies on. [VerusBelt](https://doi.org/10.1145/3808325) ·
[RefinedRust case study](https://doi.org/10.1145/3839484) ·
[C2VR](https://doi.org/10.1016/j.scico.2026.103535)

Use [#40](https://github.com/kerryhatcher/rusty-dev/issues/40),
[#74](https://github.com/kerryhatcher/rusty-dev/issues/74), and
[#78](https://github.com/kerryhatcher/rusty-dev/issues/78) to review
[safety-critical.md](../../safety-critical.md) against the primary sources.
Distinguish language guarantees, recommended practices, qualified toolchains
and targets, certified library scope, and application-level evidence. Record
the applicable revision, exact scope, and source for each claim.
[Munch et al.](https://doi.org/10.1007/s11265-026-02011-x) ·
[SAE JA1020](https://doi.org/10.4271/JA1020_202603) ·
[Ferrocene qualification scope](https://public-docs.ferrocene.dev/main/safety-manual/scope.html) ·
[Ferrocene core library certification scope](https://public-docs.ferrocene.dev/main/certification/core/safety-plan/scope.html)
