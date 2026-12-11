# Enterprise Rust Sources

These public sources cover Rust coding practice, production adoption, software
assurance, and procurement. Apply coding guidance in the context of the
project. Check the applicable revision and the contract before turning a
policy, regulation, or technical standard into a release requirement.

## Rust style and engineering guidance

| Source | Scope and use |
| --- | --- |
| [Rust Project Style Guide](https://doc.rust-lang.org/style-guide/) and [Rust API Guidelines checklist](https://rust-lang.github.io/api-guidelines/checklist.html) | Use upstream style for formatting and the API checklist for naming, interoperability, documentation, and compatibility review. |
| [Cargo `rust-version` reference](https://doc.rust-lang.org/cargo/reference/rust-version.html) | Declare and test the minimum supported Rust version when downstream users rely on it. |
| [Microsoft Pragmatic Rust Guidelines](https://microsoft.github.io/rust-guidelines/) and [Azure SDK Rust guidelines](https://azure.github.io/azure-sdk/rust_introduction.html) | Microsoft publishes general guidance on public APIs, applications, FFI, correctness, and performance. Azure's SDK rules apply to its client libraries and engineering system. |
| [Google Rust Style Guide](https://google.github.io/styleguide/rustguide.html) and [Chromium Rust Style Guide](https://chromium.googlesource.com/chromium/src/+/main/styleguide/rust/rust.md) | Google covers module layout, imports, ownership, API conventions, and unsafe contracts. Check the scope of Chromium-specific conventions before borrowing them. |
| [ANSSI programming rules for secure Rust](https://messervices.cyber.gouv.fr/guides/en-4737) and [maintained Secure Rust Guidelines](https://anssi-fr.github.io/rust-guide/) | French national cybersecurity agency guidance on toolchain, dependencies, unsafe code, FFI, and secure language use. Record which edition or revision a project adopts. |
| [Linux kernel Rust coding guidelines](https://www.kernel.org/doc/html/latest/rust/coding-guidelines.html) | Project-specific rules for writing and documenting Rust in the kernel. |
| [Ubuntu Rust packaging FAQ](https://ubuntu.com/project/docs/maintainers/niche-package-maintenance/rustc/rust-packaging-faq/), [Ubuntu MIR Rust policy](https://ubuntu.com/project/docs/MIR/mir-rust/), and [Canonical Rust support](https://ubuntu.com/toolchains/rust) | Ubuntu packages targeting `main` vendor dependencies under the Main Inclusion Review policy. Canonical separately documents its supported toolchains. |
| [Red Hat Rust Toolset documentation](https://docs.redhat.com/en/documentation/red_hat_developer_tools/1/) and [Fedora Rust packaging guidelines](https://docs.fedoraproject.org/en-US/packaging-guidelines/Rust/) | RHEL toolset documentation is versioned. Fedora separately documents source packaging. A [Fedora package review](https://bugzilla.redhat.com/show_bug.cgi?format=multiple&id=2415364) shows how reviewers check bundled-crate declarations. |
| [Mozilla Firefox Rust build documentation](https://firefox-source-docs.mozilla.org/build/buildsystem/rust.html) and [Mozilla Application Services dependency management](https://mozilla.github.io/application-services/book/dependency-management.html) | Firefox vendors and vets third-party crates. Application Services documents a lockfile-based workflow. The build, review, and patch model can differ across projects in one organization. |

## Adoption and production evidence

| Organization and source | Lesson |
| --- | --- |
| Meta's [supported server-side languages](https://engineering.fb.com/2022/07/27/developer-tools/programming-languages-endorsed-for-server-side-use-at-meta/) and [Rust adoption history](https://engineering.fb.com/2021/04/29/developer-tools/rust/) | Meta endorses Rust for performance-sensitive back ends and recommends it for CLI tools. Language support includes development tools, shared libraries, builds, deployment, debugging, and interoperability. |
| Google's [memory-safety strategy](https://security.googleblog.com/2024/03/secure-by-design-googles-perspective-on.html) and [Rust in existing firmware](https://security.googleblog.com/2024/09/deploying-rust-in-existing-firmware.html) | Prioritize new development and exposed components. Account for the mixed-language boundary throughout the migration. |
| AWS's [Rust adoption overview](https://aws.amazon.com/blogs/opensource/why-aws-loves-rust-and-how-wed-like-to-help/), [Firecracker contribution guide](https://github.com/firecracker-microvm/firecracker/blob/main/CONTRIBUTING.md), [S3 ShardStore paper](https://www.amazon.science/publications/using-lightweight-formal-methods-to-validate-a-key-value-storage-node-in-amazon-s3), and [S3 Express validation paper](https://www.amazon.science/publications/validating-a-high-performance-cloud-object-store-with-lightweight-formal-methods) | The S3 case studies describe reference models, concurrency checks, failure injection, and long-running canaries. Firecracker's rules are specific to that project. |
| Cloudflare's [Pingora design](https://blog.cloudflare.com/how-we-built-pingora-the-proxy-that-connects-cloudflare-to-the-internet/) and [Pingora incident write-up](https://blog.cloudflare.com/resolving-a-request-smuggling-vulnerability-in-pingora/) | Cloudflare reported about 70% lower CPU use and 67% lower memory use at the same traffic load after changing the proxy architecture, including connection reuse. The incident shows why protocol checks must cover cache hits and other alternate paths. |
| Shopify's [systems programming adoption](https://shopify.engineering/shopify-rust-systems-programming), [YJIT port](https://shopify.engineering/porting-yjit-ruby-compiler-to-rust), and [storefront renderer rewrite](https://shopify.engineering/rust) | Shopify ported a compiler component and a production commerce path. For the storefront renderer, it compared both implementations against shared specifications and rehearsed traffic failover before shifting large cohorts. |
| Dropbox's [sync engine rewrite](https://dropbox.tech/infrastructure/rewriting-the-heart-of-our-sync-engine) and [sync testing](https://dropbox.tech/infrastructure/-testing-our-new-sync-engine) | Dropbox records the random seed and commit for failed sync tests so an engineer can replay the same scheduling and network failures. |
| Samsung's [SmartThings Rule Engine](https://developer.samsung.com/smartthings/blog/en/2021/10/21/accelerating-home-automation-at-smartthings-with-rule-engine) | Samsung reused the rule execution code across cloud services and embedded hubs while giving each environment its own I/O layer. |
| Databento's [real-time market gateway](https://databento.com/blog/live-subscription-gateway-rust/) and [feed handler decision](https://databento.com/blog/why-we-didnt-rewrite-our-feed-handler-in-rust) | A financial market-data provider used Rust for one workload and kept its existing feed handler. Evaluate components against their own latency and migration constraints. |
| [Lockheed Martin secure aviation design guidance](https://www.lockheedmartin.com/content/dam/lockheed-martin/general/suppliers/fsad/The%20Fundamentals%20of%20Secure%20Aviation%20Design%20Version%201.12%20PIRA%20Approved.pdf) | This is supplier aviation security guidance. The public review did not verify a Lockheed Martin Rust coding standard or enterprise-wide adoption policy. |

The review also looked for public first-party Rust engineering guidance or
production case studies from **The Coca-Cola Company, Delta Air Lines, Nasdaq,
and Dow Inc.** It did not verify comparable evidence for those companies.
[Delta Lake's Rust project](https://github.com/delta-io/delta-rs) is a data
infrastructure project, and a crate named `nasdaq` does not establish usage
by the exchange operator.

## Public-sector and international references

| Authority | Source and scope |
| --- | --- |
| NIST | [SSDF v1.1 final](https://csrc.nist.gov/pubs/sp/800/218/final) supplies a lifecycle and procurement vocabulary. NIST identifies [SSDF v1.2](https://csrc.nist.gov/pubs/sp/800/218/r1/ipd) as an initial public draft. |
| CISA and NSA | [The Case for Memory Safe Roadmaps](https://www.cisa.gov/sites/default/files/2023-12/The-Case-for-Memory-Safe-Roadmaps-508c.pdf) and [Memory Safe Languages](https://media.defense.gov/2025/Jun/23/2003742198/-1/-1/1/CSI_MEMORY_SAFE_LANGUAGES_REDUCING_VULNERABILITIES_IN_MODERN_SOFTWARE_DEVELOPMENT.PDF) recommend planning and prioritizing a move to memory-safe development. See also the [ASD copy of the joint roadmap](https://www.cyber.gov.au/publication/the-case-for-memory-safe-roadmaps) and [NSA publication announcement](https://www.nsa.gov/Press-Room/Press-Releases-Statements/Press-Release-View/Article/4223298/nsa-and-cisa-release-csi-highlighting-importance-of-memory-safe-languages-in-so/). |
| U.S. DoD | [DoDI 5000.87](https://www.esd.whs.mil/Portals/54/Documents/DD/issuances/dodi/500087p.pdf) describes the Software Acquisition Pathway. Verify approved tools and acceptance criteria with the program. |
| NASA | [NASA software engineering and assurance references](https://www.nasa.gov/intelligent-systems-division/software-management-office/nasa-software-engineering-procedural-requirements-standards-and-related-resources/) point to NPR 7150.2 and NASA-STD-8739.8. [NASA's software assurance site](https://sma.nasa.gov/sma-disciplines/software-assurance-and-software-safety) explains the assurance discipline. Applicability depends on the project and software classification. |
| New York State and New York City | New York State publishes its [secure development lifecycle standard](https://its.ny.gov/secure-system-development-life-cycle). A [state procurement example](https://gaming.ny.gov/system/files/documents/2024/08/c202104-banking-rfp_full-rfp_0.pdf#page=32) incorporates lifecycle, coding, and configuration standards. NYC separately publishes its [citywide application security policy](https://www.nyc.gov/assets/oti/downloads/pdf/vendor-resources/citywide-application-security-p-as-01.pdf). |
| California and GovRAMP | [California SIMM 5300](https://www.cdt.ca.gov/policy/simm/simm-5300/) catalogs state information security requirements. [GovRAMP participating organizations](https://govramp.org/participating-government-organizations) identifies governments using its cloud assurance framework. Check the solicitation for applicability. |
| NATO and NCIA | [NATO Interoperability Standards and Profiles](https://nhqc3s.hq.nato.int/apps/architecture/nisp/pdf/NISP-Vol1-v15-release.pdf), [NCIA procurement terms](https://www.ncia.nato.int/business/procurement/documents-resources/terms-conditions), and [NATO Community Development Licence](https://www.ncia.nato.int/downloads/NCoDe_Licence_V1.0.pdf) address interoperability, acquisition, and software licensing respectively. If the program uses NCoDe, check contribution and distribution terms before planning any external release. The public review did not verify a NATO-wide Rust mandate or coding standard. |
| UK and Australia | The UK NCSC [Software Security Code of Practice](https://www.ncsc.gov.uk/section/software-security-code-of-practice/overview) and ASD [software development guidelines](https://www.cyber.gov.au/ism/2026-09/guidelines-for-software-development) cover broader secure development and delivery. |
| European Union | [Regulation (EU) 2024/2847, the Cyber Resilience Act](https://eur-lex.europa.eu/eli/reg/2024/2847/oj/eng), sets cybersecurity and vulnerability-handling obligations for products within scope. The [European Commission summary](https://digital-strategy.ec.europa.eu/en/policies/cra-summary) explains the regulation’s structure and links to the annexes. |
| ISO/IEC and IEEE | [ISO/IEC/IEEE 12207:2026](https://www.iso.org/standard/90219.html) defines software lifecycle processes. [ISO/IEC 27034-1](https://www.iso.org/standard/44378.html) covers application-security concepts. These links are publisher summaries. |
| Ferrocene | The [safety manual](https://public-docs.ferrocene.dev/main/safety-manual/scope.html) defines tool qualification scope. The [certified subset](https://public-docs.ferrocene.dev/main/safety-manual/core/subset.html) documents library coverage separately. Verify the release, target, library subset, and standard against the project approval. |

## Review limits

Some publisher URLs returned access errors or redirects. The review used
available official copies, indexed excerpts, or publisher summaries for
those entries. Use the complete applicable text for any contract or
qualification decision.

## Apply the research

Use [Code quality](code-quality.md) and [Secure development](secure-development.md)
for coding and review rules. Use [Enterprise readiness](enterprise-readiness.md)
to assign owners and record contract evidence. Use [Supply chain](supply-chain.md)
and [Packaging](packaging.md) for dependency and distribution controls.
Use [Rust migrations](rust-migrations.md) for adoption decisions and
[Safety-critical Rust](safety-critical.md) for program assurance.
