---
id: OPTS-113
type: task
title: "Reader for `.amf` files"
status: blocked
resolution: null
priority: low
severity: minor
milestone: null
epic: null
blocked_by: []
relates_to: []
commits: [a8088ec9, 92bfb7df]
labels: []
created: 2026-11-27
updated: 2027-01-02
---

# OPTS-113: Reader for `.amf` files

| Field | Value |
| :--- | :--- |
| **Issue** | OPTS-113 (owner decision, 2026-11-27; gives the spec-only type of OPTS-104 a crate and a reader issue) |
| **Severity** | minor (format coverage; no player-visible change yet) |
| **Milestone** | none yet; to be assigned by the owner |
| **Status** | blocked: the owner's sign-off of the spec page (decision 0095) is pending |

## Problem

The `.amf` files (43 in the installation, per the 2026-11-27 inventory; the earlier count of 22 was stale) have a spec page,
`docs/src/formats/text/misc-types.md`, but no code reads them. Status: named in misc-types; the parser module the spec names does not exist; no reader.

## Goal

A reader in `opts-omsi-amf` that parses the format into typed data. It is built on the reader
foundation of OPTS-109 (to be decided in stage 1). The owner decided to keep one crate per file type; the crate is
the home of this reader.

## Stages

1. **Research.** Confirm the layout from the installation by observation only (counts, sizes and key
   names; no copied text, ADR-0002). Record the findings on the spec page, with evidence tags.
2. **Reader.** Parse the format into typed data. Tests use self-authored fixtures. No OMSI content
   goes into the repository.
3. **Spec and metadata.** Set the spec page's status to match the code, and make its parser metadata
   name `opts-omsi-amf` (OPTS-103 covers the drifted metadata of the other pages).

## Done when

- [x] `cargo test -p opts-omsi-amf` passes with self-authored fixtures (`a8088ec9`: 18 tests, 9 in `tests/parse.rs` and 9 in `tests/errors.rs`).
- [x] Every `.amf` file of the installation is either parsed without error or listed with the reason
  it was not, in the spec page (43 of 43 parse without error; counts only, in `misc-types.md`).
- [x] The spec page's status line and parser metadata match the code (`misc-types.md`, `.amf` entry: 🟡 draft, `opts-omsi-amf`, `opts_omsi_amf::parse`).
- [x] `docs/src/architecture/crate-graph.md` shows the consumers of the crate, once one exists (`a8088ec9`: the crate's dependency on `opts-omsi-scan` and the row).
- [x] `python3 scripts/structure_audit.py check` exits 0.

## Review (2026-12-24)

- Review note: [review-113-2026-12-24.md](../../../dev/research/review-113-2026-12-24.md)
- Verdict: needs fixes first (the feedback rule in `[feedback]` is stricter than the spec says; see the note).

## Decision brief (2026-12-31)

Prepared by the decision-prep pass (group 04). Nothing here is decided. Evidence: Done-when and Review (read). `docs/dev/research/review-113-2026-12-24.md` read in part: "Feedback is 'free text' in the spec, but the reader rejects some of it", at `lib.rs:71` per the review (unverified: code not opened in this pass); verdict "needs fixes first".

Open questions: 2.

### Q1. Which rule wins for the `[feedback]` block: the spec's "free text" or the reader's stricter check?

- **(a) Change the reader to accept the spec's free text.** Benefit: the spec is the contract. Cost: reader change and tests. Risk: the looser rule may hide malformed files.
- **(b) Change the spec to state the reader's stricter rule, after a check that the 43 installed files all pass it.** Benefit: the spec matches what is tested; no code change. Cost: a narrower spec. Risk: low if the 43-file check is real (ticket says 43 of 43 parse).
- **Recommendation: (b)**, provided the 43-file result still holds with the stricter rule (the ticket says all 43 parse; the agent should confirm the rule is the one they ran). **If deferred:** the review verdict stays "needs fixes first"; reader and spec disagree, which the spec does not flag.
- **Owner needs to provide:** the choice (a) or (b).

### Q2. Sign off the spec page after the fix.

- **(a) Owner signs off once Q1 is done.** Benefit: the page is final. Risk: low.
- **Recommendation: (a).** **If deferred:** the draft stays.
- **Owner needs to provide:** the sign-off.

### Decision order for this ticket
Q1.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: The spec states the reader's stricter rule, after confirming that all 43 files pass it; see [0095](../../../decisions/0095-owner-decisions-2027-01-02-formats-and-evidence.md).
- **Q2.** Open on 2027-01-02, not decided. Recommendation: Sign off after Q1; see [0095](../../../decisions/0095-owner-decisions-2027-01-02-formats-and-evidence.md).

## Swarm b05 (2027-01-02)

2027-01-02 swarm b05: blocked, the owner's sign-off of the spec page (decision 0095) is pending. Q1 is applied: `misc-types.md` states the stricter `[feedback]` rule, and the 43 of 43 result was measured with that rule (no change to `crates/opts-omsi-amf/src` since `a8088ec9`). The files were not re-read.
