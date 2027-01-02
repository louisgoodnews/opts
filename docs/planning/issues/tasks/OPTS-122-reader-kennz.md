---
id: OPTS-122
type: task
title: "Reader for `.kennz` files"
status: blocked
resolution: null
priority: low
severity: minor
milestone: null
epic: null
blocked_by: []
relates_to: []
commits: [1c143998, f375b4a8]
labels: []
created: 2026-11-27
updated: 2027-01-02
---

# OPTS-122: Reader for `.kennz` files

| Field | Value |
| :--- | :--- |
| **Issue** | OPTS-122 (owner decision, 2026-11-27; gives the spec-only type of OPTS-104 a crate and a reader issue) |
| **Severity** | minor (format coverage; no player-visible change yet) |
| **Milestone** | none yet; to be assigned by the owner |
| **Status** | blocked: owner sign-off of the draft spec page is open (decision 0095); reader `1c143998` on `master` |

## Problem

The `.kennz` files (2 in the installation, per the 2026-11-27 inventory) have a spec page,
`docs/src/formats/kennz.md`, but no code reads them. Status: stub page; no reader.

## Goal

A reader in `opts-omsi-kennz` that parses the format into typed data. It is built on the reader
foundation of OPTS-109 (to be decided in stage 1). The owner decided to keep one crate per file type; the crate is
the home of this reader.

## Stages

1. **Research.** Confirm the layout from the installation by observation only (counts, sizes and key
   names; no copied text, ADR-0002). Record the findings on the spec page, with evidence tags.
2. **Reader.** Parse the format into typed data. Tests use self-authored fixtures. No OMSI content
   goes into the repository.
3. **Spec and metadata.** Set the spec page's status to match the code, and make its parser metadata
   name `opts-omsi-kennz` (OPTS-103 covers the drifted metadata of the other pages).

## Done when

- [x] `cargo test -p opts-omsi-kennz` passes with self-authored fixtures (`1c143998`: 9 tests).
- [x] Every `.kennz` file of the installation is either parsed without error or listed with the reason
  it was not, in the spec page (both files parse: 13 records each; see `docs/src/formats/kennz.md`).
- [x] The spec page's status line and parser metadata match the code.
- [x] `docs/src/architecture/crate-graph.md` shows the crate as a reader (no consumers yet).
- [x] `python3 scripts/structure_audit.py check` exits 0.

## Review (2026-12-24)

[Review note](../../../dev/research/review-122-2026-12-24.md): needs fixes first.

Spec fixes 1 and 2 of the review applied on 2026-12-25. The review also says a cut inside the number can parse; `record.rs` rejects it (no letter code follows), so the spec says only the letter-code case.

## Decision brief (2026-12-31)

Prepared by the decision-prep pass (group 04). Nothing here is decided. Evidence: Done-when and Review (read). `review-122-2026-12-24.md` read in part: verdict "needs fixes first"; the two spec fixes were applied 2026-12-25 (ticket line 61). The review item on "a cut inside the number can parse" is answered in the ticket: `record.rs` rejects it.

Open questions: 2.

### Q1. Is the remaining review item (a NUL byte at the start of a line) fixed?

The review's item 1 (spec line 45) asks the spec to say that a NUL at the start of a line is a `Record` error. The ticket does not say this item was applied; only fixes 1 and 2 are recorded.

- **(a) Agent checks and applies the NUL wording, if it is still missing.** Benefit: closes the review. Cost: one spec line. Risk: none.
- **Recommendation: (a).** **If deferred:** the spec is silent on one error case; nothing else changes.
- **Owner needs to provide:** nothing.

### Q2. Sign off the spec page.

- **Recommendation:** sign off after Q1. **If deferred:** draft stays.
- **Owner needs to provide:** the sign-off.

### Decision order for this ticket
Q1, then Q2.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: An agent adds the NUL wording if it is still missing; see [0095](../../../decisions/0095-owner-decisions-2027-01-02-formats-and-evidence.md).
- **Q2.** Open on 2027-01-02, not decided. Recommendation: Sign off after Q1; see [0095](../../../decisions/0095-owner-decisions-2027-01-02-formats-and-evidence.md).

## Blocked (2027-01-02)

2027-01-02 swarm b06: blocked, owner sign-off of the draft spec page is open (decision 0095); reader `1c143998` on `master`. Checked: every Done-when item is met; the NUL wording of decision 0095 (Q1) is already in `kennz.md`. What remains is the owner's sign-off (Q2).
