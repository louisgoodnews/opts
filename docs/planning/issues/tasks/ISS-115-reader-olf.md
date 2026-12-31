---
id: ISS-115
type: task
title: "Reader for `.olf` files"
status: in-progress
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
updated: 2026-12-29
---

# ISS-115: Reader for `.olf` files

| Field | Value |
| :--- | :--- |
| **Issue** | ISS-115 (owner decision, 2026-11-27; gives the spec-only type of ISS-104 a crate and a reader issue) |
| **Severity** | minor (format coverage; no player-visible change yet) |
| **Milestone** | none yet; to be assigned by the owner |
| **Status** | in review: reader on `master` (`8559dad1`, 40/42 installed files parse); tests and clippy passed 2026-12-29; spec page 🟡 draft awaiting human review |

## Problem

The `.olf` files (42 in the installation, per the 2026-11-27 inventory) have a spec page,
`docs/src/formats/text/misc-types.md`, but no code reads them. Status: named in misc-types; the parser module the spec names does not exist; no reader.

## Goal

A reader in `opts-omsi-olf` that parses the format into typed data. It is built on the reader
foundation of ISS-109 (to be decided in stage 1). The owner decided to keep one crate per file type; the crate is
the home of this reader.

## Stages

1. **Research.** Confirm the layout from the installation by observation only (counts, sizes and key
   names; no copied text, ADR-0002). Record the findings on the spec page, with evidence tags.
2. **Reader.** Parse the format into typed data. Tests use self-authored fixtures. No OMSI content
   goes into the repository.
3. **Spec and metadata.** Set the spec page's status to match the code, and make its parser metadata
   name `opts-omsi-olf` (ISS-103 covers the drifted metadata of the other pages).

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
