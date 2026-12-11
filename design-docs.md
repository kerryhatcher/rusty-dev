# Design documents

This guide gives rules for the documents that record why a project is built in a
certain way: product requirements (PRD), design proposals (RFC), and
architecture decision records (ADR). It also gives the writing rules for those
documents and the instructions that coding agents need.

The rules come from three projects that each made their own rules (`mdm`, `EEP`,
and `zorva`). The templates are in [`docs/templates/`](https://github.com/kerryhatcher/rusty-dev/tree/main/docs/templates/).

## Where the documents live

Keep PRDs, RFCs, ADRs, research reports, summaries of external sources, and
roadmaps in the GitHub wiki of the project, not in the code repository.

The wiki is a separate git repository with one branch. Every branch and
worktree of the code sees the same, latest version. The code history stays free
of planning changes.

Keep only these files in the code repository:

- `README.md`, `AGENTS.md`, and `CLAUDE.md`
- a mission document (`docs/MISSION.md`)
- the document templates (`docs/templates/`)
- license and policy files, such as `CONTRIBUTING.md` and `SECURITY.md`
- documentation that changes with the code, such as API references, code
  comments, and the documentation website

Some projects prefer ADRs in the code repository, for example in `docs/adr/`.
Both procedures work. Select one for the project and write it in `AGENTS.md`.
The rest of this guide describes the wiki procedure. For an ADR in the
repository, use the same template, the same statuses, and the same file name
rules, and keep the YAML front matter (a GitHub repository file shows it as a
table).

### Edit the wiki

1. A wiki does not exist until a person makes the first page in the GitHub web
   interface. If the clone fails with "Repository not found", ask a maintainer
   to make the `Home` page.
2. Clone it outside the working tree of the code:
   `git clone https://github.com/<owner>/<repo>.wiki.git`.
3. Add or change the Markdown pages, commit, and push. Pull and rebase before
   each push, because other agents and branches write to the same wiki.
4. Do not add the wiki as a submodule. Do not copy wiki pages into the code
   repository.
5. Never force push to the wiki.

A change to the code can make a document wrong. For example, a design changes
during the work, or an RFC becomes `implemented`. Add a section `## Wiki changes`
to the pull request. List each page and each change, or write "None". Change
the wiki right after the pull request merges, because the wiki has only one
version and it must agree with `main`. New proposals (a PRD, RFC, or ADR with
the status `draft` or `proposed`) are not code changes. Add them at any time.

### Wiki conventions

- **Page names** use hyphens for spaces, for example `RFC-0002-Check-Packs.md`.
- **Numbered documents** have a type prefix and a four-digit number: `PRD-0001-…`,
  `RFC-0001-…`, `ADR-0001-…`. Use the next free number for the type. Never use a
  number again.
- **Index pages.** Each type has one index page: `PRD-Index`, `RFC-Index`, and
  `ADR-Index`. Each index lists every document of that type in number order,
  with its status and a one-line summary. `Home.md` and `_Sidebar.md` link only
  to the index pages.
- **Reference pages** have the prefix `Ref-`. They summarize external sources.
  Keep the source files in a subfolder.
- **Links** between wiki pages use the page name without `.md`, for example
  `[RFC-0001](RFC-0001-Example-Title)`. From code, issues, and pull requests,
  use the full wiki URL.

## Templates

Make each document from its template in `docs/templates/`. Keep every section.
If a section does not apply, keep the heading and say why.

| Template | Document | Source and license |
|----------|----------|--------------------|
| [`ADR-Template.md`](https://github.com/kerryhatcher/rusty-dev/blob/main/docs/templates/ADR-Template.md) | Architecture decision record | [MADR 4.0.0](https://github.com/adr/madr/blob/4.0.0/template/adr-template.md) full template. MIT OR CC0-1.0. |
| [`RFC-Template.md`](https://github.com/kerryhatcher/rusty-dev/blob/main/docs/templates/RFC-Template.md) | Design proposal | Based on the [Rust RFC template](https://github.com/rust-lang/rfcs/blob/master/0000-template.md). MIT OR Apache-2.0. |
| [`PRD-Template.md`](https://github.com/kerryhatcher/rusty-dev/blob/main/docs/templates/PRD-Template.md) | Product requirements document | Written for this repository. No common standard exists for a PRD. |

### ADR (MADR)

Use the full MADR 4.0.0 template, with all sections, also the optional ones.
Refer to the `4.0.0` tag and not to the `develop` branch of MADR, because
`develop` has fields that the release does not have.

- Use the MADR statuses: `proposed`, `accepted`, `rejected`, `deprecated`, or
  `superseded by ADR-NNNN`.
- Do not change an accepted ADR. Write a new ADR that supersedes it, and update
  the status of the old ADR with a link to the new one.
- **Metadata as a list.** MADR puts the metadata (status, date, decision-makers,
  consulted, informed) in YAML front matter. The GitHub wiki does not hide front
  matter. It shows the opening `---` as a line and all the fields as one large
  heading (tested on a wiki page for issue #85). Thus, a wiki ADR writes the same
  fields as a list under the title.
- **File name.** MADR uses `NNNN-title-with-dashes.md`. The wiki is one flat
  folder, so use `ADR-NNNN-Title-With-Dashes.md`.

### RFC

Use the template for a design that needs discussion before the work starts. It
adds sections to the Rust RFC template: goals and non-goals, requirements,
mission alignment, security and privacy, testing, and an implementation plan.

The RFC statuses follow the lifecycle of Oxide's RFD 1
([RFD 1](https://rfd.shared.oxide.computer/rfd/0001)), with names that are
easier to understand. RFD 1 has six states. These names are not the same, so
this table shows the match.

| RFC status | Oxide RFD state |
|------------|-----------------|
| `draft` | `prediscussion` (and `ideation`) |
| `discussion` | `discussion` |
| `accepted` | `published` |
| `implemented` | `committed` |
| `rejected` | none (RFD 1 uses `abandoned`) |
| `abandoned` | `abandoned` |
| `superseded by RFC-NNNN` | none |

### PRD

The PRD template has these sections: summary, an optional press release written
as if the product is released ("working backwards"), problem, users, goals and
non-goals, requirements, mission alignment, user experience, success measures,
release plan, risks, and open questions.

## Writing rules

Each document uses three standards. Each standard has its own area.

1. **Requirement keywords: BCP 14** ([RFC 2119](https://www.rfc-editor.org/rfc/rfc2119)
   and [RFC 8174](https://www.rfc-editor.org/rfc/rfc8174)). Write MUST, MUST NOT,
   REQUIRED, SHALL, SHALL NOT, SHOULD, SHOULD NOT, RECOMMENDED, NOT RECOMMENDED,
   MAY, and OPTIONAL in capitals only with the BCP 14 meaning. Do not write these
   words in capitals for any other meaning. Each PRD and RFC has the BCP 14
   paragraph from its template.
2. **Requirement syntax: EARS** (Easy Approach to Requirements Syntax; Mavin and
   others, 2009). Write each requirement as one EARS statement with one keyword.
   For a mandatory requirement, use SHALL or SHALL NOT, as EARS does, and not
   MUST. Use SHOULD, SHOULD NOT, or MAY for a requirement that is not mandatory.
   Give each requirement an identifier that does not change, for example
   `PRD-0003-R2`. In an RFC, link each requirement to the PRD requirements that
   it implements. The EARS patterns are:

   | Pattern | Form |
   |---------|------|
   | Ubiquitous | The `<system>` SHALL `<response>`. |
   | State-driven | WHILE `<state>`, the `<system>` SHALL `<response>`. |
   | Event-driven | WHEN `<trigger>`, the `<system>` SHALL `<response>`. |
   | Optional feature | WHERE `<feature is included>`, the `<system>` SHALL `<response>`. |
   | Unwanted behavior | IF `<condition>`, THEN the `<system>` SHALL `<response>`. |
   | Complex | A combination of the patterns above. |

3. **All other text: ASD-STE100 Issue 9.** The guides in this repository already
   use it. This includes descriptions, procedures, research reports, ADRs, and the
   prose sections of PRDs and RFCs. The exceptions are requirement statements,
   quoted text, titles of cited documents, code, identifiers, and command output.

## Instructions for coding agents

Put these rules in `AGENTS.md`, so that agents find the templates, the wiki
procedure, and the writing rules. Keep `CLAUDE.md` to one line: `@AGENTS.md`. Tools
that read `CLAUDE.md` then read the same rules.

An `AGENTS.md` section:

```markdown
## Design documents

- Read docs/MISSION.md before you start work. If a task conflicts with it, stop and ask.
- Keep PRDs, RFCs, ADRs, and research in the wiki (<https://github.com/OWNER/REPO/wiki>),
  not in this repository. Clone `REPO.wiki.git` outside the working tree. Pull and
  rebase before each push. Never force push.
- Make each document from the template in docs/templates/. Keep every section.
- Number documents with the next free number. Never use a number again. Update the
  index page of the type.
- Never change an accepted ADR. Write a new ADR that supersedes it.
- Write requirements as one EARS statement with one BCP 14 keyword (SHALL, not MUST).
  Write all other text in ASD-STE100.
- In each pull request, add a `## Wiki changes` section, or write "None".
```

### Mission document

Recommend a mission document (`docs/MISSION.md`) that agents read before they
start work. It has the purpose of the project, the people it serves, the guiding
principles in priority order, and the non-goals. It also has this instruction: if a
task conflicts with the document, stop and ask. The principles give agents and
reviewers one place to check a design.

## Checklist

- [ ] The project has a wiki with a `Home` page, and `AGENTS.md` names the wiki.
- [ ] `docs/templates/` has the three templates, each with its source and license.
- [ ] Each document has a number that no other document uses, and is on its index page.
- [ ] Each accepted ADR is unchanged. A changed decision has a new ADR.
- [ ] Requirements use EARS, one BCP 14 keyword, and an identifier that does not change.
- [ ] The pull request template or `AGENTS.md` asks for a `## Wiki changes` section.

For a port or component replacement, record the rollout, compatibility checks,
and rollback criteria in the RFC. See [Migrating Existing Applications to Rust](rust-migrations.md).

## Further reading

- [MADR](https://adr.github.io/madr/)
- [Rust RFC template](https://github.com/rust-lang/rfcs/blob/master/0000-template.md)
- [Oxide RFD 1: Requests for Discussion](https://rfd.shared.oxide.computer/rfd/0001)
- [BCP 14: RFC 2119](https://www.rfc-editor.org/rfc/rfc2119) and [RFC 8174](https://www.rfc-editor.org/rfc/rfc8174)
- [Project governance](governance.md)
