---
id: ISS-122
type: task
title: "Reader for `.kennz` files"
status: in-progress
resolution: null
priority: low
severity: minor
milestone: null
epic: null
blocked_by: []
relates_to: []
commits: [1c143998, f375b4a8]
labels: []
created: 2026-11-27
updated: 2026-12-29
---

# ISS-122: Reader for `.kennz` files

| Field | Value |
| :--- | :--- |
| **Issue** | ISS-122 (owner decision, 2026-11-27; gives the spec-only type of ISS-104 a crate and a reader issue) |
| **Severity** | minor (format coverage; no player-visible change yet) |
| **Milestone** | none yet; to be assigned by the owner |
| **Status** | in review: reader on `master` (`1c143998`, spec fixes `f375b4a8`, 2/2 installed files parse); tests and clippy passed 2026-12-29; spec page 🟡 draft awaiting human review |

## Problem

The `.kennz` files (2 in the installation, per the 2026-11-27 inventory) have a spec page,
`docs/src/formats/kennz.md`, but no code reads them. Status: stub page; no reader.

## Goal

A reader in `opts-omsi-kennz` that parses the format into typed data. It is built on the reader
foundation of ISS-109 (to be decided in stage 1). The owner decided to keep one crate per file type; the crate is
the home of this reader.

## Stages

1. **Research.** Confirm the layout from the installation by observation only (counts, sizes and key
   names; no copied text, ADR-0002). Record the findings on the spec page, with evidence tags.
2. **Reader.** Parse the format into typed data. Tests use self-authored fixtures. No OMSI content
   goes into the repository.
3. **Spec and metadata.** Set the spec page's status to match the code, and make its parser metadata
   name `opts-omsi-kennz` (ISS-103 covers the drifted metadata of the other pages).

## Done when

- [x] `cargo test -p opts-omsi-kennz` passes with self-authored fixtures (`1c143998`: 9 tests).
- [x] Every `.kennz` file of the installation is either parsed without error or listed with the reason
  it was not, in the spec page (both files parse: 13 records each; see `docs/src/formats/kennz.md`).
- [x] The spec page's status line and parser metadata match the code.
- [x] `docs/src/architecture/crate-graph.md` shows the crate as a reader (no consumers yet).
- [x] `python3 scripts/structure_audit.py check` exits 0.

## Review (2026-12-24)

[Review note](../../../dev/research/review-122-2026-12-24.md): needs fixes first.

Spec fixes 1 and 2 of the review applied on 2026-12-25. The review also says a cut inside the number can parse; `record.rs` rejects it (no letter code follows), so the spec says only the letter-code case.
