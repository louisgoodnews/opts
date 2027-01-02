---
id: OPTS-253
type: task
title: "Research: one definition of the content language for both compilers"
status: blocked
resolution: null
priority: medium
severity: null
milestone: M-0208
epic: OPTS-252
blocked_by: []
relates_to: [OPTS-215]
commits: []
labels: [research]
created: 2026-12-31
updated: 2027-01-02
---

# OPTS-253: Research: one definition of the content language for both compilers

| Field | Value |
| :--- | :--- |
| **Status** | blocked: the Python compiler (`src/vbl/`, `docs/vbl/`) is only on the owner's computer, and Q2 (access) is open |

## Description

Two compilers read `.vbl` today: a Python one in the project lead's vehicle building project and the Rust crate
`opts-vbl`. The project lead decided on 2026-12-31 that a written specification defines the language and that both
compilers follow it ([ADR-0061](../../../src/adr/0061-anima-language.md), "Answered by the project lead").

This task finds out what the specification and its tests must look like. It writes no compiler code.

Questions:

1. Which syntax, units, checks and standard modules does the Python compiler accept, and where does `opts-vbl` differ?
2. Which of that fits the object model of ADR-0061, and which needs a migration for existing `.vbl` files?
3. How do other languages with several implementations keep them equal: form of the grammar, conformance tests,
   editions, treatment of differences?
4. Does the Python compiler stay a full second compiler, or does it later call the Rust one?

**Access:** the vehicle building project is on the project lead's computer and not in a repository that a cloud
session can reach (checked 2026-12-31). Question 3 needs nothing from it. Questions 1, 2 and 4 need its `src/vbl/`
and `docs/vbl/`; the summaries in `docs/dev/research/` cover only a part.

## Done when

- [ ] A report in `docs/dev/research/opts-scripting/` answers the four questions, with sources and with what could not
      be verified.
- [ ] It contains a table of differences between the two compilers, each with a proposal.
- [x] It proposes the outline of the specification and the format of the conformance tests, with one worked test.
- [x] Decisions for the project lead are listed with a recommendation each.

## Progress (2027-01-01)

Report: `docs/dev/research/opts-scripting/253-content-language-definition.md`. Open: the first two Done-when items.
Question 1, 2 and 4 stay open (Python side of `src/vbl/` not readable from the cloud session). Table of differences
has the Python column still open. The ticket stays in-progress until the vehicle project is readable.

## Decision brief (2026-12-31)

Three open questions. The ticket says the vehicle building project is not reachable from a cloud session (line 37).

### Q1. Does the Python compiler stay a full second compiler, or later call the Rust one?
- **a. Full second compiler, checked by one shared conformance suite (recommended).** Benefit: the specification decides and two implementations check each other. Cost: two implementations to maintain. Risk: drift between them, which is why the suite is needed.
- **b. Python calls the Rust compiler.** Benefit: one implementation. Cost: the Python project depends on the Rust build. Risk: breakage in the vehicle project.
- **c. Python checks only a subset.** Benefit: cheap. Cost: partial. Risk: subset gaps.
- **Evidence:** ticket lines 23-25 and 31-34; `docs/src/adr/0061-anima-language.md:505-517` (the specification decides; both compilers follow it).
- **Recommendation:** a now; revisit b once the suite is stable.
- **Owner needs:** the decision.

### Q2. Does the owner give access to `src/vbl/` and `docs/vbl/` of the vehicle project?
Questions 1, 2 and 4 of the ticket need them (ticket line 39). Summaries exist only in part.
- **a. Owner copies the two folders, or a summary, where this session can read them (recommended).** Benefit: a full answer. Cost: owner time. Risk: the files must be checked for licence and clean-room status (`CLAUDE.md` section 8) before they enter the repository.
- **b. Research only question 3 and the existing summaries.** Benefit: no owner effort. Cost: questions 1, 2 and 4 stay open. Risk: migration rules are guessed.
- **Owner needs:** the files, or a no.

### Q3. Must existing `.vbl` files keep working, or does the format break at a new edition?
- **a. Migration tool for existing files.** Benefit: old files keep working. Cost: tool effort. Risk: a tool that covers all cases is hard.
- **b. Break at the new edition, as the pack edition mechanism allows (recommended).** Benefit: a clean language. Cost: old files need manual change. Risk: low if no real pack needs old syntax.
- **c. Hard break with a short note, no tool.** Benefit: cheapest. Cost: manual work for every pack. Risk: friction.
- **Evidence:** `docs/src/adr/0061-anima-language.md:358` (a pack names the language edition, so a later edition can change syntax without breaking it).
- **Recommendation:** b, with a tool only if a real pack needs it.
- **Owner needs:** the decision.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: A full second compiler in Python, checked by one shared test suite; see [0097](../../../decisions/0097-owner-decisions-2027-01-02-anima-editor-and-assets.md).
- **Q2.** Open on 2027-01-02, not decided. Recommendation: Copy the two folders, or a summary, after a licence and clean-room check; see [0097](../../../decisions/0097-owner-decisions-2027-01-02-anima-editor-and-assets.md).
- **Q3.** Decision 2027-01-02: Break at edition 2027; write a migration tool only if a real pack needs it; see [0097](../../../decisions/0097-owner-decisions-2027-01-02-anima-editor-and-assets.md).

## Decisions of 2027-01-02, round 2

Taken by the decision agent under the owner's advance authorisation, unless the line names the owner.

- **O-R1.** Decision 2027-01-02: A reserved room name for the outside air. It always exists and needs no declaration. The specification states it where it defines rooms and portals. It is no keyword of the language. See [0100](../../../decisions/0100-owner-decisions-round-2-2027-01-02.md). Follow-up: this ticket.
- **U5.** Decision 2027-01-02: Yes. An unknown unit is error A008 from edition 2027 on, in both compilers. See [0100](../../../decisions/0100-owner-decisions-round-2-2027-01-02.md). Follow-up: this ticket.

## Swarm note

2027-01-02 swarm b10: blocked, the Python compiler (`src/vbl/`, `docs/vbl/`) is only on the owner's computer, and Q2 (access) is open

Done-when 1 and 2 need the Python side. The round-2 decisions O-R1 and U5 are recorded here but not yet in the specification.
