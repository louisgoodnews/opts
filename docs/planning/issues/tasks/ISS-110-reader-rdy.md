---
id: ISS-110
type: task
title: "Reader for `.rdy` files"
status: in-progress
resolution: null
priority: low
severity: minor
milestone: null
epic: null
blocked_by: []
relates_to: []
commits: [109c448a, 640a5511]
labels: []
created: 2026-11-27
updated: 2026-12-29
---

# ISS-110: Reader for `.rdy` files

| Field | Value |
| :--- | :--- |
| **Issue** | ISS-110 (owner decision, 2026-11-27; gives the spec-only type of ISS-104 a crate and a reader issue) |
| **Severity** | minor (format coverage; no player-visible change yet) |
| **Milestone** | none yet; to be assigned by the owner |
| **Status** | in review: reader on `master` (`109c448a`, fixes `640a5511`); tests and clippy passed 2026-12-29; spec page 🟡 draft awaiting human review |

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

## Stage record

- **Stage 1 (research), done 2026-11-29.** Decision **(a)**: the `.rdy` is an `.o3d` container and the
  existing `opts-omsi-binary` reader parses it. Header bytes `84 19 07 01` (7,403 files), `84 19 05 01`
  (794), `84 19 06 01` (1). The `.o3d` reader parses 8,197 of 8,198 files; the one failure is
  `UnsupportedVersion(6)`. Evidence on the spec page, `docs/src/formats/text/misc-types.md#rdy`.
  The file count is 8,198, not the 5,590 of the 2026-11-27 inventory: not yet explained.
- **Stage 2 (reader), done.** `opts-omsi-rdy::parse` delegates to `opts_omsi_binary::formats::o3d::parse`.
  Tests in `crates/opts-omsi-rdy/tests/reader.rs` use fixtures built in code.
- **Stage 3 (spec and metadata), done.** The spec's `.rdy` entry names `opts-omsi-rdy` and the function;
  the crate graph row and node are updated.
- Commit: see the git log of `agent/iss110-rdy` (the reader commit `feat(opts-omsi-rdy, ISS-110)` and
  the docs commit that records this).

## Review (2026-12-24)

Review note: [review-110-2026-12-24.md](../../../dev/research/review-110-2026-12-24.md). Verdict: needs fixes first.
