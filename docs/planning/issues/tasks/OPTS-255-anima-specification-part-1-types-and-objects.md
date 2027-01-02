---
id: OPTS-255
type: task
title: "Anima specification, part 1: types and objects"
status: blocked
resolution: null
priority: medium
severity: null
milestone: M-0208
epic: OPTS-252
blocked_by: []
relates_to: [OPTS-253]
commits: []
labels: [docs]
created: 2026-12-31
updated: 2027-01-02
---

# OPTS-255: Anima specification, part 1: types and objects

| Field | Value |
| :--- | :--- |
| **Status** | blocked: done-when 1 needs the review findings that decision 0097 postpones (rules without an error code, grammar gaps) |

## Description

Write [part 1](../../../src/anima/01-types-and-objects.md) of the language specification: files, names, values, units,
types, `struct`, `trait`, `impl`, functions and ownership. The first draft exists since 2026-12-31.

## Done when

- [ ] Every rule that a compiler checks has an error code, and the grammar covers every form in the text.
  *Not done (2026-12-31):* rules without a code: a trait that demands another (`trait PowerDoor: Door`) when a struct lacks the demanded trait; the number of names in a pattern (section 1.7). Grammar gaps, in section 1.12, which is not edited here: `%` (`30 %`) is not a literal; `{name}` and `{speed:1}` in text are not described. See the report of 2026-12-31.
- [x] Every example of [ADR-0061](../../../src/adr/0061-anima-language.md) on this subject is correct Anima under the rules, or the ADR is changed.
  *Checked 2026-12-31 by reading each example against sections 1.1 to 1.11:* section 1 (`trait Door`, `struct SwingDoor`, `impl mut Door for SwingDoor`, `struct Musterbus_18`): correct; `Leaf` and `move_to` are not declared in the example and are taken as given. Section 9 `pipe` example: correct. Section 5 sentence "`immut` may be written": not an example, but contradicts this page (section 1.10 now says there is no `immut`); reported, ADR not changed. Section 9 `ask`, `else`, `try`, `fail` examples belong to part 4 and are checked there.
