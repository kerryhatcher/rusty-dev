# Safety-Critical Rust

Use this guide when Rust code is part of a product that a safety standard
covers, such as automotive, industrial, railway, or medical software. It
explains the Rust-specific guidance, the qualified toolchains, and the
verification tools that exist today. It does not replace the standard for your
sector or your assessor.

Every claim here comes from a source that was read when the guide was written.
Where a source could not be read, [Not covered yet](#not-covered-yet) lists the
gap. Check vendor claims against the vendor's current safety manual before you
rely on them.

## Where to start

1. Name the standard and the integrity level that your product needs. The
   level decides which toolchain, library subset, and evidence you can use.
2. Select a qualified toolchain, or plan the tool qualification yourself.
   Refer to [Qualified toolchains](#qualified-toolchains).
3. Select coding guidelines and decide how you enforce each one. Refer to
   [Coding guidelines for Rust](#coding-guidelines-for-rust).
4. Set up requirements traceability and verification. Refer to
   [Verification and traceability](#verification-and-traceability).
5. Apply the general controls in [Embedded applications](embedded.md),
   [Secure development](secure-development.md), and
   [Enterprise readiness](enterprise-readiness.md).

## Coding guidelines for Rust

Safety standards such as ISO 26262 require coding guidelines. Rust has no
long-established guideline set of its own, so teams map existing ones.

| Source | What it gives you | Notes |
|--------|-------------------|-------|
| [MISRA C:2025 Addendum 6](https://misra.org.uk/publications/) | MISRA's assessment of how the MISRA C guidelines apply to Rust | Listed as "MISRA C:2025 – Addendum 6 (MISRA C:2025 ADD6)". The listing gives no publication date. Read the PDF before you cite a rule. |
| [MISRust](https://arxiv.org/abs/2605.23490) (arXiv:2605.23490) | A rule-by-rule mapping of all 179 MISRA C++:2023 guidelines to Rust | Published in SAFECOMP 2026 (LNCS vol. 16868). The arXiv text is a preprint that has not been peer reviewed. The mapping is on [GitHub](https://github.com/embedded-software-laboratory/MISRust). |
| [Safety-Critical Rust Coding Guidelines](https://coding-guidelines.arewesafetycriticalyet.org/) | Coding guidelines for safety-critical Rust, developed by the Safety-Critical Rust Consortium | Published as documentation version 0.1, grouped by language area (types, ownership, concurrency, unsafety, FFI, and others), with standards matrices and a deviation-process page that is only a heading so far. Source: [rustfoundation/safety-critical-rust-coding-guidelines](https://github.com/rustfoundation/safety-critical-rust-coding-guidelines). The guideline text was not reviewed here. |
| [Ferrocene Language Specification](https://rust-lang.github.io/fls) | A document that describes aspects of the Rust language for toolchain use | Maintained in [rust-lang/fls](https://github.com/rust-lang/fls). Use it to trace a guideline to a language construct. |

### What MISRust found

The paper classifies each MISRA C++:2023 guideline by how it applies to Rust.

- 47.75 percent of the 111 guidelines that apply as-is are enforced
  automatically by the Rust language design.
- 69 guidelines are still relevant and need direct application or an
  adaptation for Rust.
- 36 of those 69 are satisfied automatically in safe Rust, and they apply
  again when the code uses `unsafe`.

Treat the second and third points as the reason to keep `unsafe` code small,
isolated, and reviewed. Refer to [Secure development](secure-development.md).
These counts apply to MISRA C++:2023. They do not tell you how many MISRA C
guidelines Rust satisfies.

## Qualified toolchains

A qualified toolchain comes with evidence for a specific compiler release.
Using a different release, or unstable features that the evidence does not
cover, can put your build outside that qualification. Ask the vendor for the
safety manual and the list of supported releases before you commit.

| Toolchain | What the vendor states | Where to check |
|-----------|-----------------------|----------------|
| [Ferrocene](https://ferrocene.dev/) | Qualified for ISO 26262 up to ASIL D (compiler) and certified to ASIL B for a subset of the `core` library. Certified to IEC 61508 SIL 2 for that `core` subset. EN 50716:2023 class T3 (railway) in the qualification plan. | [Ferrocene documentation](https://public-docs.ferrocene.dev/main/) |
| [HighTec Rust development platform](https://hightec-rt.com/products/rust-development-platform) | An LLVM-based Rust compiler, headed "ISO 26262 ASIL D Qualified", for Infineon AURIX and Arm-based STMicroelectronics Stellar microcontrollers | The vendor page. It names no certificate. |
| [GNAT Pro for Rust](https://www.adacore.com/gnat-pro-for-rust) | An industrial Rust toolchain with long-term maintenance, developed with safety certification in mind for DO-178, ISO 26262, and IEC 61508 | The vendor page names no integrity level for this product. |

Points to check against the vendor material:

- **Marketing and technical claims differ.** Ferrocene's marketing pages state
  IEC 61508 SIL 3 for the compiler and IEC 62304 Class C. The technical
  qualification plan and safety manual that were read describe IEC 61508 only
  as "class T3" and give no class for IEC 62304. Use the safety manual and your
  assessor's view, not the headline.
- **Support is not qualification.** Ferrocene states that it "supports customer
  certification efforts" toward IEC 61508 SIL 4 and DO-178C DAL C. That is a
  statement about helping your certification. It is not a qualified level.
- **Documentation status.** The Ferrocene documentation that was read carries a
  preview banner, and its qualification and safety-manual pages are marked as
  unsigned drafts. Use the signed documents that ship with your release.
- **Coverage.** AdaCore states that GNATcoverage, in its Dynamic Analysis Suite,
  supports statement, decision, and MC/DC coverage for Rust. Its Rust page also
  says that AdaCore is working with the Rust Project to bring MC/DC support back
  into `rustc`. Confirm which of these you can use for your level.

## Verification and traceability

These open-source tools are in active development. Check each tool's own
documentation for what its results can and cannot show.

| Tool | What it is |
|------|-----------|
| [Kani](https://github.com/model-checking/kani) | A model checker for Rust programs |
| [Verus](https://github.com/verus-lang/verus) | Verified Rust for low-level systems code |
| [StrictDoc](https://github.com/strictdoc-project/strictdoc) | Technical documentation and requirements management |
| [sphinx-needs](https://github.com/useblocks/sphinx-needs) | Requirements and other "needs" in Sphinx documents |
| [Doorstop](https://github.com/doorstop-dev/doorstop) | Requirements management that uses version control |

Keep requirements, tests, and code in version control, and link them in both
directions. A reviewer should be able to start from a requirement and find its
tests, or start from a test and find its requirement.

Practical rules for a certifiable core:

- Pin the exact compiler release, target triple, and library subset that your
  toolchain evidence covers. Build with `--locked`.
- Do not depend on nightly-only features in the certified core unless your
  toolchain's safety manual covers them.
- Keep `unsafe` code in small modules with a written safety argument for each
  block.
- Record the tool versions and results for each release. Refer to
  [Release automation](releases.md).

## Standards and guidance checked against publisher pages

This section lists documents whose identity and dates were checked on the
publisher's or a standards catalog's own page. It does not summarize their
requirements. Get the text from the publisher before you cite a clause.

- **SAE JA1020_202603.** "Safety and Cybersecurity Recommendations for the
  Use of the Rust Language in Critical Systems". SAE lists it as issued on
  2026-03-25, 44 pages, from the Functional Safety Committee, with the SAE
  status "Historical" (DOI 10.4271/JA1020_202603). Its text was not available
  for review.
- **ISO/PAS 8926:2024.** "Road vehicles - Functional safety - Use of
  pre-existing software architectural elements", published 2024-01-29.
- **ISO/IEC 24772-1:2024.** "Programming languages - Avoiding
  vulnerabilities in programming languages - Part 1: Language-independent
  catalogue of vulnerabilities", published 2024-10-29. The final draft names
  Ada (24772-2) and C (24772-3) language parts. It does not mention Rust. Do
  not cite it as Rust guidance.
- **FAA AC 20-148.** "Reusable Software Components" (2004-12-07).
- **Multi-core processors.** FAA AC 20-193, "Use of Multi-Core Processors"
  (2024-01-08), and EASA AMC 20-193, "Use of multi-core processors" (ED
  Decision 2022/001/R, 2022-01-26), list the same nine objectives.
  Objective `MCP_Resource_Usage_2` is reserved in both and is covered by the
  COTS-8 objective of AC/AMC 20-152A. The earlier
  CAST-32A position paper (November 2016, Rev 0) states that it is not
  official policy or guidance. The FAA's CAST page says the CAST-32A link will
  be removed after A(M)C 20-193 is published.

## Not covered yet

[Issue #40](https://github.com/kerryhatcher/rusty-dev/issues/40) tracks these
topics. They stay out of this guide until someone confirms them against the
publisher's text.

- The content of SAE JA1020, and its relation to ISO 26262 and DO-178C.
- The content of individual Safety-Critical Rust Consortium guidelines and their standards matrices.
- Sector standards: IEC 61508, ISO 26262, ISO 21448, DO-178C and its
  supplements, IEC 62304, NASA NPR 7150.2, ECSS-E-ST-40C, and ASPICE 4.0.
- The exact content of MISRA C:2025 Addendum 6 and its split between safe and
  `unsafe` Rust.

## Evidence for a specific project

For NASA work, confirm software classification, assurance responsibilities,
and toolchain acceptance with the project before selecting verification methods.
For an aviation supplier project, obtain the program's tooling and acceptance
requirements before relying on a tool qualification claim. Record the exact
release, target, and library scope covered by the evidence.

[NASA software engineering and assurance requirements](https://www.nasa.gov/intelligent-systems-division/software-management-office/nasa-software-engineering-procedural-requirements-standards-and-related-resources/) ·
[Enterprise Rust source review](enterprise-rust-sources.md)

Record the sector standard, revision, and applicable requirements. For each
toolchain claim, record the release, target, library scope, and conditions
from its qualification or certification documentation. Maintain separate
application evidence for requirements, hazards, verification, and residual
risk. Use the research to identify validation questions for hosted and
bare-metal systems. Verify requirements against the applicable publisher text.

[Munch et al.](https://doi.org/10.1007/s11265-026-02011-x) ·
[SAE JA1020_202603](https://doi.org/10.4271/JA1020_202603) ·
[Ferrocene qualification scope](https://public-docs.ferrocene.dev/main/safety-manual/scope.html) ·
[Ferrocene core library certification scope](https://public-docs.ferrocene.dev/main/certification/core/safety-plan/scope.html)

## Further reading

- [MISRust: Mapping MISRA-C++ Coding Guidelines to the Rust Programming Language](https://arxiv.org/abs/2605.23490)
- [Ferrocene documentation](https://public-docs.ferrocene.dev/main/)
- [Ferrocene Language Specification](https://rust-lang.github.io/fls)
- [Embedded applications](embedded.md)
- [Enterprise readiness](enterprise-readiness.md)
