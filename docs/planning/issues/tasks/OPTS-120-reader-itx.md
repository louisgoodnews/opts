---
id: OPTS-120
type: task
title: "Reader for `.itx` files"
status: blocked
resolution: null
priority: low
severity: minor
milestone: null
epic: null
blocked_by: []
relates_to: []
commits: [475545d2, 7b36690c]
labels: []
created: 2026-11-27
updated: 2027-01-02
---

# OPTS-120: Reader for `.itx` files

| Field | Value |
| :--- | :--- |
| **Issue** | OPTS-120 (owner decision, 2026-11-27; gives the spec-only type of OPTS-104 a crate and a reader issue) |
| **Severity** | minor (format coverage; no player-visible change yet) |
| **Milestone** | none yet; to be assigned by the owner |
| **Status** | blocked: owner sign-off of the draft spec page is open (decision 0095); reader `475545d2` on `master` |

## Problem

The `.itx` files (10 in the installation, per the 2026-11-27 inventory) had a spec page,
`docs/src/formats/itx.md`, but no code read them. Now: reader in `opts-omsi-itx` (commit `475545d2`).

## Goal

A reader in `opts-omsi-itx` that parses the format into typed data. It is built on the reader
foundation of OPTS-109 (to be decided in stage 1). The owner decided to keep one crate per file type; the crate is
the home of this reader.

## Stages

1. **Research.** Confirm the layout from the installation by observation only (counts, sizes and key
   names; no copied text, ADR-0002). Record the findings on the spec page, with evidence tags.
2. **Reader.** Parse the format into typed data. Tests use self-authored fixtures. No OMSI content
   goes into the repository.
3. **Spec and metadata.** Set the spec page's status to match the code, and make its parser metadata
   name `opts-omsi-itx` (OPTS-103 covers the drifted metadata of the other pages).

## Done when

- [x] `cargo test -p opts-omsi-itx` passes with self-authored fixtures (9 tests, commit `475545d2`).
- [x] Every `.itx` file of the installation is either parsed without error or listed with the reason
  it was not, in the spec page (all 10 parse; 126 entries; recorded in `docs/src/formats/itx.md`).
- [x] The spec page's status line and parser metadata match the code (status 🟡 Draft; parser `opts-omsi-itx`).
- [x] `docs/src/architecture/crate-graph.md` shows the consumers of the crate: none yet (no consumer crate exists; `crate_graph.py --check` reports 0 differences).
- [x] `python3 scripts/structure_audit.py check` exits 0.

## Review (2026-12-24)

[Review note](../../../dev/research/review-120-2026-12-24.md): needs fixes first (the spec page has a wrong `BadPath` rule for an empty destination, a wrong "cut mid-entry" claim, and a file count that reads as 11).

## Decision brief (2026-12-31)

Prepared by the decision-prep pass (group 04). Nothing here is decided. Evidence: Review section (read). `docs/dev/research/review-120-2026-12-24.md` read in part: verdict "needs fixes first", three contradictions on the spec page (line 63 empty destination, line 62 "cut off mid-entry", line 6 file count that reads as 11).

Open questions: 2.

### Q1. Apply the three spec corrections before the owner signs off?

- **(a) Agent applies the three corrections to the spec (the reader is not changed), then owner signs off.** Benefit: the spec matches the code the review checked. Cost: one pass. Risk: none.
- **(b) Owner signs off now and the corrections follow.** Benefit: faster. Cost: a known-wrong rule in a "final" page. Risk: medium, since the `BadPath` rule is a behaviour claim.
- **Recommendation: (a).** **If deferred:** the spec stays wrong on an error rule (empty destination) until then.
- **Owner needs to provide:** nothing for (a); the sign-off afterwards.

### Q2. Crate-graph `placeholder` note for `opts-omsi-itx`.

The ticket says `crate_graph.py --check` reports 0 differences; the Done-when item about consumers is ticked. Nothing is open here beyond Q1.

- **Recommendation:** no decision needed. **If deferred:** nothing changes.
- **Owner needs to provide:** nothing.

### Decision order for this ticket
Q1.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: An agent applies the three corrections first. The sign-off stays with the owner; see [0095](../../../decisions/0095-owner-decisions-2027-01-02-formats-and-evidence.md).
- **Q2.** Decision 2027-01-02: The `placeholder` note stays; see [0095](../../../decisions/0095-owner-decisions-2027-01-02-formats-and-evidence.md).

## Blocked (2027-01-02)

2027-01-02 swarm b06: blocked, owner sign-off of the draft spec page is open (decision 0095); reader `475545d2` on `master`. Checked: every Done-when item is met; the three corrections of decision 0095 (empty destination is `MissingPath`, the cut inside a destination line, the file count) are already in `itx.md`. What remains is the owner's sign-off.
