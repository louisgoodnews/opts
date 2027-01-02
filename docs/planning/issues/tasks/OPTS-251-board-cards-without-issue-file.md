---
id: OPTS-251
type: task
title: "Board cards without an issue file, and when BOARD.md becomes generated"
status: blocked
resolution: null
priority: medium
severity: null
milestone: M-0182
epic: OPTS-152
blocked_by: []
relates_to: [OPTS-250]
commits: []
labels: []
created: 2026-12-31
updated: 2027-01-02
---

# OPTS-251: Board cards without an issue file, and when BOARD.md becomes generated

| Field | Value |
| :--- | :--- |
| **Status** | blocked: done-when 2 and 3 need edits in about 227 other ticket files and the owner's review of the guessed values |

## Description

The template generates `BOARD.md` from the issue files. OPTS keeps its board hand-written
([decision 0093](../../../decisions/0093-template-structure-adopted.md)), because the board holds text that is
nowhere else. Counted on 2026-12-31 in `docs/planning/BOARD.md`: 373 checklist lines, 225 of them without an
`ISS` number, 92 of these not closed. The other way round, 61 issue files are not named on the board.

Preparation done on 2026-12-31: [report](../../../dev/research/iss251-board-cards-2026-12-31.md) with every open card without an issue, every issue that the board
does not name, and 22 contradictions between board and issue files.

Until this is settled, the status of an issue stands in up to three places: the frontmatter, the **Status** row
of its table and the board line. `planning.py check` compares the first two only.

## Done when

- [ ] The open cards without an issue number are sorted: a milestone card stays a milestone, any other card gets an
      issue file with its text.
- [ ] The guessed frontmatter values are reviewed (list: `python3 scripts/planning/migrate_issues.py report`).
- [ ] The **Status** rows of the tables are removed or generated, so that a status stands in one place.
- [ ] A decision says whether `BOARD.md` becomes generated, what happens to its definitions, rules and changelog,
      and how `scripts/roadmap_audit.py` reads the board then.

## Decision brief (2026-12-31)

Two open questions. Counts from the preparation report: 373 checklist lines in `docs/planning/BOARD.md`, 225 without an `ISS` number, 92 of them open; 61 issue files not named on the board; 22 contradictions (ticket lines 23-26; `docs/dev/research/iss251-board-cards-2026-12-31.md`). The report's own counts were not re-checked by this brief.

### Q1. How are the 92 open cards without an issue number sorted?
- **a. Apply the report's proposal (recommended).** Milestone cards stay cards; every other open card gets an issue file with its text. Benefit: a clear record. Cost: new issue files and a review of guessed frontmatter. Risk: wrong priorities or milestones if the guesses are not checked.
- **b. Leave the cards without files.** Benefit: no churn. Cost: drift continues. Risk: status stays in several places.
- **c. Fix the 22 contradictions first, then sort.** Benefit: a clean starting point. Cost: more work before any progress. Risk: none.
- **Evidence:** report section 1 (92 open cards, by class M, D, I, X, ?); ticket done-when item 2 (`python3 scripts/planning/migrate_issues.py report`). I did not run that script.
- **Recommendation:** a for the non-milestone cards, after the owner reviews the guessed frontmatter values.
- **Owner needs:** review of the guessed values; a yes to the proposal.

### Q2. Does `BOARD.md` become generated from the issue files?
- **a. Keep it hand-written.** Decision 0093 says so (`docs/decisions/0093-template-structure-adopted.md:10`). Benefit: the definitions, rules and changelog stay where they are. Cost: drift. Risk: the status of an issue stands in up to three places (ticket lines 31-32); `planning.py check` compares only two.
- **b. Generate it fully from the issue files.** Benefit: one source. Cost: about 92 new issue files first; the definitions, rules and changelog must move. Risk: `scripts/roadmap_audit.py` reads the board (ticket done-when item 4); which parts of it would change is unverified.
- **c. Hybrid: keep the board hand-written, generate only the status column and counts (recommended).** Benefit: one place for status, and the text stays. Cost: a small generator. Risk: low.
- **Recommendation:** c, decided after Q1. This changes the project's bookkeeping rules, so it is the owner's call (`CLAUDE.md` section 11).
- **If the owner defers:** status stays in three places, and the drift the ticket describes continues.
- **Owner needs:** a decision among a, b and c.

## Verification note (2027-01-02, branch `agent/verify-wave6`, origin/master `7865a60a`)

Still in-progress. Checked on master: `docs/planning/BOARD.md` is generated now (header "GENERATED", commit `71df3e09`, OPTS-332), and `python3 scripts/planning/planning.py check` exits 0 (328 issues). Open:
- Decision (done-when item 4): [decision 0093](../../../decisions/0093-template-structure-adopted.md) still says "The board stays hand-written" and "`BOARD.md` becomes generated" as an open question. No decision record says the board is generated now, nor what happens to its definitions, rules and changelog, nor how `scripts/roadmap_audit.py` reads it.
- Status rows (done-when item 3): 227 issue files still carry a table `**Status**` row, so status is not in one place yet.
- Frontmatter review (done-when item 2) and the sorting of open cards without an issue (item 1) have no recorded result here; the report `docs/dev/research/iss251-board-cards-2026-12-31.md` was not re-checked.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: Apply the report's sorting: milestone cards stay, every other open card gets an issue file. Guessed values are marked for the owner; see [0098](../../../decisions/0098-owner-decisions-2027-01-02-crates-gates-and-process.md).
- **Q2.** Decision 2027-01-02: `BOARD.md` is generated. Definitions and rules come from `docs/planning/board-intro.md`; the old changelog stays in the archive; see [0098](../../../decisions/0098-owner-decisions-2027-01-02-crates-gates-and-process.md).

## Swarm note

2027-01-02 swarm b10: blocked, done-when 2 and 3 need edits in about 227 other ticket files and the owner's review of the guessed values

Decision 0098 settles that `BOARD.md` is generated, but it does not say how `scripts/roadmap_audit.py` reads the board (done-when 4). The swarm batch of this ticket may not edit other tickets.
