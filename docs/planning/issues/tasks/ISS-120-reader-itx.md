---
id: ISS-120
type: task
title: "Reader for `.itx` files"
status: in-progress
resolution: null
priority: low
severity: minor
milestone: null
epic: null
blocked_by: []
relates_to: []
commits: [475545d2, 7b36690c]
labels: []
created: 2026-11-27
updated: 2026-12-29
---

# ISS-120: Reader for `.itx` files

| Field | Value |
| :--- | :--- |
| **Issue** | ISS-120 (owner decision, 2026-11-27; gives the spec-only type of ISS-104 a crate and a reader issue) |
| **Severity** | minor (format coverage; no player-visible change yet) |
| **Milestone** | none yet; to be assigned by the owner |
| **Status** | in review: reader on `master` (`475545d2`, fixes `7b36690c`); tests and clippy passed 2026-12-29; spec page 🟡 draft awaiting human review |

## Problem

The `.itx` files (10 in the installation, per the 2026-11-27 inventory) had a spec page,
`docs/src/formats/itx.md`, but no code read them. Now: reader in `opts-omsi-itx` (commit `475545d2`).

## Goal

A reader in `opts-omsi-itx` that parses the format into typed data. It is built on the reader
foundation of ISS-109 (to be decided in stage 1). The owner decided to keep one crate per file type; the crate is
the home of this reader.

## Stages

1. **Research.** Confirm the layout from the installation by observation only (counts, sizes and key
   names; no copied text, ADR-0002). Record the findings on the spec page, with evidence tags.
2. **Reader.** Parse the format into typed data. Tests use self-authored fixtures. No OMSI content
   goes into the repository.
3. **Spec and metadata.** Set the spec page's status to match the code, and make its parser metadata
   name `opts-omsi-itx` (ISS-103 covers the drifted metadata of the other pages).

## Done when

- [x] `cargo test -p opts-omsi-itx` passes with self-authored fixtures (9 tests, commit `475545d2`).
- [x] Every `.itx` file of the installation is either parsed without error or listed with the reason
  it was not, in the spec page (all 10 parse; 126 entries; recorded in `docs/src/formats/itx.md`).
- [x] The spec page's status line and parser metadata match the code (status 🟡 Draft; parser `opts-omsi-itx`).
- [x] `docs/src/architecture/crate-graph.md` shows the consumers of the crate: none yet (no consumer crate exists; `crate_graph.py --check` reports 0 differences).
- [x] `python3 scripts/structure_audit.py check` exits 0.

## Review (2026-12-24)

[Review note](../../../dev/research/review-120-2026-12-24.md): needs fixes first (the spec page has a wrong `BadPath` rule for an empty destination, a wrong "cut mid-entry" claim, and a file count that reads as 11).
