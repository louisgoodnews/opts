---
id: OPTS-111
type: task
title: "Reader for `.rra` files"
status: blocked
resolution: null
priority: low
severity: minor
milestone: null
epic: null
blocked_by: []
relates_to: []
commits: [f2b034ce]
labels: []
created: 2026-11-27
updated: 2027-01-02
---

# OPTS-111: Reader for `.rra` files

| Field | Value |
| :--- | :--- |
| **Issue** | OPTS-111 (owner decision, 2026-11-27; gives the spec-only type of OPTS-104 a crate and a reader issue) |
| **Severity** | minor (format coverage; no player-visible change yet) |
| **Milestone** | none yet; to be assigned by the owner |
| **Status** | blocked: the owner's sign-off of the spec page (decision 0095) is pending |

## Problem

The `.rra` files (36 in the installation, per the 2026-11-27 inventory) have a spec page,
`docs/src/formats/text/misc-types.md`, but no code reads them. Status: named in misc-types, which claims coverage; no reader.

## Goal

A reader in `opts-omsi-rra` that parses the format into typed data. It is built on the reader
foundation of OPTS-109 (to be decided in stage 1). The owner decided to keep one crate per file type; the crate is
the home of this reader.

## Stages

1. **Research.** Confirm the layout from the installation by observation only (counts, sizes and key
   names; no copied text, ADR-0002). Record the findings on the spec page, with evidence tags.
2. **Reader.** Parse the format into typed data. Tests use self-authored fixtures. No OMSI content
   goes into the repository.
3. **Spec and metadata.** Set the spec page's status to match the code, and make its parser metadata
   name `opts-omsi-rra` (OPTS-103 covers the drifted metadata of the other pages).

## Done when

- [x] `cargo test -p opts-omsi-rra` passes with self-authored fixtures (18 tests, `f2b034ce`).
- [x] Every `.rra` file of the installation is either parsed without error or listed with the
  reason it was not, in the spec page (74 files: 37 bitmap and 33 keyword text parsed, 4 OLE2
  listed as unsupported).
- [x] The spec page's status line and parser metadata match the code.
- [ ] `docs/src/architecture/crate-graph.md` shows the consumers of the crate: not applicable yet,
  no crate consumes `opts-omsi-rra` (the crate's own dependencies are shown there).
- [x] `python3 scripts/structure_audit.py check` exits 0.

## Review (2026-12-24)

Review note: [review-111-2026-12-24.md](../../../dev/research/review-111-2026-12-24.md). Verdict: ready for the human review.

## Decision brief (2026-12-31)

Prepared by the decision-prep pass (group 04). Nothing here is decided. Evidence: the Done-when list and the Review line in this ticket (read). `docs/dev/research/review-111-2026-12-24.md` not opened (unverified).

Open questions: 2.

### Q1. Sign off the `.rra` spec page (review verdict: "ready for the human review").

- **(a) Owner signs off now.** Benefit: the page is final. Cost: owner reading time. Risk: low; the review found no blocking point.
- **(b) Owner signs off after the other format tickets, to keep one review round.** Benefit: batch review. Cost: delay. Risk: low.
- **Recommendation: (a).** **If deferred:** the draft stays; the reader stays on `master`.
- **Owner needs to provide:** the sign-off.

### Q2. The four OLE2 files: listed as unsupported, or add an OLE2 reader?

The Done-when says 4 of 74 files are OLE2 and listed as unsupported.

- **(a) Keep them listed as unsupported.** Benefit: no new work. Cost: 4 files not read. Risk: low unless a consumer needs them.
- **(b) Write an OLE2 reader.** Benefit: full coverage. Cost: a new container parser; clean-room rules apply (ADR-0002). Risk: medium.
- **Recommendation: (a).** No crate consumes `opts-omsi-rra` yet (Done-when line 55-56). **If deferred:** the exception stays listed.
- **Owner needs to provide:** nothing, unless a needed feature depends on those 4 files.

### Decision order for this ticket
Q1. Q2 only when a consumer appears.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Open on 2027-01-02, not decided. Recommendation: Sign off now; see [0095](../../../decisions/0095-owner-decisions-2027-01-02-formats-and-evidence.md).
- **Q2.** Decision 2027-01-02: The four OLE2 files stay listed as unsupported; see [0095](../../../decisions/0095-owner-decisions-2027-01-02-formats-and-evidence.md).

## Swarm b05 (2027-01-02)

2027-01-02 swarm b05: blocked, the owner's sign-off of the spec page (decision 0095) is pending. The Done-when items are met: the crate graph lists `opts-omsi-rra` with no consumer, so that row does not apply yet. The four OLE2 files stay listed (Q2). Tests were not re-run.
