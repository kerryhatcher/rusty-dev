# Migrating Existing Applications to Rust

Record the reason for the migration and define a threshold that would justify
shipping it. Use a measured problem such as a recurring memory-safety defect,
tail latency above an objective, or an invariant that the team cannot enforce
reliably in the existing implementation.

| Scope | When it fits | Example |
| --- | --- | --- |
| Add new Rust code alongside the existing code | The existing system has stable integration points and new work carries much of the risk. | [Google firmware](https://security.googleblog.com/2024/09/deploying-rust-in-existing-firmware.html) introduced Rust through interoperability. |
| Replace a component | One library or service has a measurable problem and an independent interface. | [Discord Read States](https://discord.com/blog/why-discord-is-switching-from-go-to-rust) had recurring latency spikes. [Cloudflare Pingora](https://blog.cloudflare.com/how-we-built-pingora-the-proxy-that-connects-cloudflare-to-the-internet/) changed both language and connection reuse. |
| Port the application | A team can preserve expected behavior while moving tightly connected internals together. | [fish](https://fishshell.com/blog/rustport/) shipped its port after [intermediate performance and build costs](https://fishshell.com/blog/release-updates/). An [EmacsConf retrospective](https://emacsconf.org/2024/talks/rust/) describes how tightly coupled internals slowed Remacs. |

## Validate the migration

1. **Capture the baseline.** Record the existing behavior, performance, supported
   platforms, and deployment rollback procedure in the [RFC](design-docs.md#rfc).
   Include the work needed to maintain two implementations during the transition.
2. **Run both implementations against the same inputs.** Compare outputs, errors,
   serialized data, and externally visible side effects. Include malformed
   inputs, timeouts, cancellation, retries, and old persisted data. Record
   intentional differences in the migration contract.
3. **Define ownership across the boundary.** Specify who allocates and frees
   buffers, what callers may retain, which threads can invoke callbacks, and how
   errors cross FFI. Review unsafe wrappers and test the mixed-language boundary.
   Preserve existing contracts when code or specifications are translated.
4. **Compare release builds under load.** Use the [performance guide](performance.md)
   to compare latency, throughput, failures, CPU, and memory. Shadow requests
   only when the replay cannot duplicate writes or other side effects.
5. **Canary and exercise rollback.** Agree on error, panic and latency thresholds
   before rollout. Test unexpected configuration and oversized inputs. Confirm
   the old build can still read data written by the new build before relying on
   rollback after cutover.

[Cloudflare's FL2 incident](https://blog.cloudflare.com/18-november-2025-outage/)
illustrates why configuration failure paths need tests. An oversized feature
file triggered a panic in the replacement proxy. These public cases illustrate
tradeoffs and provide no estimate of overall rewrite success rates.

For a stateful migration, use [replayable tests and reference models](testing.md#reproduce-stateful-and-concurrent-failures)
to exercise failures and recovery across deployments.

Record the component owner, intended security or operational improvement,
remaining memory-unsafe boundaries, and progress in the migration roadmap.
Choose the scope per workload. Databento moved its market-data gateway to
Rust while retaining its existing feed handler. Shopify compared old and
new behavior against common specifications and rehearsed reversing traffic
before expanding its storefront rollout.

[Joint memory-safe roadmap guidance](https://www.cyber.gov.au/publication/the-case-for-memory-safe-roadmaps) ·
[Databento feed handler decision](https://databento.com/blog/why-we-didnt-rewrite-our-feed-handler-in-rust) ·
[Shopify storefront migration](https://shopify.engineering/rust)

## Sources

- [&inator](https://doi.org/10.1145/3808270) and the [NDSS user study](https://www.ndss-symposium.org/ndss-paper/translating-c-to-rust-lessons-from-a-user-study/) examine ownership and interfaces during translation.
- [SafeFFI](https://www.usenix.org/conference/usenixsecurity26/presentation/braunsdorf) studies sanitizer overhead at mixed-language boundaries.
- [C2VR](https://doi.org/10.1016/j.scico.2026.103535) studies translation of code and contracts.
- [Joint guidance on memory-safe roadmaps](https://www.cyber.gov.au/publication/the-case-for-memory-safe-roadmaps) covers planning and prioritization.
