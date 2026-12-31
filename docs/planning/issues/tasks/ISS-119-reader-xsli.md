---
id: ISS-119
type: task
title: "Reader for `.xsli` files"
status: in-progress
resolution: null
priority: low
severity: minor
milestone: null
epic: null
blocked_by: []
relates_to: []
commits: [2df4f6df, 7b36690c]
labels: []
created: 2026-11-27
updated: 2026-12-29
---

# ISS-119: Reader for `.xsli` files

| Field | Value |
| :--- | :--- |
| **Issue** | ISS-119 (owner decision, 2026-11-27; gives the spec-only type of ISS-104 a crate and a reader issue) |
| **Severity** | minor (format coverage; no player-visible change yet) |
| **Milestone** | none yet; to be assigned by the owner |
| **Status** | in review: reader on `master` (`2df4f6df`, fixes `7b36690c`, 5/5 sample files parse); tests and clippy passed 2026-12-29; spec page 🟡 draft awaiting human review |

## Problem

The `.xsli` files (5 in the installation, per the 2026-11-27 inventory) have a spec page,
`docs/src/formats/xsli.md`, but no code reads them. Status before this issue: stub page; no reader.

## Finding (stage 1)

The files are XML documents (root `SplineProject`, UTF-8, CRLF), not keyword-block text and not a
variant of the `.sli` grammar. The reader therefore has its own small strict XML reader inside
`opts-omsi-xsli`; neither `opts-omsi-scenery` (`.sli`) nor `opts-omsi-scan` is reused.

## Goal

A reader in `opts-omsi-xsli` that parses the format into typed data. It is built on the reader
foundation of ISS-109 (to be decided in stage 1). The owner decided to keep one crate per file type; the crate is
the home of this reader.

## Stages

1. **Research.** Confirm the layout from the installation by observation only (counts, sizes and key
   names; no copied text, ADR-0002). Record the findings on the spec page, with evidence tags.
2. **Reader.** Parse the format into typed data. Tests use self-authored fixtures. No OMSI content
   goes into the repository.
3. **Spec and metadata.** Set the spec page's status to match the code, and make its parser metadata
   name `opts-omsi-xsli` (ISS-103 covers the drifted metadata of the other pages).

## Done when

- [x] `cargo test -p opts-omsi-xsli` passes with self-authored fixtures (commit `2df4f6df`: 13 tests).
- [x] Every `.xsli` file of the installation is either parsed without error or listed with the reason
  it was not, in the spec page (5 of 5 parse; `docs/src/formats/xsli.md`).
- [x] The spec page's status line and parser metadata match the code (docs commit after `2df4f6df`).
- [x] `docs/src/architecture/crate-graph.md` shows the crate row (no consumers yet; its own row is updated).
- [x] `python3 scripts/structure_audit.py check` exits 0.

## Research (2026-12-24)

[Research note](../../../dev/research/iss119-2026-12-24.md). The reader exists (`2df4f6df`; 13 test attributes, not run) and matches the XML finding. The crate-graph table row at line 492 still says placeholder.

## Review (2026-12-24)

[Review note](../../../dev/research/review-119-2026-12-24.md): needs fixes first (the spec page says "no dependency"; the reader depends on `thiserror`).
