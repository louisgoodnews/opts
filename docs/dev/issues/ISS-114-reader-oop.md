# ISS-114: Reader for `.oop` files

| Field | Value |
| :--- | :--- |
| **Issue** | ISS-114 (owner decision, 2026-11-27; gives the spec-only type of ISS-104 a crate and a reader issue) |
| **Severity** | minor (format coverage; no player-visible change yet) |
| **Milestone** | none yet; to be assigned by the owner |
| **Status** | open; placeholder crate `opts-omsi-oop` exists, no reader |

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

- `cargo test -p opts-omsi-oop` passes with self-authored fixtures.
- Every `.oop` file of the installation is either parsed without error or listed with the reason
  it was not, in the spec page.
- The spec page's status line and parser metadata match the code.
- `docs/src/architecture/crate-graph.md` shows the consumers of the crate, once one exists.
- `python3 scripts/structure_audit.py check` exits 0.
