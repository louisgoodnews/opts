---
id: OPTS-112
type: task
title: "Reader for `.ocu` files"
status: blocked
resolution: null
priority: low
severity: minor
milestone: null
epic: null
blocked_by: []
relates_to: []
commits: [3a0cf23d, 640a5511]
labels: []
created: 2026-11-27
updated: 2027-01-02
---

# OPTS-112: Reader for `.ocu` files

| Field | Value |
| :--- | :--- |
| **Issue** | OPTS-112 (owner decision, 2026-11-27; gives the spec-only type of OPTS-104 a crate and a reader issue) |
| **Severity** | minor (format coverage; no player-visible change yet) |
| **Milestone** | none yet; to be assigned by the owner |
| **Status** | blocked: the owner's sign-off of the spec page (decision 0095) is pending |

## Problem

The `.ocu` files (9 in the installation, per the 2026-11-27 inventory) have a spec page,
`docs/src/formats/text/misc-types.md`, but no code reads them. Status: named in misc-types; the parser module the spec names does not exist; no reader.

## Goal

A reader in `opts-omsi-ocu` that parses the format into typed data. It is built on the reader
foundation of OPTS-109 (to be decided in stage 1). The owner decided to keep one crate per file type; the crate is
the home of this reader.

## Stages

1. **Research.** Confirm the layout from the installation by observation only (counts, sizes and key
   names; no copied text, ADR-0002). Record the findings on the spec page, with evidence tags.
2. **Reader.** Parse the format into typed data. Tests use self-authored fixtures. No OMSI content
   goes into the repository.
3. **Spec and metadata.** Set the spec page's status to match the code, and make its parser metadata
   name `opts-omsi-ocu` (OPTS-103 covers the drifted metadata of the other pages).

## Done when

- [x] `cargo test -p opts-omsi-ocu` passes with self-authored fixtures (commit 3a0cf23d: 17 tests, 10 error and 7 typed-reading).
- [x] Every `.ocu` file of the installation is parsed without error: 9 of 9 (census of 2026-11-29, recorded on the spec page).
- [x] The spec page's status line and parser metadata match the code (commit after 3a0cf23d, `docs(formats, OPTS-112)`).
- [x] `docs/src/architecture/crate-graph.md` shows the consumers of the crate: N/A for now, the crate has no consumer yet (the graph lists the crate itself, 0 differences).
- [x] `python3 scripts/structure_audit.py check` exits 0 (commit 3a0cf23d).

## Review (2026-12-24)

Review note: [review-112-2026-12-24.md](../../../dev/research/review-112-2026-12-24.md). Verdict: needs fixes first.

## Decision brief (2026-12-31)

Prepared by the decision-prep pass (group 04). Nothing here is decided. Evidence: the Done-when list (read) and the Review line (read). The review note `docs/dev/research/review-112-2026-12-24.md` was read in part: its verdict is "needs fixes first", and its first contradiction is the crate-graph node for `opts-omsi-ocu`, which still says "Placeholder: no reader yet" (review-112, "Contradictions to fix", item 1).

Open questions: 2.

### Q1. Must the review fixes land before the owner signs off the spec?

- **(a) Agent applies the fixes first (crate-graph node), then the owner signs off.** Benefit: a clean page. Cost: one agent pass. Risk: none.
- **(b) Owner signs off now; the crate-graph fix is a separate change.** Benefit: faster. Cost: a known wrong node stays for a while. Risk: low.
- **Recommendation: (a).** **If deferred:** the spec itself has no contradiction (review-112 says so), so the reader is usable; only the graph is wrong.
- **Owner needs to provide:** the sign-off.

### Q2. The crate-graph row: is a consumer needed before the checkbox is ticked?

Done-when line 53 is unticked: "shows the consumers of the crate: N/A for now".

- **(a) Tick it as N/A, with the graph's own 0-difference result as evidence.** Benefit: closes the item. Cost: none. Risk: none.
- **(b) Leave it open until a consumer exists.** Benefit: none. Cost: the ticket never closes by itself.
- **Recommendation: (a).** **If deferred:** the ticket stays `in-progress` with one open box.
- **Owner needs to provide:** nothing.

### Decision order for this ticket
Q1.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: The review fixes land first. The sign-off itself stays with the owner; see [0095](../../../decisions/0095-owner-decisions-2027-01-02-formats-and-evidence.md).
- **Q2.** Decision 2027-01-02: Tick the row as not applicable, citing the graph check; see [0095](../../../decisions/0095-owner-decisions-2027-01-02-formats-and-evidence.md).

## Swarm b05 (2027-01-02)

2027-01-02 swarm b05: blocked, the owner's sign-off of the spec page (decision 0095) is pending. The review fix is in (the crate-graph node now describes the reader), and the crate-graph row is ticked as not applicable (decision 0095 Q2). Tests were not re-run.
