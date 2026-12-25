# ISS-117: Reader for `.kyb` files

| Field | Value |
| :--- | :--- |
| **Issue** | ISS-117 (owner decision, 2026-11-27; gives the spec-only type of ISS-104 a crate and a reader issue) |
| **Severity** | minor (format coverage; no player-visible change yet) |
| **Milestone** | none yet; to be assigned by the owner |
| **Status** | done in code: reader commit `f33bc2d1` (`feat(opts-omsi-kyb, ISS-117)`) and spec draft commit `docs(formats, ISS-117)` are in `integration`. in progress: spec fixes applied, awaiting human review (`d3a78fd7`). |

## Problem

The `.kyb` files (2 in the installation, per the 2026-11-27 inventory) have a spec page,
`docs/src/formats/kyb.md`, but no code reads them. Status: stub page; `opts-catalogue` classifies it by extension only; `engine_config` reads `keyboard.cfg` instead.

## Goal

A reader in `opts-omsi-kyb` that parses the format into typed data. It is built on the reader
foundation of ISS-109 (to be decided in stage 1). The owner decided to keep one crate per file type; the crate is
the home of this reader.

## Stages

1. **Research.** Confirm the layout from the installation by observation only (counts, sizes and key
   names; no copied text, ADR-0002). Record the findings on the spec page, with evidence tags.
2. **Reader.** Parse the format into typed data. Tests use self-authored fixtures. No OMSI content
   goes into the repository.
3. **Spec and metadata.** Set the spec page's status to match the code, and make its parser metadata
   name `opts-omsi-kyb` (ISS-103 covers the drifted metadata of the other pages).

## Done when

- [x] `cargo test -p opts-omsi-kyb` passes with self-authored fixtures (commit `f33bc2d1`: 11 tests).
- [x] Every `.kyb` file of the installation is parsed without error (2 of 2); the structure, counts and open questions are in the spec page.
- [x] The spec page's status line and parser metadata match the code (`opts_omsi_kyb::parse`).
- [x] `docs/src/architecture/crate-graph.md` shows the crate and its one dependency (`opts-omsi-scan`); no consumers exist yet.
- [x] `python3 scripts/structure_audit.py check` exits 0.

## Review (2026-12-24)

Review note: [review-117-2026-12-24.md](../research/review-117-2026-12-24.md). Verdict: needs fixes first.

Spec fixes 1 and 2 of the review applied on 2026-12-25. Whether to change the code comment in `engine_config.rs` is left to the owner.
