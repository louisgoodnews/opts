---
id: ISS-121
type: task
title: "Reader for `.ipr` files"
status: in-progress
resolution: null
priority: low
severity: minor
milestone: null
epic: null
blocked_by: []
relates_to: []
commits: [f38bc613]
labels: []
created: 2026-11-27
updated: 2026-12-29
---

# ISS-121: Reader for `.ipr` files

| Field | Value |
| :--- | :--- |
| **Issue** | ISS-121 (owner decision, 2026-11-27; gives the spec-only type of ISS-104 a crate and a reader issue) |
| **Severity** | minor (format coverage; no player-visible change yet) |
| **Milestone** | none yet; to be assigned by the owner |
| **Status** | in review: reader on `master` (`f38bc613`); tests and clippy passed 2026-12-29; spec page 🟡 draft awaiting human review |

## Problem

The `.ipr` files (10 in the installation, per the 2026-11-27 inventory) have a spec page,
`docs/src/formats/ipr.md`, but no code reads them. Status: stub page; no reader.

## Goal

A reader in `opts-omsi-ipr` that parses the format into typed data. It is built on the reader
foundation of ISS-109 (to be decided in stage 1). The owner decided to keep one crate per file type; the crate is
the home of this reader.

## Stages

1. **Research.** Confirm the layout from the installation by observation only (counts, sizes and key
   names; no copied text, ADR-0002). Record the findings on the spec page, with evidence tags.
2. **Reader.** Parse the format into typed data. Tests use self-authored fixtures. No OMSI content
   goes into the repository.
3. **Spec and metadata.** Set the spec page's status to match the code, and make its parser metadata
   name `opts-omsi-ipr` (ISS-103 covers the drifted metadata of the other pages).

## Done when

- [x] `cargo test -p opts-omsi-ipr` passes with self-authored fixtures (`f38bc613`: 11 tests).
- [x] Every `.ipr` file of the installation is either parsed without error or listed with the reason
  it was not, in the spec page (10 of 10 parse; 2 are empty; 114 records; see the spec census).
- [x] The spec page's status line and parser metadata match the code (spec commit on `agent/iss121-ipr`).
- [x] `docs/src/architecture/crate-graph.md` shows the consumers of the crate, once one exists
  (no consumers yet, so the row lists none).
- [x] `python3 scripts/structure_audit.py check` exits 0 (`f38bc613`).

## Review (2026-12-24)

[Review note](../../../dev/research/review-121-2026-12-24.md): ready for the human review.
