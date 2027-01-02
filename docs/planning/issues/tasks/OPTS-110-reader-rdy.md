---
id: OPTS-110
type: task
title: "Reader for `.rdy` files"
status: blocked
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
updated: 2027-01-02
---

# OPTS-110: Reader for `.rdy` files

| Field | Value |
| :--- | :--- |
| **Issue** | OPTS-110 (owner decision, 2026-11-27; gives the spec-only type of OPTS-104 a crate and a reader issue) |
| **Severity** | minor (format coverage; no player-visible change yet) |
| **Milestone** | none yet; to be assigned by the owner |
| **Status** | blocked: the owner's sign-off of the spec page, and the name of the version 6 file needs the OMSI install |

## Problem

The `.rdy` files (5,590 in the installation, per the 2026-11-27 inventory) have a spec page,
`docs/src/formats/text/misc-types.md`, but no code reads them. Status: named in misc-types; cached terrain mesh the spec says is a valid `.o3d`; no reader.

## Goal

A reader in `opts-omsi-rdy` that parses the format into typed data. It is built on the reader
foundation of OPTS-109 (binary (the spec says `.o3d` format; confirm in stage 1)). The owner decided to keep one crate per file type; the crate is
the home of this reader.

## Stages

1. **Research.** Confirm the layout from the installation by observation only (counts, sizes and key
   names; no copied text, ADR-0002). Record the findings on the spec page, with evidence tags.
2. **Reader.** Parse the format into typed data. Tests use self-authored fixtures. No OMSI content
   goes into the repository.
3. **Spec and metadata.** Set the spec page's status to match the code, and make its parser metadata
   name `opts-omsi-rdy` (OPTS-103 covers the drifted metadata of the other pages).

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
- Commit: see the git log of `agent/iss110-rdy` (the reader commit `feat(opts-omsi-rdy, OPTS-110)` and
  the docs commit that records this).

## Review (2026-12-24)

Review note: [review-110-2026-12-24.md](../../../dev/research/review-110-2026-12-24.md). Verdict: needs fixes first.

## Decision brief (2026-12-31)

Prepared by the decision-prep pass (group 04). Nothing here is decided. Evidence read in this pass: the Stage record in this ticket (lines 57-69), the review verdict in this ticket (line 73, "needs fixes first"), and `docs/dev/research/review-110-2026-12-24.md` by name only (unverified: not opened). Code pointers were not re-read (unverified).

Open questions: 3.

### Q1. Sign off the `.rdy` spec page so it leaves the 🟡 draft state?

The spec page says 🟡 draft and awaits human review. The 2026-12-24 review verdict is "needs fixes first"; the fixes are not recorded as done in this ticket.

- **(a) Owner reads the spec page after the review fixes are in, and marks it final.** Benefit: the format is then a documented contract. Cost: owner reading time. Risk: low.
- **(b) Owner accepts the draft as it is.** Benefit: fast. Cost: the draft's open points stay open in a "final" page. Risk: medium.
- **Recommendation: (a).** **If deferred:** the reader stays on `master`; the spec stays a draft. No code impact.
- **Owner needs to provide:** the sign-off, or a list of the review points to ignore.

### Q2. The file count: 8,198 `.rdy` files here, 5,590 in the 2026-11-27 inventory. Which number goes in the spec?

Stage 1 says the difference is "not yet explained". The inventory is superseded (OPTS-107), so the census value should be used.

- **(a) Use the census count with its date and mark the inventory figure as superseded.** Benefit: consistent with OPTS-107. Cost: none. Risk: none.
- **(b) Explain the gap first (scope or another install).** Benefit: a full explanation. Cost: one more scan. Risk: low.
- **Recommendation: (a)**, and list (b) as a follow-up in OPTS-107. **If deferred:** the spec carries 8,198 with a date, as the stage record implies; no reader change.
- **Owner needs to provide:** nothing.

### Q3. Accept the one failing file (`UnsupportedVersion(6)`) as a listed exception?

- **(a) Keep it listed as unsupported in the spec.** Benefit: honest coverage. Cost: none. Risk: low.
- **(b) Add support for version 6 in the `.o3d` reader.** Benefit: full coverage. Cost: format work on an unknown version; needs a fixture. Risk: medium.
- **Recommendation: (a)** until a consumer needs version 6. **If deferred:** the exception stays listed.
- **Owner needs to provide:** nothing, unless the version 6 file matters for a map.

### Decision order for this ticket
Q1, since it decides whether the `.rdy` format is treated as settled.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Open on 2027-01-02, not decided. Recommendation: Sign off after the review fixes; see [0095](../../../decisions/0095-owner-decisions-2027-01-02-formats-and-evidence.md).
- **Q2.** Decision 2027-01-02: The spec carries 8,198 with its date; 5,590 is marked as superseded; see [0095](../../../decisions/0095-owner-decisions-2027-01-02-formats-and-evidence.md).
- **Q3.** Decision 2027-01-02: The version 6 file stays listed as unsupported; see [0095](../../../decisions/0095-owner-decisions-2027-01-02-formats-and-evidence.md).

## Swarm b05 (2027-01-02)

2027-01-02 swarm b05: blocked, the spec page needs the owner's sign-off of the spec page (decision 0095), which no agent can give, and the one file that does not parse is listed by version and reason but not by name, which needs the install. Checked against the tree: review points 1 to 4 are in `misc-types.md`, the crate comment now names the stamp (`2f1ffedd`), and the Q2 and Q3 decisions are applied. Tests were not re-run.
