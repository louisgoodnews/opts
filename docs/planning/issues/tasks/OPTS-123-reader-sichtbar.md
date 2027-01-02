---
id: OPTS-123
type: task
title: "Reader for `.sichtbar` files"
status: blocked
resolution: null
priority: low
severity: minor
milestone: null
epic: null
blocked_by: []
relates_to: []
commits: [fed7bf18, f47eeda0, d0a53bfd]
labels: []
created: 2026-11-27
updated: 2027-01-02
---

# OPTS-123: Reader for `.sichtbar` files

| Field | Value |
| :--- | :--- |
| **Issue** | OPTS-123 (owner decision, 2026-11-27; gives the spec-only type of OPTS-104 a crate and a reader issue) |
| **Severity** | minor (format coverage; no player-visible change yet) |
| **Milestone** | none yet; to be assigned by the owner |
| **Status** | blocked: owner sign-off of the draft spec page is open (decision 0095); reader `fed7bf18` on `master` |

## Problem

The `.sichtbar` files (6 in the installation, per the 2026-11-27 inventory) have a spec page,
`docs/src/formats/sichtbar.md`, but no code reads them. Status: stub page (covers `.sichtbar` and `.unsichtbar`); no reader.

## Goal

A reader in `opts-omsi-sichtbar` that parses the format into typed data. It is built on the reader
foundation of OPTS-109 (to be decided in stage 1). The owner decided to keep one crate per file type; the crate is
the home of this reader.

## Stages

1. **Research.** Confirm the layout from the installation by observation only (counts, sizes and key
   names; no copied text, ADR-0002). Record the findings on the spec page, with evidence tags.
2. **Reader.** Parse the format into typed data. Tests use self-authored fixtures. No OMSI content
   goes into the repository.
3. **Spec and metadata.** Set the spec page's status to match the code, and make its parser metadata
   name `opts-omsi-sichtbar` (OPTS-103 covers the drifted metadata of the other pages).

## Done when

- [x] `cargo test -p opts-omsi-sichtbar` passes with self-authored fixtures (`fed7bf18`: 10 tests).
- [x] Every `.sichtbar` file of the installation is either parsed without error or listed with the reason
  it was not, in the spec page (`fed7bf18`; 6 of 6 parse; the spec page reports it).
- [x] The spec page's status line and parser metadata match the code (spec commit, see the log).
- [x] `docs/src/architecture/crate-graph.md` shows the consumers of the crate, once one exists (no consumer yet; the row lists the reader and its `opts-omsi-scan` edge; `crate_graph.py --check`: 0 differences, 2027-01-02).
- [x] `python3 scripts/structure_audit.py check` exits 0 (run 2027-01-02).

## Review (2026-12-24)

[Review note](../../../dev/research/review-123-2026-12-24.md): needs fixes first.

Spec fix 1 of the review applied on 2026-12-25. Fix 2 (the crate graph calling the crate a placeholder) was already made on `master`.

## Decision brief (2026-12-31)

Prepared by the decision-prep pass (group 04). Nothing here is decided. Evidence: Done-when and Review (read). `review-123-2026-12-24.md` read in part: verdict "needs fixes first"; spec fix 1 applied 2026-12-25 (ticket line 61); fix 2 (crate graph placeholder) was already on `master`.

Open questions: 1.

### Q1. Sign off the spec page, with the block-shape rule from the review.

The review's spec item (L41, block shape): indented lines and lines starting with `#` are comment rules that the spec should state. The ticket says fix 1 was applied, so this is likely done; the agent should confirm it before sign-off.

- **(a) Agent confirms the block-shape wording, then the owner signs off.** Benefit: clean sign-off. Cost: one check. Risk: none.
- **Recommendation: (a).** **If deferred:** draft stays.
- **Owner needs to provide:** the sign-off.

### Decision order for this ticket
Q1.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Open on 2027-01-02, not decided. Recommendation: Confirm the block-shape wording, then sign off; see [0095](../../../decisions/0095-owner-decisions-2027-01-02-formats-and-evidence.md).

## Blocked (2027-01-02)

2027-01-02 swarm b06: blocked, owner sign-off of the draft spec page is open (decision 0095); reader `fed7bf18` on `master`. Checked: the two unticked Done-when items are met (evidence above) and the block-shape wording of decision 0095 is in `sichtbar.md`. What remains is the owner's sign-off of that page (Q1).
