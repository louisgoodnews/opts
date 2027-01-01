---
id: OPTS-326
type: epic
title: "Epic: benchmark provenance and replay-driven measurement (P3, P5, P6)"
status: backlog
resolution: null
priority: high
severity: null
milestone: null
epic: null
blocked_by: []
relates_to: [OPTS-165, OPTS-163, OPTS-164, OPTS-168, OPTS-161]
commits: []
labels: [research, performance]
created: 2026-12-31
updated: 2026-12-31
---

# OPTS-326: Epic: benchmark provenance and replay-driven measurement (P3, P5, P6)
## Description

Every later speed decision needs a number that can be checked: the same work each run (replay), a commit and machine on each figure (provenance), and gate timings known per module. Proposals P3, P5 and P6 in [cross-runtime-proposals-2026-12-31.md](../../../dev/research/cross-runtime-proposals-2026-12-31.md). No measurement has been run yet; the report's expectations are not results.

## Planned child tasks (not yet filed)

- Record one flight per map (Spandau, Gladbeck, Grundorf) as a replay and check its state hash over repeated runs (P3).
- Coefficient of variation of five live drives against five replays on an idle machine (P3).
- Provenance line for each performance figure in `docs/src/architecture/streaming-performance.md`, `instancing-research.md` and `performance-measurement-protocol.md`; advisory stale check in `planning.py check` (P5).
- Per-module wall time line in `target/local-ci/` and a summary table, no threshold (P6).

## Done when

- [ ] A replay reproduces the same state hash on three repetitions for each reference map.
- [ ] The coefficient of variation of the replay and live runs is reported with the machine state.
- [ ] Every performance figure in the three named pages has a provenance line, and the stale ones are listed.
- [ ] Ten gate runs on one commit give a per-module spread (P6).
