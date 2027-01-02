---
id: OPTS-119
type: task
title: "Reader for `.xsli` files"
status: blocked
resolution: null
priority: low
severity: minor
milestone: null
epic: null
blocked_by: []
relates_to: []
commits: [2df4f6df, 7b36690c]
labels: []
created: 2026-11-27
updated: 2027-01-02
---

# OPTS-119: Reader for `.xsli` files

| Field | Value |
| :--- | :--- |
| **Issue** | OPTS-119 (owner decision, 2026-11-27; gives the spec-only type of OPTS-104 a crate and a reader issue) |
| **Severity** | minor (format coverage; no player-visible change yet) |
| **Milestone** | none yet; to be assigned by the owner |
| **Status** | blocked: owner sign-off of the draft spec page is open (decision 0095); reader `2df4f6df` on `master` |

## Problem

The `.xsli` files (5 in the installation, per the 2026-11-27 inventory) have a spec page,
`docs/src/formats/xsli.md`, but no code reads them. Status before this issue: stub page; no reader.

## Finding (stage 1)

The files are XML documents (root `SplineProject`, UTF-8, CRLF), not keyword-block text and not a
variant of the `.sli` grammar. The reader therefore has its own small strict XML reader inside
`opts-omsi-xsli`; neither `opts-omsi-scenery` (`.sli`) nor `opts-omsi-scan` is reused.

## Goal

A reader in `opts-omsi-xsli` that parses the format into typed data. It is built on the reader
foundation of OPTS-109 (to be decided in stage 1). The owner decided to keep one crate per file type; the crate is
the home of this reader.

## Stages

1. **Research.** Confirm the layout from the installation by observation only (counts, sizes and key
   names; no copied text, ADR-0002). Record the findings on the spec page, with evidence tags.
2. **Reader.** Parse the format into typed data. Tests use self-authored fixtures. No OMSI content
   goes into the repository.
3. **Spec and metadata.** Set the spec page's status to match the code, and make its parser metadata
   name `opts-omsi-xsli` (OPTS-103 covers the drifted metadata of the other pages).

## Done when

- [x] `cargo test -p opts-omsi-xsli` passes with self-authored fixtures (commit `2df4f6df`: 13 tests).
- [x] Every `.xsli` file of the installation is either parsed without error or listed with the reason
  it was not, in the spec page (5 of 5 parse; `docs/src/formats/xsli.md`).
- [x] The spec page's status line and parser metadata match the code (docs commit after `2df4f6df`).
- [x] `docs/src/architecture/crate-graph.md` shows the crate row (no consumers yet; its own row is updated).
- [x] `python3 scripts/structure_audit.py check` exits 0.

## Research (2026-12-24)

[Research note](../../../dev/research/iss119-2026-12-24.md). The reader exists (`2df4f6df`; 13 test attributes, not run) and matches the XML finding. The crate-graph table row at line 492 still says placeholder.

## Review (2026-12-24)

[Review note](../../../dev/research/review-119-2026-12-24.md): needs fixes first (the spec page says "no dependency"; the reader depends on `thiserror`).

## Decision brief (2026-12-31)

Prepared by the decision-prep pass (group 04). Nothing here is decided. Evidence: the Finding and Review sections (read); `review-119-2026-12-24.md` verdict "needs fixes first" (read in part: the spec says "no dependency" at its line 61; the reader depends on `thiserror`, per the review, `crates/opts-omsi-xsli/Cargo.toml`, unverified in this pass).

Open questions: 2.

### Q1. Is a `thiserror` dependency acceptable for the XML reader, or should the reader drop it?

- **(a) Keep the dependency; correct the spec's "no dependency" line.** Benefit: no code change; `thiserror` is a small, common crate. Cost: a dependency in an L2 crate (CLAUDE.md §9 asks for layering only, not an empty dependency list). Risk: low.
- **(b) Drop `thiserror`; write the error type by hand.** Benefit: zero dependencies, which matches the spec's wording. Cost: small code change and tests. Risk: low.
- **Recommendation: (a)**, because `thiserror` is already used across the workspace (unverified in this pass). **If deferred:** the spec says something untrue; fix it in the same change.
- **Owner needs to provide:** the choice.

### Q2. Sign off the spec page after Q1.

- **Recommendation:** sign off after the wording fix. **If deferred:** draft stays.
- **Owner needs to provide:** the sign-off.

### Decision order for this ticket
Q1.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: Keep `thiserror` and correct the spec line; see [0095](../../../decisions/0095-owner-decisions-2027-01-02-formats-and-evidence.md).
- **Q2.** Open on 2027-01-02, not decided. Recommendation: Sign off after the correction; see [0095](../../../decisions/0095-owner-decisions-2027-01-02-formats-and-evidence.md).

## Blocked (2027-01-02)

2027-01-02 swarm b06: blocked, owner sign-off of the draft spec page is open (decision 0095); reader `2df4f6df` on `master`. Checked: every Done-when item is met; the spec line on `thiserror` (decision 0095, Q1) is already corrected in `xsli.md` and the crate graph. What remains is the owner's sign-off of `xsli.md` (Q2).
