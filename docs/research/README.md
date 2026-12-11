# Rust research and migration evidence

This scan covers peer-reviewed publication records from April 11 through
December 11, 2026. The migration sources also include earlier work and
first-hand engineering reports. See the [proposed guide changes](proposal.md)
for how to apply the evidence in rusty-dev.

The [enterprise Rust source review](../../enterprise-rust-sources.md) records
public coding practices, deployment cases, and government procurement references.

## Archived papers

Each PDF is an unmodified copy of the linked source. The paper authors retain
copyright. The five copies below are licensed under
[CC BY 4.0](https://creativecommons.org/licenses/by/4.0/).

| Paper and authors | Original publication and download | Repository PDF |
| --- | --- | --- |
| *VerusBelt* — Travis Hance, Laila Elbeheiry, Yusuke Matsushita, Derek Dreyer | [PLDI, June 2026](https://doi.org/10.1145/3808325) · [Iris project PDF](https://iris-project.org/pdfs/2026-pldi-verusbelt.pdf) | [PDF](papers/verusbelt.pdf) |
| *Bringing Foundational Verification to Real-World Rust Code* — Lennard Gäher, Vincent Lafeychine, Sascha Kehrli, Avraham Shinnar, Wojciech Ozga, Guerney Hunt, Derek Dreyer | [OOPSLA, October 2026](https://doi.org/10.1145/3839484) · [Iris project PDF](https://iris-project.org/pdfs/2026-oopsla-refinedrust2.pdf) | [PDF](papers/refinedrust2.pdf) |
| *Safety and Security Critical Systems with Rust* — Malte Munch, Marcus Lindner, Johan Eriksson, Pawel Dzialo, Per Lindgren | [Journal of Signal Processing Systems, August 2026](https://link.springer.com/article/10.1007/s11265-026-02011-x) · [Springer PDF](https://link.springer.com/content/pdf/10.1007/s11265-026-02011-x.pdf) | [PDF](papers/safety-critical-rust.pdf) |
| *Cpp2Rust* — Lucian Popescu, Francisco Gouveia, Henrique Preto, João Silveira, Dmytro Hrybenko, José Fragoso Santos, Nuno P. Lopes | [PLDI, June 2026](https://doi.org/10.1145/3808266) · [Author-hosted PDF](https://web.tecnico.ulisboa.pt/francisco.t.gouveia/papers/cpp2rust-pldi26.pdf) | [PDF](papers/cpp2rust.pdf) |
| *&inator* — Victor Chen, Ayden Coughlin, Michael D. Bond | [PLDI, June 2026](https://doi.org/10.1145/3808270) · [Author-posted arXiv v2](https://arxiv.org/abs/2604.17261v2) · [arXiv PDF](https://arxiv.org/pdf/2604.17261v2) | [PDF, arXiv v2](papers/andinator-arxiv.pdf) |

## Additional papers

| Paper and original source | Finding | Archive status |
| --- | --- | --- |
| [*Rust Without Shortcuts*, IEEE Access](https://ieeexplore.ieee.org/abstract/document/11723159) · [Benchmark code and results](https://github.com/jpvich/rust-without-shortcuts) | Compares 14 workloads across 12 configurations and reports hardware counters. | Open access. Publisher PDF download failed. |
| [*BHBench-CR*, SoftwareX](https://doi.org/10.1016/j.softx.2026.103198) · [Software and data](https://doi.org/10.5281/zenodo.23286007) | Matched Rust and C++ solver variants separate kernel performance from end-to-end timing. | Open access. Publisher PDF download failed. |
| [*Deloxide*, Information and Software Technology](https://doi.org/10.1016/j.infsof.2026.108343) | Runtime deadlock detection and visualization, evaluated under stress testing. | Open access. Publisher PDF download failed. |
| [*RustGTC*, ASE](https://doi.org/10.1145/3832783.3837531) | Generates Rust API tests based on comments and code context. | Publisher PDF download failed. |
| [*RICE*, ISSTA](https://doi.org/10.1145/3832277) · [Conference abstract](https://conf.researchr.org/details/issta-2026/issta-2026-research-papers/186/RICE-Harnessing-LLMs-and-Historical-Issues-to-Discover-Internal-Rust-Compiler-Errors) | Reuses patterns from historical compiler failures to test newer compiler versions. | Publisher PDF download failed. |
| [*CULPA*, USENIX Security](https://www.usenix.org/conference/usenixsecurity26/presentation/chen-hung-mao) | Uses documented safety requirements for static analysis of unsafe Rust. | Redistribution permission unverified. |
| [*SafeFFI*, USENIX Security](https://www.usenix.org/conference/usenixsecurity26/presentation/braunsdorf) | Evaluates moving sanitizer checks to the boundary of safe and unsafe code. | Redistribution permission unverified. |
| [*From C to Verifiable Rust*, Science of Computer Programming](https://doi.org/10.1016/j.scico.2026.103535) | Studies migration of both ACSL-annotated C code and its contracts into Verus. | Redistribution permission unverified. |
| [*An Empirical Analysis of Rust Integration in Android Open Source Project*, FSE industry track](https://doi.org/10.1145/3803437.3805227) · [Conference record](https://conf.researchr.org/details/fse-2026/fse-2026-industry-papers/26/An-Empirical-Analysis-of-Rust-Integration-in-Android-Open-Source-Project) | Studies Rust adoption, unsafe-code comments, and residual memory-safety risk in Android. | The PDF carries a noncommercial restriction. |
| [*Translating C to Rust: Lessons from a User Study*, NDSS 2025](https://www.ndss-symposium.org/ndss-paper/translating-c-to-rust-lessons-from-a-user-study/) | Developers used different ownership designs and static abstractions when porting the same C programs. | Earlier peer-reviewed work. Redistribution permission unverified. |

## Migration reports and engineering references

| Original source | What it contributes |
| --- | --- |
| [Google: Deploying Rust in Existing Firmware Codebases](https://security.googleblog.com/2024/09/deploying-rust-in-existing-firmware.html) | Incremental adoption using interoperability, with priority given to new and security-sensitive code. |
| [Discord: Why Discord is switching from Go to Rust](https://discord.com/blog/why-discord-is-switching-from-go-to-rust) | A bounded service migration with measured tail-latency spikes and a production comparison. |
| [Cloudflare: How we built Pingora](https://blog.cloudflare.com/how-we-built-pingora-the-proxy-that-connects-cloudflare-to-the-internet/) | A proxy replacement that changed connection reuse and architecture alongside language. |
| [fish: Release updates](https://fishshell.com/blog/release-updates/) · [Fish 4.0 port retrospective](https://fishshell.com/blog/rustport/) | A shipped C++ port with temporary performance and build costs during the migration. |
| [Remacs project](https://github.com/remacs/remacs) · [EmacsConf retrospective](https://emacsconf.org/2024/talks/rust/) | An unmaintained port. The retrospective describes how coupling in core subsystems slowed incremental replacement. |
| [Cloudflare: November 18, 2025 incident](https://blog.cloudflare.com/18-november-2025-outage/) | An oversized configuration input triggered a panic in the deployed Rust proxy. |
| [Joint guidance on memory-safe roadmaps](https://www.cyber.gov.au/publication/the-case-for-memory-safe-roadmaps) | Guidance for prioritizing memory-safe adoption across existing systems. |
| [SAE JA1020](https://doi.org/10.4271/JA1020_202603) · [Ferrocene tool qualification scope](https://public-docs.ferrocene.dev/main/safety-manual/scope.html) · [Ferrocene core library certification scope](https://public-docs.ferrocene.dev/main/certification/core/safety-plan/scope.html) | Rust-specific recommended practice and separate evidence for tool qualification and library certification. Check revision and target before making claims. |
| [OpenTelemetry Rust SDK documentation](https://opentelemetry.io/docs/languages/rust/) · [Signal status](https://opentelemetry.io/status/) | Implementation references for traces, metrics, and logs. The literature scan did not identify an in-window peer-reviewed evaluation of Rust OpenTelemetry instrumentation overhead. |
