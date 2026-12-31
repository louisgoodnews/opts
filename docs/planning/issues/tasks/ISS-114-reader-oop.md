---
id: ISS-114
type: task
title: "Reader for `.oop` files"
status: in-progress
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
updated: 2026-12-29
---

# ISS-114: Reader for `.oop` files

| Field | Value |
| :--- | :--- |
| **Issue** | ISS-114 (owner decision, 2026-11-27; gives the spec-only type of ISS-104 a crate and a reader issue) |
| **Severity** | minor (format coverage; no player-visible change yet) |
| **Milestone** | none yet; to be assigned by the owner |
| **Status** | in review: reader on `master` (`d66abe69`, fixes `92bfb7df`); tests and clippy passed 2026-12-29; spec page 🟡 draft awaiting human review |

## Problem

The `.oop` files (75 in the installation, per the 2026-11-27 inventory) have a spec page,
`docs/src/formats/text/misc-types.md`, but no code reads them. Status: named in misc-types; the parser module the spec names does not exist; no reader.

## Goal

A reader in `opts-omsi-oop` that parses the format into typed data. It is built on the reader
foundation of ISS-109 (to be decided in stage 1). The owner decided to keep one crate per file type; the crate is
the home of this reader.

## Stages

1. **Research.** Confirm the layout from the installation by observation only (counts, sizes and key
   names; no copied text, ADR-0002). Record the findings on the spec page, with evidence tags.
2. **Reader.** Parse the format into typed data. Tests use self-authored fixtures. No OMSI content
   goes into the repository.
3. **Spec and metadata.** Set the spec page's status to match the code, and make its parser metadata
   name `opts-omsi-oop` (ISS-103 covers the drifted metadata of the other pages).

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
