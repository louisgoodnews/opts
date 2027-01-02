---
id: OPTS-117
type: task
title: "Reader for `.kyb` files"
status: blocked
resolution: null
priority: low
severity: minor
milestone: null
epic: null
blocked_by: []
relates_to: []
commits: [f33bc2d1, d3a78fd7]
labels: []
created: 2026-11-27
updated: 2027-01-02
---

# OPTS-117: Reader for `.kyb` files

| Field | Value |
| :--- | :--- |
| **Issue** | OPTS-117 (owner decision, 2026-11-27; gives the spec-only type of OPTS-104 a crate and a reader issue) |
| **Severity** | minor (format coverage; no player-visible change yet) |
| **Milestone** | none yet; to be assigned by the owner |
| **Status** | blocked: the owner's sign-off of the spec page (decision 0095) is pending |

## Problem

The `.kyb` files (2 in the installation, per the 2026-11-27 inventory) have a spec page,
`docs/src/formats/kyb.md`, but no code reads them. Status: stub page; `opts-catalogue` classifies it by extension only; `engine_config` reads `keyboard.cfg` instead.

## Goal

A reader in `opts-omsi-kyb` that parses the format into typed data. It is built on the reader
foundation of OPTS-109 (to be decided in stage 1). The owner decided to keep one crate per file type; the crate is
the home of this reader.

## Stages

1. **Research.** Confirm the layout from the installation by observation only (counts, sizes and key
   names; no copied text, ADR-0002). Record the findings on the spec page, with evidence tags.
2. **Reader.** Parse the format into typed data. Tests use self-authored fixtures. No OMSI content
   goes into the repository.
3. **Spec and metadata.** Set the spec page's status to match the code, and make its parser metadata
   name `opts-omsi-kyb` (OPTS-103 covers the drifted metadata of the other pages).

## Done when

- [x] `cargo test -p opts-omsi-kyb` passes with self-authored fixtures (commit `f33bc2d1`: 11 tests).
- [x] Every `.kyb` file of the installation is parsed without error (2 of 2); the structure, counts and open questions are in the spec page.
- [x] The spec page's status line and parser metadata match the code (`opts_omsi_kyb::parse`).
- [x] `docs/src/architecture/crate-graph.md` shows the crate and its one dependency (`opts-omsi-scan`); no consumers exist yet.
- [x] `python3 scripts/structure_audit.py check` exits 0.

## Review (2026-12-24)

Review note: [review-117-2026-12-24.md](../../../dev/research/review-117-2026-12-24.md). Verdict: needs fixes first.

Spec fixes 1 and 2 of the review applied on 2026-12-25. The code comment in `engine_config.rs` stays: decided on 2026-12-26 ([decision record](../../../dev/decisions/2026-12-26-open-decisions.md), section 3).

## Decision brief (2026-12-31)

Prepared by the decision-prep pass (group 04). Nothing here is decided. Evidence: the Review section (read) and `docs/dev/decisions/2026-12-26-open-decisions.md` section 3 (read in this pass). The decision record already chose option (a): keep the comment, no code edit.

Open questions: 2.

### Q1. Confirm the 2026-12-26 decision on the "DirectInput" comment, and approve its follow-up wording fix.

- **(a) Confirm: keep the comment; fix the `.kyb` crate's top-level wording from "DirectInput scan codes" to "probably DirectInput scan codes, open as Q-03".** Benefit: matches the spec's own "probably ❓". Cost: one line in `crates/opts-omsi-kyb/src/lib.rs`. Risk: none.
- **(b) Reopen: replace the comment with "classic PC scan code".** Benefit: less DirectInput-specific. Cost: changes two files and the correct numbering evidence. Risk: the recorded check of the installed file agrees with DirectInput (decision record, section 3).
- **(c) Mark the code as unknown.** Cost: loses the working evidence.
- **Recommendation: (a).** The decision record's evidence (92 `[vehicles]` entries map to known DirectInput keys, and four `.kyb` codes match) supports it. **If deferred:** the follow-up stays undone; `lib.rs` claims more than the spec does. Unverified in this pass: the `lib.rs` line (the decision record cites `crates/opts-omsi-kyb/src/lib.rs:7-9`).
- **Owner needs to provide:** the confirmation.

### Q2. Sign off the spec page once the follow-up is done.

- **Recommendation:** sign off after Q1. **If deferred:** draft stays.
- **Owner needs to provide:** the sign-off.

### Decision order for this ticket
Q1. It is already decided in substance; it needs only the owner's confirmation.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: Keep the comment; the crate text becomes "probably DirectInput scan codes, open as Q-03"; see [0095](../../../decisions/0095-owner-decisions-2027-01-02-formats-and-evidence.md).
- **Q2.** Open on 2027-01-02, not decided. Recommendation: Sign off after the wording fix; see [0095](../../../decisions/0095-owner-decisions-2027-01-02-formats-and-evidence.md).

## Swarm b05 (2027-01-02)

2027-01-02 swarm b05: blocked, the owner's sign-off of the spec page (decision 0095) is pending. The crate text now says "probably DirectInput scan codes, open as Q-03" (`c3a8592f`, decision 0095 Q1). Tests were not re-run.
