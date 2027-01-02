---
id: OPTS-116
type: task
title: "Reader for `.html` files"
status: blocked
resolution: null
priority: low
severity: minor
milestone: null
epic: null
blocked_by: []
relates_to: []
commits: [bd5ffc6e, dfdb74e7]
labels: []
created: 2026-11-27
updated: 2027-01-02
---

# OPTS-116: Reader for `.html` files

| Field | Value |
| :--- | :--- |
| **Issue** | OPTS-116 (owner decision, 2026-11-27; gives the spec-only type of OPTS-104 a crate and a reader issue) |
| **Severity** | minor (format coverage; no player-visible change yet) |
| **Milestone** | none yet; to be assigned by the owner |
| **Status** | blocked: the owner's sign-off of the spec page (decision 0095) is pending |

## Problem

The `.html` files (1,317 in the installation, per the 2026-11-27 inventory) have a spec page,
`docs/src/formats/html.md`, but no code reads them. Status: stub page (observation only); no reader; the largest uncovered runtime-adjacent type.

## Goal

A reader in `opts-omsi-html` that parses the format into typed data. It is built on the reader
foundation of OPTS-109 (to be decided in stage 1). The owner decided to keep one crate per file type; the crate is
the home of this reader.

## Stages

1. **Research.** Confirm the layout from the installation by observation only (counts, sizes and key
   names; no copied text, ADR-0002). Record the findings on the spec page, with evidence tags.
2. **Reader.** Parse the format into typed data. Tests use self-authored fixtures. No OMSI content
   goes into the repository.
3. **Spec and metadata.** Set the spec page's status to match the code, and make its parser metadata
   name `opts-omsi-html` (OPTS-103 covers the drifted metadata of the other pages).

## Done when

- [x] `cargo test -p opts-omsi-html` passes with self-authored fixtures (`bd5ffc6e`; 22 tests in `tests/`).
- [x] Every `.html` file of the installation is either parsed without error or listed with the reason
  it was not, in the spec page. Result of the local census (not committed): 1,314 of 1,318 parse;
  2 are single-byte Encoding errors; 2 are `Malformed` (one mismatched end tag, one unclosed element).
- [x] The spec page's status line and parser metadata match the code.
- [x] `docs/src/architecture/crate-graph.md` shows the consumers of the crate: none (no crate depends on
  `opts-omsi-html`; its row and node now say the reader exists).
- [x] `python3 scripts/structure_audit.py check` exits 0.

## Review (2026-12-24)

Review note: [review-116-2026-12-24.md](../../../dev/research/review-116-2026-12-24.md). Verdict: needs fixes first.
Hook skip on `bd5ffc6e` (decided 2026-12-26): the reason was not recorded, and the commit stays as it is. The skipped gates were run by hand later, in the full local gate on `ee0f9a45`, and passed (evidence: `2026-12-26-open-decisions.md`, section 2, in PR #51).

Spec fixes 1 to 3 of the review applied on 2026-12-25. Item 4 (no reason logged for `--no-verify` on `bd5ffc6e`) was left to the owner.

Item 4 decided on 2026-12-26 ([decision record](../../../dev/decisions/2026-12-26-open-decisions.md), section 2): no history rewrite. The skipped gates are covered by the full local gate on `ee0f9a45` (contains `bd5ffc6e`, crate unchanged since): 20 modules passed, 0 failed, 0 skipped, with this crate's 22 tests. The commit body says only "skipped on purpose"; no recorded reason was found, so it is still needed from the owner.

## Decision brief (2026-12-31)

Prepared by the decision-prep pass (group 04). Nothing here is decided. Evidence: Review section (read), and `docs/dev/decisions/2026-12-26-open-decisions.md` section 2 (read in this pass): the decision there is (a), log the reason and record the skipped gates; the reason itself is still missing.

Open questions: 2.

### Q1. Why was the hook skipped for commit `bd5ffc6e` (and `fc32c573`, the spec commit)? Needed for the log.

This is the only fact the decision record says is missing. Only the committer knows it.

- **(a) Owner adds one line with the reason to OPTS-116 (and the commit body is left as it is).** Benefit: the rule's "reason in the commit body or work item" is met through the item. Cost: one line. Risk: none.
- **(b) Rewrite the commit message.** Benefit: reason in the body. Cost: history rewrite on `master`. Risk: high; not recommended by the decision record.
- **(c) Revert or redo the commit.** Cost: high; the full gate on `ee0f9a45` already passes (20 modules, 0 failed, 0 skipped, per the decision record).
- **Recommendation: (a).** **If deferred:** the breach stays recorded (as the decision record says); the code is already covered by the passing gate.
- **Owner needs to provide:** the reason, in one line.

### Q2. Sign off the spec page, and accept the partial coverage (1,314 of 1,318 parse).

- **(a) Accept; list the 4 failing files with their reasons, as the ticket already does.** Benefit: done. Cost: none. Risk: low.
- **(b) Fix the 2 `Malformed` cases in the reader.** Benefit: more coverage. Cost: format work on files that are likely damaged or unusual (unverified). Risk: medium.
- **Recommendation: (a)**, and park (b) as a new ticket if a consumer needs them. **If deferred:** the draft stays.
- **Owner needs to provide:** the sign-off.

### Decision order for this ticket
Q1: one line, and it closes the process point.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Open on 2027-01-02, not decided. Recommendation: Add one line with the reason to the ticket; do not rewrite history; see [0095](../../../decisions/0095-owner-decisions-2027-01-02-formats-and-evidence.md).
- **Q2.** Decision 2027-01-02: Accept 1,314 of 1,318 and list the four files. The sign-off stays with the owner; see [0095](../../../decisions/0095-owner-decisions-2027-01-02-formats-and-evidence.md).

## Decisions of 2027-01-02, round 2

Taken by the decision agent under the owner's advance authorisation, unless the line names the owner.

- **Q1.** Decision 2027-01-02: Record "no reason was recorded". The skip stays a recorded breach of the rule, and nobody is asked again. See [0100](../../../decisions/0100-owner-decisions-round-2-2027-01-02.md). Follow-up: this ticket.

## Swarm b05 (2027-01-02)

2027-01-02 swarm b05: blocked, the owner's sign-off of the spec page (decision 0095) is pending. Review points 1 to 3 are in `html.md`, which lists the four failing files by error and folder. Round 2 (decision 0100): **no reason was recorded** for the skipped hook on `bd5ffc6e`; the skip stays a recorded breach of the rule. Tests were not re-run.
