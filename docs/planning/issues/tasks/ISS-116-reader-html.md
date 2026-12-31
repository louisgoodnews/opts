---
id: ISS-116
type: task
title: "Reader for `.html` files"
status: in-progress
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
updated: 2026-12-29
---

# ISS-116: Reader for `.html` files

| Field | Value |
| :--- | :--- |
| **Issue** | ISS-116 (owner decision, 2026-11-27; gives the spec-only type of ISS-104 a crate and a reader issue) |
| **Severity** | minor (format coverage; no player-visible change yet) |
| **Milestone** | none yet; to be assigned by the owner |
| **Status** | in review: reader on `master` (`bd5ffc6e`, spec fixes `dfdb74e7`); tests and clippy passed 2026-12-29; spec page 🟡 draft awaiting human review |

## Problem

The `.html` files (1,317 in the installation, per the 2026-11-27 inventory) have a spec page,
`docs/src/formats/html.md`, but no code reads them. Status: stub page (observation only); no reader; the largest uncovered runtime-adjacent type.

## Goal

A reader in `opts-omsi-html` that parses the format into typed data. It is built on the reader
foundation of ISS-109 (to be decided in stage 1). The owner decided to keep one crate per file type; the crate is
the home of this reader.

## Stages

1. **Research.** Confirm the layout from the installation by observation only (counts, sizes and key
   names; no copied text, ADR-0002). Record the findings on the spec page, with evidence tags.
2. **Reader.** Parse the format into typed data. Tests use self-authored fixtures. No OMSI content
   goes into the repository.
3. **Spec and metadata.** Set the spec page's status to match the code, and make its parser metadata
   name `opts-omsi-html` (ISS-103 covers the drifted metadata of the other pages).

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