- [x] Every need that comes from OMSI behaviour names its source in the docs (ADR-0002).
  *Checked 2026-12-31:* part 1 contains no need that comes from OMSI behaviour; grep for "OMSI" finds only the tendency of O6 (authors' expectations), which is no behaviour. ADR-0061 section 9 "Part 1 has none" in the README holds.
- [x] A separate reader has looked for contradictions, and the points in section 1.15 are decided. (met: see the swarm note of 2027-01-02)
  *Not done:* the author has checked the contradictions in section 1.3 (unit table), 1.2 (fault bullet, money, generics), 1.5 (names) and 1.6 (index) and fixed them; a second reader has not looked yet. O4, O5 and O6 stay open.
  *Review 2026-12-31:* the second reader's review is in [anima-spec-review-2026-12-31.md](../../../dev/research/anima-spec-review-2026-12-31.md) (42 findings, two notes). The box stays open: O4 and O6 are open.

## Decision brief (2026-12-31)

Three open questions. Source for all: the review `docs/dev/research/anima-spec-review-2026-12-31.md` and the open tables in the specification.

### Q1. Lists begin at 1, or 0? (open point O6, `docs/src/anima/01-types-and-objects.md:475`)
- **a. Keep 1 and test with authors (recommended).** Benefit: matches "door 1" and OMSI authors. Cost: programmers may be surprised. Risk: off-by-one errors in ported code. The test with authors is not yet in any milestone (row O6).
- **b. Change to 0 now.** Benefit: matches common programming practice. Cost: every example changes. Risk: confusion for OMSI authors.
- **c. Allow both, chosen per list.** Benefit: covers both. Cost: a larger language. Risk: two conventions in one language.
- **Recommendation:** a. Defer until the first domain step, then run the test.
- **If the owner defers:** the text stays 1-based; no harm.
- **Owner needs:** a test with authors (time and people), or a choice now.

### Q2. Unit list for weather and heating (open point O4, line 473).
- **Recommendation:** defer. The row says "not decided in advance", and the units come with the domain steps. No owner action.

### Q3. Which of the review's findings are adopted?
The review has 42 findings: 5 High, 23 Medium, 14 Low, and 2 notes (review counts). The High findings are F-01 (module name case), F-02 (a module of the same name on an instance: replace or sit beside), F-03 (connections in variants, modules and instances), F-04 (enum case in grammar and text), F-05 (`moves` mandatory in the grammar but optional in the text) (`anima-spec-review-2026-12-31.md:42-69`). The review defines High as "the text cannot be implemented as written". I read the headers only, not each proposed wording.
- **a. Adopt all findings as proposed.** Benefit: consistent text. Cost: edits in four files and the ADR. Risk: the author's choices are overridden without a check.
- **b. Adopt the High findings, decide each by choice, defer the Medium (recommended).** Benefit: the spec becomes implementable first. Cost: a decision per High finding. Risk: low.
- **c. Reject the findings with reasons.** Cost: the contradictions stay.
- **Owner needs:** a choice for each High finding (F-01 to F-05), and a decision on the Medium findings.

## Verification note (2027-01-02, branch `agent/verify-wave7`, origin/master `9653ac3b`)

Still in-progress. Checked on master: part 1 is `docs/src/anima/01-types-and-objects.md` (`8cf00635`, `c4e2ff57`), and the second reader's review is `docs/dev/research/anima-spec-review-2026-12-31.md` (`033cd940`, 42 findings). Open:
- Done-when 1 (a code for every compiler rule, grammar covers every form): the ticket's own list of rules without a code (trait demanding another trait; pattern name count; grammar gaps in 1.12) is not shown closed on master.
- Done-when 4 (second reader; points of 1.15 decided): O4 and O6 are still **Open** in `01-types-and-objects.md` (rows at lines 473 and 475); the review's findings F-01 to F-05 (High) await the owner's choice.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: Lists begin at 1; test it with authors; see [0097](../../../decisions/0097-owner-decisions-2027-01-02-anima-editor-and-assets.md).
- **Q2.** Decision 2027-01-02: Units for weather and heating come with their domain steps; see [0097](../../../decisions/0097-owner-decisions-2027-01-02-anima-editor-and-assets.md).
- **Q3.** Decision 2027-01-02: Adopt F-01 to F-05 as listed below; the Medium findings are decided later; see [0097](../../../decisions/0097-owner-decisions-2027-01-02-anima-editor-and-assets.md).
- **F-01.** Decision 2027-01-02: Lower case with `_`; change the examples and the grammar; see [0097](../../../decisions/0097-owner-decisions-2027-01-02-anima-editor-and-assets.md).
- **F-02.** Decision 2027-01-02: It replaces the one of the type. A232 applies only to two modules on the same thing; see [0097](../../../decisions/0097-owner-decisions-2027-01-02-anima-editor-and-assets.md).
- **F-03.** Decision 2027-01-02: Add `connect` to the grammar of `variant`, `module` and `instance`; see [0097](../../../decisions/0097-owner-decisions-2027-01-02-anima-editor-and-assets.md).
- **F-04.** Decision 2027-01-02: Capitals; correct the grammar in part 3; see [0097](../../../decisions/0097-owner-decisions-2027-01-02-anima-editor-and-assets.md).
- **F-05.** Decision 2027-01-02: Optional; merge the three productions for state fields into one; see [0097](../../../decisions/0097-owner-decisions-2027-01-02-anima-editor-and-assets.md).

## Swarm note

2027-01-02 swarm b10: blocked, done-when 1 needs the review findings that decision 0097 postpones (rules without an error code, grammar gaps)

Decision 0097 postpones the Medium findings of the spec review (F-25 rules without a code, F-11 `Port` in the grammar of part 1), and those are the open part of done-when 1. Applied in the spec commit of this ticket: F-01 to F-05, O4 and O6 of section 1.15. Done-when 4: second reader in `docs/dev/research/anima-spec-review-2026-12-31.md` (`033cd940`), all points of 1.15 now carry a decision (ticked).
