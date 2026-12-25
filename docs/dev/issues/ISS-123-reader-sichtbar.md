# ISS-123: Reader for `.sichtbar` files

| Field | Value |
| :--- | :--- |
| **Issue** | ISS-123 (owner decision, 2026-11-27; gives the spec-only type of ISS-104 a crate and a reader issue) |
| **Severity** | minor (format coverage; no player-visible change yet) |
| **Milestone** | none yet; to be assigned by the owner |
| **Status** | reader done in `fed7bf18` (stage 2): parses both extensions, 6 of 6 installed files parse; spec page at 🟡 draft (stage 3, commit f47eeda0); all in `integration`. in progress: spec fixes applied, awaiting human review (`d0a53bfd`). |

## Problem

The `.sichtbar` files (6 in the installation, per the 2026-11-27 inventory) have a spec page,
`docs/src/formats/sichtbar.md`, but no code reads them. Status: stub page (covers `.sichtbar` and `.unsichtbar`); no reader.

## Goal

A reader in `opts-omsi-sichtbar` that parses the format into typed data. It is built on the reader
foundation of ISS-109 (to be decided in stage 1). The owner decided to keep one crate per file type; the crate is
the home of this reader.

## Stages

1. **Research.** Confirm the layout from the installation by observation only (counts, sizes and key
   names; no copied text, ADR-0002). Record the findings on the spec page, with evidence tags.
2. **Reader.** Parse the format into typed data. Tests use self-authored fixtures. No OMSI content
   goes into the repository.
3. **Spec and metadata.** Set the spec page's status to match the code, and make its parser metadata
   name `opts-omsi-sichtbar` (ISS-103 covers the drifted metadata of the other pages).

## Done when

- [x] `cargo test -p opts-omsi-sichtbar` passes with self-authored fixtures (`fed7bf18`: 10 tests).
- [x] Every `.sichtbar` file of the installation is either parsed without error or listed with the reason
  it was not, in the spec page (`fed7bf18`; 6 of 6 parse; the spec page reports it).
- [x] The spec page's status line and parser metadata match the code (spec commit, see the log).
- `docs/src/architecture/crate-graph.md` shows the consumers of the crate, once one exists.
- `python3 scripts/structure_audit.py check` exits 0.

## Review (2026-12-24)

[Review note](../research/review-123-2026-12-24.md): needs fixes first.

Spec fix 1 of the review applied on 2026-12-25. Fix 2 (the crate graph calling the crate a placeholder) was already made on `master`.
