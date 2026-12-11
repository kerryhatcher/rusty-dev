# Document templates

These templates are for the design documents of a project. The documents that you
make from them go in the project wiki. The templates stay in the code
repository, so that they change with the rules in `AGENTS.md`. The rules are in
[Design documents](https://github.com/kerryhatcher/rusty-dev/blob/main/design-docs.md).

| Template | Document type | Wiki page name |
|----------|---------------|----------------|
| [PRD-Template.md](PRD-Template.md) | Product requirements document | `PRD-NNNN-Title-With-Dashes` |
| [RFC-Template.md](RFC-Template.md) | Design proposal | `RFC-NNNN-Title-With-Dashes` |
| [ADR-Template.md](ADR-Template.md) | Architecture decision record (MADR 4.0.0, full) | `ADR-NNNN-Title-With-Dashes` |

To make a new document:

1. Find the next free number on the index page of the type (`PRD-Index`,
   `RFC-Index`, or `ADR-Index`).
2. Copy the template into the wiki clone, with the new page name.
3. Write the document. Follow the writing rules in the guide.
4. Add the document to the index page of its type.

## Sources and licenses

- `ADR-Template.md` is the full template of
  [MADR 4.0.0](https://github.com/adr/madr/blob/4.0.0/template/adr-template.md),
  with one change: the metadata is a list under the title, not YAML front
  matter, because the GitHub wiki shows front matter as a heading. MADR is
  licensed under MIT OR CC0-1.0.
- `RFC-Template.md` follows the section order of the
  [Rust RFC template](https://github.com/rust-lang/rfcs/blob/master/0000-template.md)
  (MIT OR Apache-2.0) and adds sections.
- `PRD-Template.md` was written for this repository. Its requirement syntax uses
  EARS (Easy Approach to Requirements Syntax) and the BCP 14 keywords
  ([RFC 2119](https://www.rfc-editor.org/rfc/rfc2119),
  [RFC 8174](https://www.rfc-editor.org/rfc/rfc8174)). The press release in section 2
  is the "working backwards" method.
