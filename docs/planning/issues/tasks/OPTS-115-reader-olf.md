---
id: OPTS-115
type: task
title: "Reader for `.olf` files"
status: blocked
resolution: null
priority: low
severity: minor
milestone: null
epic: null
blocked_by: []
relates_to: []
commits: [8559dad1]
labels: []
created: 2026-11-27
updated: 2027-01-02
---

# OPTS-115: Reader for `.olf` files

| Field | Value |
| :--- | :--- |
| **Issue** | OPTS-115 (owner decision, 2026-11-27; gives the spec-only type of OPTS-104 a crate and a reader issue) |
| **Severity** | minor (format coverage; no player-visible change yet) |
| **Milestone** | none yet; to be assigned by the owner |
| **Status** | blocked: the owner's sign-off of the spec page (decision 0095) is pending |

## Problem

The `.olf` files (42 in the installation, per the 2026-11-27 inventory) have a spec page,
`docs/src/formats/text/misc-types.md`, but no code reads them. Status: named in misc-types; the parser module the spec names does not exist; no reader.

## Goal

A reader in `opts-omsi-olf` that parses the format into typed data. It is built on the reader
foundation of OPTS-109 (to be decided in stage 1). The owner decided to keep one crate per file type; the crate is
the home of this reader.

## Stages

1. **Research.** Confirm the layout from the installation by observation only (counts, sizes and key
   names; no copied text, ADR-0002). Record the findings on the spec page, with evidence tags.
2. **Reader.** Parse the format into typed data. Tests use self-authored fixtures. No OMSI content
   goes into the repository.
3. **Spec and metadata.** Set the spec page's status to match the code, and make its parser metadata
   name `opts-omsi-olf` (OPTS-103 covers the drifted metadata of the other pages).

## Done when

- [x] `cargo test -p opts-omsi-olf` passes with self-authored fixtures (11 tests, commit `8559dad1`).
- [x] Every `.olf` file of the installation is either parsed without error or listed with the reason
  it was not, in the spec page (40 parsed; 2 listed as no language-code header).
- [x] The spec page's status line and parser metadata match the code.
- [x] `docs/src/architecture/crate-graph.md` shows the consumers of the crate: none exist yet, and the
  graph says so.
- [x] `python3 scripts/structure_audit.py check` exits 0.

## Review (2026-12-24)

- Review note: [review-115-2026-12-24.md](../../../dev/research/review-115-2026-12-24.md)
- Verdict: ready for the human review (no contradictions; four gaps to record, see the note).

## Decision brief (2026-12-31)

Prepared by the decision-prep pass (group 04). Nothing here is decided. Evidence: Done-when and Review (read). `docs/dev/research/review-115-2026-12-24.md` named, not opened (unverified); the ticket says it lists "four gaps to record".

Open questions: 2.

### Q1. Record the four review gaps in the spec, or fix them?

- **(a) Record each gap as an open point in the spec (❓), no code change.** Benefit: fast, honest. Cost: the spec lists gaps. Risk: low.
- **(b) Close the gaps in the reader and tests.** Benefit: fuller coverage. Cost: unknown, since the gaps are not read in this pass. Risk: medium.
- **Recommendation: (a)**, then sign-off. **If deferred:** the verdict "ready for the human review" still holds; the gaps are not yet written down in the spec (unverified).
- **Owner needs to provide:** nothing for (a).

### Q2. The 2 files without a language-code header: listed as exceptions?

- **(a) Keep them listed (as in Done-when line 52).** Benefit: none needed. Risk: low.
- **Recommendation: (a).** **If deferred:** exception stays.
- **Owner needs to provide:** nothing.

### Decision order for this ticket
Q1, then the sign-off.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: Record the four gaps as ❓ in the spec; no code change; see [0095](../../../decisions/0095-owner-decisions-2027-01-02-formats-and-evidence.md).
- **Q2.** Decision 2027-01-02: The two files stay listed as exceptions; see [0095](../../../decisions/0095-owner-decisions-2027-01-02-formats-and-evidence.md).

## Swarm b05 (2027-01-02)

2027-01-02 swarm b05: blocked, the owner's sign-off of the spec page (decision 0095) is pending. The four review gaps are recorded as ❓ in `misc-types.md` (`93490767`, decision 0095 Q1). Tests were not re-run.
