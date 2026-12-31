---
id: ISS-112
type: task
title: "Reader for `.ocu` files"
status: in-progress
resolution: null
priority: low
severity: minor
milestone: null
epic: null
blocked_by: []
relates_to: []
commits: [3a0cf23d, 640a5511]
labels: []
created: 2026-11-27
updated: 2026-12-29
---

# ISS-112: Reader for `.ocu` files

| Field | Value |
| :--- | :--- |
| **Issue** | ISS-112 (owner decision, 2026-11-27; gives the spec-only type of ISS-104 a crate and a reader issue) |
| **Severity** | minor (format coverage; no player-visible change yet) |
| **Milestone** | none yet; to be assigned by the owner |
| **Status** | in review: reader on `master` (`3a0cf23d`, fixes `640a5511`, 9/9 installed files parse); tests and clippy passed 2026-12-29; spec page 🟡 draft awaiting human review |

## Problem

The `.ocu` files (9 in the installation, per the 2026-11-27 inventory) have a spec page,
`docs/src/formats/text/misc-types.md`, but no code reads them. Status: named in misc-types; the parser module the spec names does not exist; no reader.

## Goal

A reader in `opts-omsi-ocu` that parses the format into typed data. It is built on the reader
foundation of ISS-109 (to be decided in stage 1). The owner decided to keep one crate per file type; the crate is
the home of this reader.

## Stages

1. **Research.** Confirm the layout from the installation by observation only (counts, sizes and key
   names; no copied text, ADR-0002). Record the findings on the spec page, with evidence tags.
2. **Reader.** Parse the format into typed data. Tests use self-authored fixtures. No OMSI content
   goes into the repository.
3. **Spec and metadata.** Set the spec page's status to match the code, and make its parser metadata
   name `opts-omsi-ocu` (ISS-103 covers the drifted metadata of the other pages).

## Done when

- [x] `cargo test -p opts-omsi-ocu` passes with self-authored fixtures (commit 3a0cf23d: 17 tests, 10 error and 7 typed-reading).
- [x] Every `.ocu` file of the installation is parsed without error: 9 of 9 (census of 2026-11-29, recorded on the spec page).
- [x] The spec page's status line and parser metadata match the code (commit after 3a0cf23d, `docs(formats, ISS-112)`).
- [ ] `docs/src/architecture/crate-graph.md` shows the consumers of the crate: N/A for now, the crate has no consumer yet (the graph lists the crate itself, 0 differences).
- [x] `python3 scripts/structure_audit.py check` exits 0 (commit 3a0cf23d).

## Review (2026-12-24)

Review note: [review-112-2026-12-24.md](../../../dev/research/review-112-2026-12-24.md). Verdict: needs fixes first.
