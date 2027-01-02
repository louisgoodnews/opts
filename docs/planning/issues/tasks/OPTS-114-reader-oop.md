---
id: OPTS-114
type: task
title: "Reader for `.oop` files"
status: blocked
resolution: null
priority: low
severity: minor
milestone: null
epic: null
blocked_by: []
relates_to: []
commits: [d66abe69, 92bfb7df]
labels: []
created: 2026-11-27
updated: 2027-01-02
---

# OPTS-114: Reader for `.oop` files

| Field | Value |
| :--- | :--- |
| **Issue** | OPTS-114 (owner decision, 2026-11-27; gives the spec-only type of OPTS-104 a crate and a reader issue) |
| **Severity** | minor (format coverage; no player-visible change yet) |
| **Milestone** | none yet; to be assigned by the owner |
| **Status** | blocked: the owner's sign-off of the spec page (decision 0095) is pending |

## Problem

The `.oop` files (75 in the installation, per the 2026-11-27 inventory) have a spec page,
`docs/src/formats/text/misc-types.md`, but no code reads them. Status: named in misc-types; the parser module the spec names does not exist; no reader.

## Goal

A reader in `opts-omsi-oop` that parses the format into typed data. It is built on the reader
foundation of OPTS-109 (to be decided in stage 1). The owner decided to keep one crate per file type; the crate is
the home of this reader.

## Stages

1. **Research.** Confirm the layout from the installation by observation only (counts, sizes and key
   names; no copied text, ADR-0002). Record the findings on the spec page, with evidence tags.
2. **Reader.** Parse the format into typed data. Tests use self-authored fixtures. No OMSI content
   goes into the repository.
3. **Spec and metadata.** Set the spec page's status to match the code, and make its parser metadata
   name `opts-omsi-oop` (OPTS-103 covers the drifted metadata of the other pages).

## Done when

- [x] `cargo test -p opts-omsi-oop` passes with self-authored fixtures (commit d66abe69; 13 tests in `tests/parse.rs`).
- [x] Every `.oop` file of the installation is either parsed without error or listed with the reason
  it was not, in the spec page. All 75 parse without error (probe run, not committed); the spec page records this.
- [x] The spec page's status line and parser metadata match the code (`opts-omsi-oop`, `opts_omsi_oop::parse`).
- [x] `docs/src/architecture/crate-graph.md` shows the crate and its dependency (`opts-omsi-scan`). The crate has no consumers yet, so no consumer edge is shown.
- [x] `python3 scripts/structure_audit.py check` exits 0.

## Review (2026-12-24)

- Review note: [review-114-2026-12-24.md](../../../dev/research/review-114-2026-12-24.md)
- Verdict: needs fixes first (the spec says bare keywords are read as flags; the reader keeps them as empty values; see the note).

## Decision brief (2026-12-31)

Prepared by the decision-prep pass (group 04). Nothing here is decided. Evidence: Done-when and Review (read). `docs/dev/research/review-114-2026-12-24.md` read in part: "Bare keywords are not read as flags. Spec line 148 says bare keywords 'are read as boolean...'" and the reader keeps them as empty values (review-114, item 1). Verdict: "needs fixes first". Code not opened in this pass (unverified).

Open questions: 2.

### Q1. Bare keywords: should the reader turn them into boolean flags, or should the spec say they are empty values?

- **(a) Change the reader: a bare keyword becomes `true`.** Benefit: matches the spec's wording. Cost: reader change and tests; a type change in the typed output. Risk: if the game treats bare keywords differently, the reader now invents a meaning.
- **(b) Change the spec to say bare keywords are kept as empty values, and list the meaning as ❓.** Benefit: no code change; no invented meaning. Cost: a weaker spec. Risk: low.
- **Recommendation: (b)** until a consumer needs the flag. The spec should not state a meaning the game has not been shown to use (CLAUDE.md §8 asks for docs first). **If deferred:** reader and spec disagree; the verdict stays "needs fixes first".
- **Owner needs to provide:** the choice. If (a) is chosen, confirm that the game reads bare keywords as flags (a game run or a file check on the install, done by the owner).

### Q2. Sign off the spec page after Q1.

- **Recommendation:** sign off once Q1 is applied. **If deferred:** the draft stays.
- **Owner needs to provide:** the sign-off.

### Decision order for this ticket
Q1.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: The spec says that bare keywords are kept as empty values; their meaning is ❓; see [0095](../../../decisions/0095-owner-decisions-2027-01-02-formats-and-evidence.md).
- **Q2.** Open on 2027-01-02, not decided. Recommendation: Sign off after Q1; see [0095](../../../decisions/0095-owner-decisions-2027-01-02-formats-and-evidence.md).

## Swarm b05 (2027-01-02)

2027-01-02 swarm b05: blocked, the owner's sign-off of the spec page (decision 0095) is pending. Q1 is applied: `misc-types.md` says a bare keyword is kept with an empty value list and that any flag meaning is ❓. Tests were not re-run.
