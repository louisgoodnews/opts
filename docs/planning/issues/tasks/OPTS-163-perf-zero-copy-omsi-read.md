---
id: OPTS-163
type: task
title: "OMSI tiles and meshes are read whole and bone payloads are copied"
status: backlog
resolution: null
priority: medium
severity: null
milestone: M-0192
epic: null
blocked_by: []
relates_to: []
commits: []
labels: []
created: 2026-12-11
updated: 2027-01-02
---

# OPTS-163: OMSI tiles and meshes are read whole and bone payloads are copied

| Field | Value |
| :--- | :--- |
| **Priority** | P2 |
| **Milestone** | [M-0192](../../../src/roadmap/phase-20/M-0192.md) (phase 20) |
| **Status** | open: approved 2026-12-11; the owner chose margin B on 2026-12-25 (see Margin below); the measurement needs the three installed maps and has not been run; no implementation commit |
| **Decision memo** | decision memo: docs/dev/research/decision-memos-2026-12-27.md |
| **Audit** | [perf-paradigms-2026-12-11](../../../dev/audits/perf-paradigms-2026-12-11.md) §1.1 item 9; §4 items 7, 8 |

## Summary

Whole-file reads with `std::fs::read` (`crates/opts-omsi-reader/src/read.rs:32`, `crates/opts-bevy/src/map_stream/parse.rs:28`); bone payload copy at `crates/opts-omsi-binary/src/formats/o3d/chunks.rs:132`. The parse runs off the frame thread, so the gain is likely small (audit estimate, not measured).

## Owner decision (2026-12-11)

R9 approved for measurement only: measure the parser and cold-load gain first. No build of the zero-copy path (C2) until the measurements justify it.

## Margin (owner decision, 2026-12-25)

Margin B of the [margin proposal](../../../dev/research/iss163-margin-proposal-2026-12-25.md):

- Cold load at least 10 % lower on 2 of 3 maps and worse on none, **and** the tile bytes bench at least 30 % faster.
- Before anything is built: the read and parse spans must be at least 20 % of the load on 2 maps, otherwise no-go.

## Acceptance

- Parser benches and cold load of three maps before and after.
- Proceed only if the margin set by the owner is met.
- Safe reader first; `unsafe` only after Q3 and ADR 0071.

## Research (2026-12-23)

Full note: [iss163-175 file read and derived store](../../../dev/research/iss163-175-file-read-and-derived-store-2026-12-23.md).

- Premise: `opts-omsi-reader/src/read.rs:32` is not on the map path (no production caller). The map tile read is `map_stream/parse.rs:28` on the pool. O3D, texture, terrain and the tile fallback reads run on the frame thread and were not in this issue (note §2.1).
- Safe copy removals identified, none needing `unsafe` (note §2.2, C2 to C11). Their cost is not measured.
- mmap: memmap2 says modification of the file is undefined behaviour and truncation gives SIGBUS (note §6). Proposed: no-go for mmap.
- Proposed: measure first (read plus copy share of cold load, threshold 10 % proposed for the owner; note §8).
- ADR 0071 is the replay format, not the unsafe exception (OPTS-182 is wrong on this).

## Decision brief (2026-12-31)

Prepared by a desk-research agent from the ticket and linked notes. Nothing here is decided; no measurement was run (it needs the owner's installed maps).

**Premise check.** The read sites exist: `crates/opts-omsi-reader/src/read.rs:32` (`std::fs::read`, verified), `crates/opts-bevy/src/map_stream/parse.rs:28` (verified, pool task), `crates/opts-omsi-binary/src/formats/o3d/chunks.rs:132` (`to_vec` copy, verified). The ticket's claim that the reader at `read.rs:32` is on the map path is doubtful: the state note found no production caller of that chain (second-hand; its grep covered direct callers only). The ticket's Chrono-overlay double read is already gone (`crates/opts-world-load/src/job/lookup/tiles.rs:74-84` applies overlays in memory, verified). Prefetch count is now 2 to 8 (state note, commit `6efed867`), which changes the cold-load numbers.

### Question 1. Run the three-map cold trace now, and accept the margin as the go/no-go rule?

- **(A) Run the trace first (recommended).** Read and parse spans must reach 20 % of cold load on two maps before any build (owner margin B, 2026-12-25). Benefit: a real decision. Cost: owner machine, three installed maps, one span addition (a later build). Risk: none beyond time.
- **(B) Close as no-go now,** on the expectation from the state note that the texture and mesh build is the larger part. Benefit: no work. Risk: a wrong close if the read share is larger than expected.
- **(C) Build the safe copy removals now.** Not allowed by the ticket (no build before measurement). Not recommended.

**Recommendation: (A).** The state note expects no-go, so the likely result is cheap to confirm.

**If the owner defers:** the ticket stays in backlog; nothing else depends on it except OPTS-175 (no crate).

**Owner provides:** one cold-load trace of three maps on the owner's machine, with the spans `tile.read_parse`, `terrain.read`, `o3d.read_parse` and `tex.read` (as the state note lists them).

### Question 2. Which three maps are the reference set?

The ticket does not name them. BOARD records Köln as the only cold measurement (`docs/planning/BOARD.md:320`, verified). The instancing research used Spandau, Gladbeck and Grundorf. Options: (A) Köln plus two maps; (B) the instancing set (Spandau, Gladbeck, Grundorf); (C) a set that includes Aachen (which the state note says is not in the margin plan).

**Recommendation: use the same set as OPTS-186 (the two other reference maps) plus Köln,** so one campaign serves OPTS-163, 164, 165 and 168. The owner names the two maps.

**If the owner defers:** no measurement; the margin test cannot run.

**Owner provides:** the three map names and the installed game data.

### Question 3. Which `unsafe` rule applies, and what ADR is the reference?

The ticket says "`unsafe` only after Q3 and ADR 0071". ADR 0071 is the replay format (`docs/decisions/0071-replay-format.md`, status proposed), not an unsafe exception. The unsafe exception is OPTS-182 (M-0197, `opts-omsi-view`), which is itself done, and the memory-mapping crate is not created. Options: (A) correct the ticket to cite the OPTS-182 record; (B) keep the wrong reference. **Recommendation: (A), and no memory mapping.** The state note cites the `memmap2` documentation: modifying the file is undefined behaviour and truncation gives SIGBUS (second-hand, not re-read).

**Owner provides:** confirmation that mmap is out of scope.

**Evidence gaps.** The margin numbers and the "20 % ceiling" come from the owner decision recorded in the ticket (verified text). Nothing was measured.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: Trace first. Read and parse must reach 20 % of cold load on two maps before anything is built; see [0096](../../../decisions/0096-owner-decisions-2027-01-02-performance.md).
- **Q2.** Decision 2027-01-02: The reference maps are Köln, Spandau and Bad Hügelsdorf; see [0096](../../../decisions/0096-owner-decisions-2027-01-02-performance.md).
- **Q3.** Decision 2027-01-02: Cite OPTS-182 instead of ADR 0071; no memory mapping; see [0096](../../../decisions/0096-owner-decisions-2027-01-02-performance.md).
