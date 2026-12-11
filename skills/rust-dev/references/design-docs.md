# Design Documents Reference

Rules for PRDs, RFCs, and ADRs. The full guide is
[design-docs.md](https://github.com/kerryhatcher/rusty-dev/blob/main/design-docs.md). The
templates are in [`docs/templates/`](https://github.com/kerryhatcher/rusty-dev/tree/main/docs/templates).

## Where documents live

- Keep PRDs, RFCs, ADRs, research, and roadmaps in the project wiki, not in the code repository. Keep only `README.md`, `AGENTS.md`, `CLAUDE.md`, `docs/MISSION.md`, `docs/templates/`, license and policy files, and documentation that changes with the code.
- The wiki does not exist until a person makes the first page in the GitHub web interface.
- Edit it: clone `<repo>.wiki.git` outside the working tree, pull and rebase before each push, never use a submodule, never force push.
- Names: `PRD-0001-Title-With-Dashes`, `RFC-0001-…`, `ADR-0001-…`. Use the next free number and never reuse one. Each type has an index page (`PRD-Index`, `RFC-Index`, `ADR-Index`) with status and a one-line summary. `Home` and `_Sidebar` link only to the index pages. Summaries of external sources use the prefix `Ref-`.
- In each pull request, add a `## Wiki changes` section (list each page and change, or "None"). Apply the changes right after the merge.

## Templates

- **ADR**: MADR 4.0.0 full template, every section (also the optional ones). Statuses: `proposed`, `accepted`, `rejected`, `deprecated`, `superseded by ADR-NNNN`. Never change an accepted ADR: write a new one that supersedes it. In the wiki, write the metadata as a list under the title, not YAML front matter (the wiki shows front matter as a heading). Refer to the `4.0.0` tag, not `develop`.
- **RFC**: Rust RFC template plus goals and non-goals, requirements, mission alignment, security and privacy, testing, implementation plan. Statuses: `draft`, `discussion`, `accepted`, `implemented`, `rejected`, `abandoned`, `superseded by RFC-NNNN` (based on Oxide RFD 1, with different names).
- **PRD**: summary, optional press release, problem, users, goals and non-goals, requirements, mission alignment, user experience, success measures, release plan, risks, open questions.
- Keep every section. If one does not apply, keep the heading and say why.

## Writing rules

1. Requirement keywords: BCP 14 (RFC 2119 and RFC 8174). Capitals only with the BCP 14 meaning. Each PRD and RFC includes the BCP 14 paragraph.
2. Requirement syntax: EARS. One statement and one keyword per requirement. Use SHALL and SHALL NOT for mandatory requirements, not MUST. Use SHOULD, SHOULD NOT, and MAY otherwise. Give each requirement an identifier that does not change (`PRD-0003-R2`) and link RFC requirements to the PRD requirements they implement.
3. All other text: ASD-STE100 Issue 9, except requirement statements, quoted text, cited titles, code, and identifiers.

## `AGENTS.md` and mission document

- Add a "Design documents" section to `AGENTS.md` with these rules. Keep `CLAUDE.md` to the single line `@AGENTS.md`.
- Recommend `docs/MISSION.md`: purpose, who it serves, guiding principles in priority order, and non-goals. Tell agents to read it before work and to stop and ask when a task conflicts with it.
