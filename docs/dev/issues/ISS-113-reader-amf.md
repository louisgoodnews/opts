# ISS-113: Reader for `.amf` files

| Field | Value |
| :--- | :--- |
| **Issue** | ISS-113 (owner decision, 2026-11-27; gives the spec-only type of ISS-104 a crate and a reader issue) |
| **Severity** | minor (format coverage; no player-visible change yet) |
| **Milestone** | none yet; to be assigned by the owner |
| **Status** | reader done in `a8088ec9` (`feat(opts-omsi-amf, ISS-113)`); spec page 🟡 draft; the 43 installed files parse. Stage 3 spec status and metadata are in the docs commit that cites `a8088ec9`. Review 2026-12-24: needs spec fixes first; the fixes are not on master yet (see Review section). |

## Problem

The `.amf` files (43 in the installation, per the 2026-11-27 inventory; the earlier count of 22 was stale) have a spec page,
`docs/src/formats/text/misc-types.md`, but no code reads them. Status: named in misc-types; the parser module the spec names does not exist; no reader.

## Goal

A reader in `opts-omsi-amf` that parses the format into typed data. It is built on the reader
foundation of ISS-109 (to be decided in stage 1). The owner decided to keep one crate per file type; the crate is
the home of this reader.

## Stages

1. **Research.** Confirm the layout from the installation by observation only (counts, sizes and key
   names; no copied text, ADR-0002). Record the findings on the spec page, with evidence tags.
2. **Reader.** Parse the format into typed data. Tests use self-authored fixtures. No OMSI content
   goes into the repository.
3. **Spec and metadata.** Set the spec page's status to match the code, and make its parser metadata
   name `opts-omsi-amf` (ISS-103 covers the drifted metadata of the other pages).

## Done when

- [x] `cargo test -p opts-omsi-amf` passes with self-authored fixtures (`a8088ec9`: 18 tests, 9 in `tests/parse.rs` and 9 in `tests/errors.rs`).
- [x] Every `.amf` file of the installation is either parsed without error or listed with the reason
  it was not, in the spec page (43 of 43 parse without error; counts only, in `misc-types.md`).
- [x] The spec page's status line and parser metadata match the code (`misc-types.md`, `.amf` entry: 🟡 draft, `opts-omsi-amf`, `opts_omsi_amf::parse`).
- [x] `docs/src/architecture/crate-graph.md` shows the consumers of the crate, once one exists (`a8088ec9`: the crate's dependency on `opts-omsi-scan` and the row).
- [x] `python3 scripts/structure_audit.py check` exits 0.

## Review (2026-12-24)

- Review note: [review-113-2026-12-24.md](../research/review-113-2026-12-24.md)
- Verdict: needs fixes first (the feedback rule in `[feedback]` is stricter than the spec says; see the note).
