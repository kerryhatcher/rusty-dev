# PRD-{NNNN}: {Short title of the product need}

<!--
There is no common standard for a PRD. This template was written for this
repository. Keep every section. If a section does not apply, keep the heading
and say why.
Write requirements as one EARS statement with one BCP 14 keyword (SHALL, not MUST).
Write all other text in ASD-STE100.
-->

- **Status:** {draft | discussion | accepted | implemented | rejected | abandoned | superseded by PRD-NNNN}
- **Author:** {name}
- **Date:** {YYYY-MM-DD when the status last changed}
- **Related:** {links to RFCs, ADRs, and issues}

The key words "MUST", "MUST NOT", "REQUIRED", "SHALL", "SHALL NOT", "SHOULD",
"SHOULD NOT", "RECOMMENDED", "NOT RECOMMENDED", "MAY", and "OPTIONAL" in this
document are to be interpreted as described in BCP 14
([RFC 2119](https://www.rfc-editor.org/rfc/rfc2119),
[RFC 8174](https://www.rfc-editor.org/rfc/rfc8174)) when, and only when, they
appear in all capitals.

## 1. Summary

{One paragraph: what this product or feature is, and for whom.}

## 2. Press release

{Optional ("working backwards"). Write the announcement of the finished product:
a title, a short description of what it does and for whom, the problem it
solves, and a quotation from a user. If the story is hard to write, the idea is
not clear yet.}

## 3. Problem

{What is wrong today? Who has the problem, and how often? Give evidence.}

## 4. Users

| User | What they need | How they use the product |
|------|----------------|--------------------------|
| {user type} | {need} | {use} |

## 5. Goals and non-goals

### Goals

- {goal}

### Non-goals

- {what this PRD does not cover}

## 6. Requirements

Write each requirement as one EARS statement with one BCP 14 keyword. Use SHALL
or SHALL NOT for a mandatory requirement. Use SHOULD, SHOULD NOT, or MAY for a
requirement that is not mandatory. Give each an identifier that does not change.

| Pattern | Form |
|---------|------|
| Ubiquitous | The `<system>` SHALL `<response>`. |
| State-driven | WHILE `<state>`, the `<system>` SHALL `<response>`. |
| Event-driven | WHEN `<trigger>`, the `<system>` SHALL `<response>`. |
| Optional feature | WHERE `<feature is included>`, the `<system>` SHALL `<response>`. |
| Unwanted behavior | IF `<condition>`, THEN the `<system>` SHALL `<response>`. |

### 6.1 Functional requirements

| ID | Requirement |
|----|-------------|
| PRD-{NNNN}-R1 | The {system} SHALL {response}. |

### 6.2 Quality requirements

{Performance, security, accessibility, reliability, and other qualities. Use a
number that a test can check.}

| ID | Requirement |
|----|-------------|
| PRD-{NNNN}-R{n} | The {system} SHALL {response, with a number}. |

## 7. Mission alignment

{Which guiding principles of docs/MISSION.md does this product follow? Does it
conflict with any? If it does, say how this PRD resolves the conflict.}

## 8. User experience

{Main flows, screens or commands, and error messages. Link the designs.}

## 9. Success measures

{How will you know that this works? Give the measure, the target, and the
date.}

## 10. Release plan

{Phases, the order, and the criteria to move to the next phase.}

## 11. Risks

| Risk | Likelihood | Effect | Reduction |
|------|------------|--------|-----------|
| {risk} | {low, medium, high} | {effect} | {action} |

## 12. Open questions

- {question, with an owner}
