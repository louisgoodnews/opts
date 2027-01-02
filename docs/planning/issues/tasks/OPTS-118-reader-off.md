---
id: OPTS-118
type: task
title: "Reader for `.off` files"
status: blocked
resolution: null
priority: low
severity: minor
milestone: null
epic: null
blocked_by: []
relates_to: []
commits: [e131497a, ea94eddb]
labels: []
created: 2026-11-27
updated: 2027-01-02
---

# OPTS-118: Reader for `.off` files

| Field | Value |
| :--- | :--- |
| **Issue** | OPTS-118 (owner decision, 2026-11-27; gives the spec-only type of OPTS-104 a crate and a reader issue) |
| **Severity** | minor (format coverage; no player-visible change yet) |
| **Milestone** | none yet; to be assigned by the owner |
| **Status** | blocked: owner sign-off of the draft spec page is open (decision 0095); reader `e131497a` on `master` |

## Problem

The `.off` files (7 on disk on 2026-11-29: 5 `werbungen_originale.off` and 2 `testanstrich.cti.off`; the
2026-11-27 inventory said 5) have a spec page, `docs/src/formats/off.md`. Before this issue no code read them.

## Goal

A reader in `opts-omsi-off` that parses the format into typed data. It is built on the reader
foundation of OPTS-109 (to be decided in stage 1). The owner decided to keep one crate per file type; the crate is
the home of this reader.

## Stages

1. **Research.** Confirm the layout from the installation by observation only (counts, sizes and key
   names; no copied text, ADR-0002). Record the findings on the spec page, with evidence tags.
2. **Reader.** Parse the format into typed data. Tests use self-authored fixtures. No OMSI content
   goes into the repository.
3. **Spec and metadata.** Set the spec page's status to match the code, and make its parser metadata
   name `opts-omsi-off` (OPTS-103 covers the drifted metadata of the other pages).

## Done when

- [x] `cargo test -p opts-omsi-off` passes with self-authored fixtures (`e131497a`: 14 tests).
- [x] Every `.off` file of the installation is either parsed without error or listed with the reason
  it was not, in the spec page (all 7 parse; 42 items; see the spec's installation sample).
- [x] The spec page's status line and parser metadata match the code (draft 🟡, `opts-omsi-off::parse`).
- [x] `docs/src/architecture/crate-graph.md` shows the consumers of the crate, once one exists (no consumer yet; dependency on `opts-omsi-scan` recorded).
- [x] `python3 scripts/structure_audit.py check` exits 0.

## Log

- 2026-11-29: reader `opts-omsi-off` (keyword-block on `opts-omsi-scan`), tests, spec draft. Code: `e131497a`. Spec and this page: `c0f432f5`, on `master`.

## Research (2026-12-24)

[Research note](../../../dev/research/iss118-2026-12-24.md). The reader and its tests exist (`e131497a`; 14 test attributes, not run). The crate-graph diagram and table still call the crate a placeholder or planned, and the file count differs (5 vs 7).

## Review (2026-12-24)

Review note: [review-118-2026-12-24.md](../../../dev/research/review-118-2026-12-24.md). Verdict: needs fixes first.

Review fixes applied on 2026-12-25: the branch reference is replaced by the commits, and the file count is 7 (2026-11-29) in the spec, this issue and the crate graph. The graph no longer calls the crate a placeholder.

## Decision brief (2026-12-31)

Prepared by the decision-prep pass (group 04). Nothing here is decided. Evidence: Review section and Log (read). `docs/dev/research/review-118-2026-12-24.md` read in part: four fixes; the "Review fixes applied on 2026-12-25" line in this ticket says the branch reference and file count are fixed.

Open questions: 1.

### Q1. Sign off the `.off` spec page after the 2026-12-25 fixes?

The review's fixes are recorded as applied (file count 7, branch reference replaced, crate graph no longer a placeholder). No open content question remains in the ticket.

- **(a) Owner signs off.** Benefit: the page is final. Cost: reading. Risk: low.
- **(b) Agent re-runs the review against the current spec first.** Benefit: confirms the fixes. Cost: one pass. Risk: none.
- **Recommendation: (b) then (a)**, because the review verdict in the ticket is still "needs fixes first" and the ticket does not say it was re-run. **If deferred:** draft stays; reader stays on `master`.
- **Owner needs to provide:** the sign-off.

### Decision order for this ticket
Q1.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: An agent repeats the review first. The sign-off stays with the owner; see [0095](../../../decisions/0095-owner-decisions-2027-01-02-formats-and-evidence.md).

## Blocked (2027-01-02)

2027-01-02 swarm b06: blocked, owner sign-off of the draft spec page is open (decision 0095); reader `e131497a` on `master`. Checked: the reader and every Done-when item are on `master`; what remains is the owner's sign-off of `off.md` (decision 0095, Q1). The repeat review that the decision asks for first is done (desk review against the code, no build): the 2026-12-24 fixes are applied (commit references, file count 7, crate graph), the code is unchanged apart from the ticket-key rename, and `tests/parse.rs` holds 14 tests. One new finding, now written in the spec: the reader does not check the keyword name, so any column-0 keyword block is read as an item (no effect on the installed files).
