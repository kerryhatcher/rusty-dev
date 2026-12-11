# Archived source documents

The guides cite standards and regulators by URL. Publisher pages move, retire, or
start serving bot checks, so the freely redistributable documents are also stored
here. Each file is byte-identical to the copy downloaded from the publisher; the
sha256 lets you prove it.

Rules for this directory:

- Add a document only if its licence lets this repository redistribute it. For
  US Government works that means 17 U.S.C. §105, or the notice the publisher
  prints ("not subject to copyright in the United States" in NIST publications).
- Keep the publisher's bytes. Do not re-export, re-compress, or add bookmarks.
- Name the file `publisher-document-version-date.pdf` and record it in the table.
- Paid, watermarked, or evaluation-licence documents stay out, however useful.

Retrieved 2026-12-11.

| File | Pages | Bytes | sha256 | Source |
|---|---|---|---|---|
| `niap-skpp-hr-v1.03-2007-06-29.pdf` | 182 | 1216063 | `364619961f493608fe4d17e760aa30e8700dbbc93e7dff6cf15368fa03b64a39` | https://www.niap-ccevs.org/api/file/get_public_file?file_id=10241 |
| `niap-ospp-v4.3-2022-09-27.pdf` | 64 | 2795821 | `0ce30da6e625d84cb3e848216c9efa63675be5d311a0c77595c771cf1ecb3a17` | https://www.niap-ccevs.org/api/file/get_public_file?file_id=24437 |
| `faa-ac-20-193-2024-01-08.pdf` | 18 | 651707 | `f977071a2160ce1d14e831e70bdc363c1c62ded6c76cae09201e6d936a12bc02` | https://www.faa.gov/documentLibrary/media/Advisory_Circular/AC_20-193.pdf |
| `faa-cast-32a-2016-11.pdf` | 23 | 208901 | `475ff0253a27174e23e2eb580962cd7efe4567c2ebbb89f938cbfb8130506b0a` | https://www.faa.gov/aircraft/air_cert/design_approvals/air_software/cast/cast-32a.pdf |
| `nist-sp-800-218.pdf` | 36 | 739891 | `617746e553a9e2da49bfbd4eef0dfc3094758a39b869314e4173ac36605cde22` | https://nvlpubs.nist.gov/nistpubs/SpecialPublications/NIST.SP.800-218.pdf |
| `nist-sp-800-193.pdf` | 45 | 516802 | `a07a759fe0e58f91c92d466afc9c582d1e1ff3a7cd4a04600ec7f7ff61d5bb06` | https://nvlpubs.nist.gov/nistpubs/SpecialPublications/NIST.SP.800-193.pdf |
| `nist-fips-140-3.pdf` | 11 | 310627 | `942a4f929dfbd2b4af2e4e03df7f6e6377054346afd9bee346ed0ebac5db384b` | https://nvlpubs.nist.gov/nistpubs/FIPS/NIST.FIPS.140-3.pdf |

## Why each one may sit in this repository

- **NIAP (NSA) documents.** `SKPP` and `OSPP` carry no copyright notice and are
  US Government works, so 17 U.S.C. §105 puts them in the public domain in the
  United States. SKPP is retired (sunset 2011-09-01); the copy is kept because
  the profile is cited as historical.
- **FAA documents.** `AC 20-193` and the `CAST-32A` position paper are FAA
  publications, US Government works on the same basis.
- **NIST documents.** `SP 800-218` and `SP 800-193` print "not subject to copyright
  in the United States" and ask for attribution. `FIPS 140-3` carries no such
  notice; it is a NIST publication, so the same US Government work basis applies
  (17 U.S.C. §105).

## Not archived, and why

| Document | Reason |
|---|---|
| FHS 3.0 | Both `fhs-3.0.pdf` and `fhs-3.0.html` on refspecs.linuxfoundation.org answered with an Anubis bot check on 2026-12-11. Fetch by hand and add it if its licence permits redistribution. |
| EASA AMC 20-193 | EASA copyright; the published page states no redistribution grant that covers this repository. |
| ARINC 653 (P0-4, P1-6, P2-5, P3A-3, P3B, P4, P5-1) | Paid, per-copy licensed through SAE. |
| DO-178C, DO-330, DO-332, DO-333, DO-326A/B, ED-202A/B | Paid, RTCA/EUROCAE licensed. |
| IEEE 1003.1-2024, IEEE 1003.13-2003, ISO/IEC/IEEE 9945 | Paid, IEEE/ISO licensed. |
| ISO/PAS 8926:2024, ISO/IEC 24772-1:2024, ISO 26262, ISO 21448, ISO/SAE 21434 | Paid, ISO licensed. |
| IEC 61508, IEC 62304, IEC 62443-4-1/-4-2 | Paid, IEC licensed. |
| SAE JA1020_202603 | Paid, SAE licensed. |
| MISRA C:2025 Addendum 6 | Publisher-restricted download. |
| MISRust (arXiv:2605.23490) | The arXiv licence on that preprint does not permit redistribution. |
| XDG Base Directory Specification, Open Group Base Specifications Issue 8, NIAP catalogue pages | Copyrighted HTML, not PDFs; cite the live URL. |

## Checking a copy

```sh
sha256sum -c <<'EOF'
364619961f493608fe4d17e760aa30e8700dbbc93e7dff6cf15368fa03b64a39  niap-skpp-hr-v1.03-2007-06-29.pdf
0ce30da6e625d84cb3e848216c9efa63675be5d311a0c77595c771cf1ecb3a17  niap-ospp-v4.3-2022-09-27.pdf
f977071a2160ce1d14e831e70bdc363c1c62ded6c76cae09201e6d936a12bc02  faa-ac-20-193-2024-01-08.pdf
475ff0253a27174e23e2eb580962cd7efe4567c2ebbb89f938cbfb8130506b0a  faa-cast-32a-2016-11.pdf
617746e553a9e2da49bfbd4eef0dfc3094758a39b869314e4173ac36605cde22  nist-sp-800-218.pdf
a07a759fe0e58f91c92d466afc9c582d1e1ff3a7cd4a04600ec7f7ff61d5bb06  nist-sp-800-193.pdf
942a4f929dfbd2b4af2e4e03df7f6e6377054346afd9bee346ed0ebac5db384b  nist-fips-140-3.pdf
EOF
```
