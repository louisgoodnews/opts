---
id: OPTS-121
type: task
title: "Reader for `.ipr` files"
status: blocked
resolution: null
priority: low
severity: minor
milestone: null
epic: null
blocked_by: []
relates_to: []
commits: [f38bc613]
labels: []
created: 2026-11-27
updated: 2027-01-02
---

# OPTS-121: Reader for `.ipr` files

| Field | Value |
| :--- | :--- |
| **Issue** | OPTS-121 (owner decision, 2026-11-27; gives the spec-only type of OPTS-104 a crate and a reader issue) |
| **Severity** | minor (format coverage; no player-visible change yet) |
| **Milestone** | none yet; to be assigned by the owner |
| **Status** | blocked: owner sign-off of the draft spec page is open (decision 0095); reader `f38bc613` on `master` |

## Problem

The `.ipr` files (10 in the installation, per the 2026-11-27 inventory) have a spec page,
`docs/src/formats/ipr.md`, but no code reads them. Status: stub page; no reader.

## Goal

A reader in `opts-omsi-ipr` that parses the format into typed data. It is built on the reader
foundation of OPTS-109 (to be decided in stage 1). The owner decided to keep one crate per file type; the crate is
the home of this reader.

## Stages

1. **Research.** Confirm the layout from the installation by observation only (counts, sizes and key
   names; no copied text, ADR-0002). Record the findings on the spec page, with evidence tags.
2. **Reader.** Parse the format into typed data. Tests use self-authored fixtures. No OMSI content
   goes into the repository.
3. **Spec and metadata.** Set the spec page's status to match the code, and make its parser metadata
   name `opts-omsi-ipr` (OPTS-103 covers the drifted metadata of the other pages).

## Done when

- [x] `cargo test -p opts-omsi-ipr` passes with self-authored fixtures (`f38bc613`: 11 tests).
- [x] Every `.ipr` file of the installation is either parsed without error or listed with the reason
  it was not, in the spec page (10 of 10 parse; 2 are empty; 114 records; see the spec census).
- [x] The spec page's status line and parser metadata match the code (spec commit on `agent/iss121-ipr`).
- [x] `docs/src/architecture/crate-graph.md` shows the consumers of the crate, once one exists
  (no consumers yet, so the row lists none).
- [x] `python3 scripts/structure_audit.py check` exits 0 (`f38bc613`).

## Review (2026-12-24)

[Review note](../../../dev/research/review-121-2026-12-24.md): ready for the human review.

## Decision brief (2026-12-31)

Prepared by the decision-prep pass (group 04). Nothing here is decided. Evidence: Done-when and Review (read). `review-121-2026-12-24.md` named, not opened (unverified); the ticket says "ready for the human review".

Open questions: 1.

### Q1. Sign off the `.ipr` spec page.

- **(a) Owner signs off.** Benefit: page final. Cost: reading. Risk: low; the review found no blocking point.
- **Recommendation: (a).** Two of the ten installed files are empty (Done-when line 52); accept that as a recorded fact.
- **If deferred:** draft stays; reader stays on `master`.
- **Owner needs to provide:** the sign-off.

### Decision order for this ticket
Q1.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Open on 2027-01-02, not decided. Recommendation: Sign off; two of ten files being empty is a recorded fact; see [0095](../../../decisions/0095-owner-decisions-2027-01-02-formats-and-evidence.md).

## Blocked (2027-01-02)

2027-01-02 swarm b06: blocked, owner sign-off of the draft spec page is open (decision 0095); reader `f38bc613` on `master`. Checked: every Done-when item is met. What remains is the owner's sign-off of `ipr.md` (decision 0095, Q1).
