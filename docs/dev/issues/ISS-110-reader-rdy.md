# ISS-110: Reader for `.rdy` files

| Field | Value |
| :--- | :--- |
| **Issue** | ISS-110 (owner decision, 2026-11-27; gives the spec-only type of ISS-104 a crate and a reader issue) |
| **Severity** | minor (format coverage; no player-visible change yet) |
| **Milestone** | none yet; to be assigned by the owner |
| **Status** | open; placeholder crate `opts-omsi-rdy` exists, no reader |

## Problem

The `.rdy` files (5,590 in the installation, per the 2026-11-27 inventory) have a spec page,
`docs/src/formats/text/misc-types.md`, but no code reads them. Status: named in misc-types; cached terrain mesh the spec says is a valid `.o3d`; no reader.

## Goal

A reader in `opts-omsi-rdy` that parses the format into typed data. It is built on the reader
foundation of ISS-109 (binary (the spec says `.o3d` format; confirm in stage 1)). The owner decided to keep one crate per file type; the crate is
the home of this reader.

## Stages

1. **Research.** Confirm the layout from the installation by observation only (counts, sizes and key
   names; no copied text, ADR-0002). Record the findings on the spec page, with evidence tags.
2. **Reader.** Parse the format into typed data. Tests use self-authored fixtures. No OMSI content
   goes into the repository.
3. **Spec and metadata.** Set the spec page's status to match the code, and make its parser metadata
   name `opts-omsi-rdy` (ISS-103 covers the drifted metadata of the other pages).

## Done when

- `cargo test -p opts-omsi-rdy` passes with self-authored fixtures.
- Every `.rdy` file of the installation is either parsed without error or listed with the reason
  it was not, in the spec page.
- The spec page's status line and parser metadata match the code.
- `docs/src/architecture/crate-graph.md` shows the consumers of the crate, once one exists.
- `python3 scripts/structure_audit.py check` exits 0.
