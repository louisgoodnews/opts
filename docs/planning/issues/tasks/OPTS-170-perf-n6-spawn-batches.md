---
id: OPTS-170
type: task
title: "N6: pre-serialised spawn batches applied on the frame thread in chunks"
status: backlog
resolution: null
priority: high
severity: null
milestone: M-0189
epic: null
blocked_by: []
relates_to: [OPTS-242]
commits: []
labels: []
created: 2026-12-11
updated: 2027-01-02
---

# OPTS-170: N6: pre-serialised spawn batches applied on the frame thread in chunks

| Field | Value |
| :--- | :--- |
| **Priority** | P1 |
| **Milestone** | [M-0189](../../../src/roadmap/phase-20/M-0189.md) (phase 20) |
| **Status** | open: spike answered on desk 2026-12-27: no batch format until the apply cost is measured in [OPTS-242](OPTS-242-perf-spawn-batch-measurement.md). See "Spike answer, 2026-12-27" in the desk note |
| **Audit** | [perf-paradigms-2026-12-11](../../../dev/audits/perf-paradigms-2026-12-11.md) §5 N6 |

## Summary

Tile objects as a flat spawn batch built on the pool; the frame thread applies it per tile in chunks of about 500 entities (figure from `performance-profiling.md:40`).


## Owner decision (2026-12-11)

N6 decided 2026-12-11: research spike first (measure the apply cost before any batch format is built).
## Falsification

- Apply time per 1,000 entities falls by at least 40 % on Spandau, with the `profile` layer, or falsified.
- Handle indices stable across the batch; deterministic spawn order.

## Research (2026-12-23)

Desk research note: [spawn cost and tile coordinator, 2026-12-23](../../../dev/research/iss157-161-170-spawn-cost-2026-12-23.md).

- Answered: Bevy 0.20.x provides `Commands::spawn_batch` and `insert_batch`, with the bounds and the `ChildOf` case (§4.2). OPTS uses neither.
- Answered: transform static-subtree optimisation is on by default and not changed by OPTS (§4.3).
- Open: Bevy 0.20 release notes were not read (blocked). The 40 % falsifier needs the apply cost measured apart from recording: procedure in §4.5.
- Open for the owner: a micro bench, then a Spandau profile run on an idle machine.

## Decision brief (2026-12-31)

Prepared by a desk-research agent from the ticket and linked notes. Nothing is decided. A micro-bench result now exists.

**Evidence (verified in the ticket).** OPTS-242 (`status: open, partly done`, result 2026-12-31): `spawn_per_part` median 233.75 µs, `spawn_batch` median 176.39 µs for 1,000 parents with three parts each (World apply only). That is about 24.5 % less. The ticket's falsifier is 40 % on Spandau. The bench is `crates/opts-benchmark/benches/spawn_batch.rs` (verified). Game code does not use `spawn_batch` (grep of `crates/`, first matches only the bench; state note §2.3 agrees). The micro result is therefore below the threshold, but it is not the Spandau measurement the falsifier names.

### Question 1. Close N6 now, or run the Spandau profile first?

- **(A) Close N6 as falsified on the micro bench.** Benefit: no batch format to maintain. Cost: none. Risk: a real frame could have a larger apply share than the micro bench shows, because `ApplyDeferred` and the hierarchy are in play.
- **(B) Run the Spandau profile** (`OPTS_SYSTEM_TIMING`, five repetitions, `performance-measurement-protocol.md`), then decide (recommended). Benefit: the falsifier is tested on the named map. Cost: owner machine and game data. Risk: none.
- **(C) Build the batch format anyway.** Not recommended; the micro result is against it.

**Recommendation: (B), and if the apply share of a real frame is small, close as no-go.** **If the owner defers:** no format is built; the ticket stays open.

**Owner provides:** the Spandau profile run.

### Question 2. Bevy 0.20 changes to spawn and hierarchy

The ticket asks for the Bevy 0.20 release notes and migration guide, which were not read (`bevy.org` did not resolve on 2026-12-23 or 2026-12-31). **Recommendation:** an agent with web access reads them and records any change to `spawn_batch`, `StaticTransformOptimizations` or the hierarchy in the OPTS-170 note. **If the owner defers:** the note remains unverified.

**Evidence gaps.** Only the micro bench was run; its relationship choice (`PartOf` as a plain component, not `ChildOf`) differs from the game, as OPTS-242 states.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: Run the Spandau profile; if the apply share is small, close as no-go; see [0096](../../../decisions/0096-owner-decisions-2027-01-02-performance.md).
- **Q2.** Decision 2027-01-02: An agent reads the Bevy 0.20 notes and records any change; see [0096](../../../decisions/0096-owner-decisions-2027-01-02-performance.md).
