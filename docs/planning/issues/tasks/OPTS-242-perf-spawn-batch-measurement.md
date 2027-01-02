---
id: OPTS-242
type: task
title: "measure the apply cost of tile spawns before any spawn batch"
status: backlog
resolution: null
priority: high
severity: null
milestone: M-0189
epic: null
blocked_by: []
relates_to: []
commits: []
labels: []
created: 2026-12-27
updated: 2027-01-02
---

# OPTS-242: measure the apply cost of tile spawns before any spawn batch

| Field | Value |
| :--- | :--- |
| **Priority** | P1 |
| **Milestone** | [M-0189](../../../src/roadmap/phase-20/M-0189.md) (phase 20) |
| **Status** | open, partly done: micro bench measured on branch `agent/iss242` (result below, 2026-12-31). Spandau profile run still open: needs the owner's machine |
| **Area** | performance, tile spawn |

## Summary

[OPTS-170](OPTS-170-perf-n6-spawn-batches.md) asks for a 40 % cut in apply time per 1,000 entities, measured on Spandau with the `profile` layer. OPTS uses no `spawn_batch` or `insert_batch` today (grep of `crates/`: no hit), and the 500-entity batch size comes from the profiling doc as a suggestion, not a measurement. The desk note `docs/dev/research/iss157-161-170-spawn-cost-2026-12-23.md` (sections 4 and 6) gives the procedure.

## Acceptance criteria

- Read the Bevy 0.20 release notes and migration guide (not read on 2026-12-23: bevy.org refused the connection). Record any change to `spawn_batch`, `StaticTransformOptimizations` or the hierarchy in the OPTS-170 note.
- Micro bench in `crates/opts-benchmark`: 1,000 entities with three parts each, `spawn` per part against `spawn_batch`. Parents spawned first. Time the World apply only.
- Spandau baseline with `OPTS_SYSTEM_TIMING` (`profile` layer, five repetitions, `performance-measurement-protocol.md`). Record the `ApplyDeferred` systems and the `tile.elements.objects` span.
- Decision rule as in OPTS-170: falsified if apply time per 1,000 entities falls by less than 40 %.

## Owner note

The Spandau profile run needs the owner's machine and game data. The agent cannot run it.

## Clean-room note

Spandau is run from the owner's installation; no OMSI asset is copied (ADR-0002).

## Result (2026-12-31, micro bench)

- Bench: `crates/opts-benchmark/benches/spawn_batch.rs` (`cargo bench -p opts-benchmark --bench spawn_batch`). 1,000 parents, three parts each; World apply only; criterion 20 samples, 1 s warm-up, 3 s measurement.
- `spawn_per_part` median 233.75 µs; `spawn_batch` median 176.39 µs. Reduction about 24.5 %.
- Decision rule (OPTS-170, 40 %): **falsified for this micro bench**. The batch path is not 40 % cheaper.
- Deviation: `PartOf` is a plain component, not the `ChildOf` relationship. Relationship hooks are not measured. Parents come from `spawn_batch` as `Entity` ids; `Commands::spawn_batch` returns no ids and was not measured.
- Not read: Bevy 0.20 release notes and migration guide. `bevy.org` does not resolve from this session (WebFetch: ENOTFOUND, 2026-12-31).
- Open: Spandau baseline with `OPTS_SYSTEM_TIMING` (five repetitions) needs the owner's machine and game data. The agent cannot run it.

## Decision brief (2026-12-31)

Two open questions.

### Q1. Who runs the Spandau profile baseline (five repetitions with `OPTS_SYSTEM_TIMING`)?
- **a. Owner runs it on their machine (recommended).** Benefit: the decisive measurement, on the real pipeline. Cost: owner time and game data. Risk: none.
- **b. Close OPTS-170 on the micro bench alone.** Benefit: no further run. Cost: the decision rests on a bench that does not match production (see Q2). Risk: a wrong call in either direction.
- **c. Keep the ticket open and do nothing.** Benefit: no decision. Cost: the ticket goes stale.
- **Evidence:** micro bench: `spawn_per_part` 233.75 µs, `spawn_batch` 176.39 µs, a 24.5 % reduction, below the 40 % rule (ticket lines 49-51). Source: `crates/opts-benchmark/benches/spawn_batch.rs`.
- **Recommendation:** a. The micro bench already fails the 40 % rule, so no spawn-batch code should be written until Spandau shows a gain.
- **If the owner defers:** no batch code; OPTS-170 stays open.
- **Owner needs:** the five-repetition run and its numbers. The Bevy 0.20 release notes and migration guide were not readable (`bevy.org` did not resolve, ticket line 53). The owner can paste the relevant sections or confirm that `spawn_batch` and the hierarchy did not change.

### Q2. Should the micro bench be re-run with the `ChildOf` relationship instead of the plain `PartOf` component?
- **a. Yes (recommended).** Benefit: matches the hierarchy if production uses relationships. Cost: a small bench change. Risk: none.
- **b. No.** Benefit: nothing. Cost: the deviation stands. Risk: the 24.5 % result may not hold for relationship hooks.
- **Evidence:** ticket line 52 (relationship hooks not measured).
- **Owner needs:** nothing; the agent can do this without owner input.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Open on 2027-01-02, not decided. Recommendation: Run the Spandau profile five times; see [0096](../../../decisions/0096-owner-decisions-2027-01-02-performance.md).
- **Q2.** Decision 2027-01-02: Repeat the micro bench with `ChildOf`; see [0096](../../../decisions/0096-owner-decisions-2027-01-02-performance.md).
