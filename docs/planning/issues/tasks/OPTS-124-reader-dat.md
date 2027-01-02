---
id: OPTS-124
type: task
title: "Reader for `.dat` files"
status: blocked
resolution: null
priority: low
severity: minor
milestone: null
epic: null
blocked_by: []
relates_to: []
commits: [c6c46db0, fd7d27c9, ac59a4b5]
labels: []
created: 2026-11-27
updated: 2027-01-02
---

# OPTS-124: Reader for `.dat` files

| Field | Value |
| :--- | :--- |
| **Issue** | OPTS-124 (owner decision, 2026-11-27; gives the spec-only type of OPTS-104 a crate and a reader issue) |
| **Severity** | minor (format coverage; no player-visible change yet) |
| **Milestone** | none yet; to be assigned by the owner |
| **Status** | blocked: owner sign-off of the draft spec page is open (decision 0095); reader `c6c46db0` on `master` |

## Problem

The `.dat` files (5 in the installation on 2026-11-30, of which only `helper/stars.dat` is OMSI's own; the 2026-11-27 inventory listed that one) have a spec page,
`docs/src/formats/dat.md`, but no code reads them. Status: stub page; no reader.

## Goal

A reader in `opts-omsi-dat` that parses the format into typed data. It is built on the reader
foundation of OPTS-109 (to be decided in stage 1). The owner decided to keep one crate per file type; the crate is
the home of this reader.

## Stages

1. **Research.** Confirm the layout from the installation by observation only (counts, sizes and key
   names; no copied text, ADR-0002). Record the findings on the spec page, with evidence tags.
2. **Reader.** Parse the format into typed data. Tests use self-authored fixtures. No OMSI content
   goes into the repository.
3. **Spec and metadata.** Set the spec page's status to match the code, and make its parser metadata
   name `opts-omsi-dat` (OPTS-103 covers the drifted metadata of the other pages).

## Done when

- [x] `cargo test -p opts-omsi-dat` passes with self-authored fixtures (11 tests; commit `c6c46db0`).
- [x] Every `.dat` file of the installation is either parsed without error or listed with the reason
  it was not, in the spec page (1 OMSI file parsed; 4 others listed as `NotText`).
- [x] The spec page's status line and parser metadata match the code (spec commit below).
- [x] `docs/src/architecture/crate-graph.md` shows the crate row (no consumers yet: no crate depends on it).
- [x] `python3 scripts/structure_audit.py check` exits 0.

Commits: reader `c6c46db0`; spec and tracking `docs(formats, OPTS-124): record the .dat structure and the reader`.

## Review (2026-12-24)

[Review note](../../../dev/research/review-124-2026-12-24.md): needs fixes first.

Review fixes 1, 3 and 4 applied on 2026-12-25. Fix 2 is partial: the spec now says the decimal counts of the remaining rows were not recorded; stating them needs `helper/stars.dat`.

## Decision brief (2026-12-31)

Prepared by the decision-prep pass (group 04). Nothing here is decided. Evidence: Done-when and Review (read). `review-124-2026-12-24.md` read in part: verdict "needs fixes first"; fixes 1, 3 and 4 applied 2026-12-25; fix 2 partial.

Open questions: 2.

### Q1. The decimal counts of the remaining rows: state them, or keep "not recorded"?

The spec now says the decimal counts of the other rows were not recorded; stating them needs the one OMSI-owned file, `helper/stars.dat`. The column counts in the review do not add up to the row total (review item 2).

- **(a) Keep "not recorded" and correct the column-count sentence.** Benefit: no new file read. Cost: the spec stays incomplete. Risk: none.
- **(b) The owner provides the counts by a run of the reader on `helper/stars.dat` and the agent records only the counts (not the content).** Benefit: complete. Cost: owner run. Risk: low; clean-room rule (CLAUDE.md §8) allows recording counts, not content.
- **Recommendation: (a) now; (b) if the owner wants a full spec.** **If deferred:** the spec stays partial, as it says.
- **Owner needs to provide:** for (b), the counts from the run.

### Q2. Sign off the spec page.

- **Recommendation:** sign off after the review item 2 sentence is corrected. **If deferred:** draft stays.
- **Owner needs to provide:** the sign-off.

### Decision order for this ticket
Q1 only if a full spec is wanted. Otherwise Q2.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: Keep "not recorded" and correct the column-count sentence; see [0095](../../../decisions/0095-owner-decisions-2027-01-02-formats-and-evidence.md).
- **Q2.** Open on 2027-01-02, not decided. Recommendation: Sign off after the correction; see [0095](../../../decisions/0095-owner-decisions-2027-01-02-formats-and-evidence.md).

## Blocked (2027-01-02)

2027-01-02 swarm b06: blocked, owner sign-off of the draft spec page is open (decision 0095); reader `c6c46db0` on `master`. Checked: every Done-when item is met; `dat.md` already states that the remaining decimal counts were not recorded, with the row numbers (decision 0095, Q1). What remains is the owner's sign-off (Q2).
