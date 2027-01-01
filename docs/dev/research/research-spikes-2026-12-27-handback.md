# Hand-back: five research spikes, 2026-12-27

Branch `agent/research-spikes-2026-12-27`, created from `origin/master` (`950a43d7`). Docs only: no Rust code, no cargo run, no bench run, no game run. Every answer is a desk answer from code reading and the 2026-12-23 desk notes. Where a spike needs a measurement, it says so and has a follow-up ticket.

## Spikes

| Spike | Ticket | Answer note | Status | Open items (ticket) |
| :--- | :--- | :--- | :--- | :--- |
| Script tape (N3) | [OPTS-167](../../planning/issues/tasks/OPTS-167-perf-n3-script-tape.md) | [iss162-178 desk note, "Spike answers, 2026-12-27"](iss162-178-sim-data-structures-2026-12-23.md) | Answered on desk: no-go for the tape as specified. Open: dispatch share | [OPTS-236](../../planning/issues/tasks/OPTS-236-perf-ai-traffic-writes-per-frame.md) (AI `writes()` per frame), [OPTS-237](../../planning/issues/tasks/OPTS-237-perf-script-vm-dispatch-bench.md) (dispatch bench) |
| Index sidecar (N5) | [OPTS-169](../../planning/issues/tasks/OPTS-169-perf-n5-index-sidecar.md) | [iss163-175 desk note, "Spike answer, 2026-12-27"](iss163-175-file-read-and-derived-store-2026-12-23.md) | Answered on desk: no-go for the offset sidecar as specified. Open: scanner allocation count | [OPTS-241](../../planning/issues/tasks/OPTS-241-perf-tile-scan-allocation-count.md) (blocked by [OPTS-240](../../planning/issues/tasks/OPTS-240-owner-decision-unsafe-counting-allocator.md)), [OPTS-243](../../planning/issues/tasks/OPTS-243-owner-decision-chrono-overlay-tile-prefetch.md) (owner decision) |
| Spawn batches (N6) | [OPTS-170](../../planning/issues/tasks/OPTS-170-perf-n6-spawn-batches.md) | [iss157-161-170 desk note, "Spike answer, 2026-12-27"](iss157-161-170-spawn-cost-2026-12-23.md) | Answered on desk: no batch format until apply cost is measured. Open: apply-cost measurement, Bevy 0.20 release notes | [OPTS-242](../../planning/issues/tasks/OPTS-242-perf-spawn-batch-measurement.md) (Spandau run needs the owner's machine) |
| Arc-length tables (N8) | [OPTS-172](../../planning/issues/tasks/OPTS-172-perf-n8-arc-length-tables.md) | [iss162-178 desk note, "Spike answers, 2026-12-27"](iss162-178-sim-data-structures-2026-12-23.md) | Answered on desk: no-go for the cumulative table (closed form; 1e-9 m unreachable on curved lanes); small go to cache lane samples | [OPTS-238](../../planning/issues/tasks/OPTS-238-perf-lane-sample-cache-and-obstacle-pass.md) (obstacle-pass bench; memory per lane needs the owner's maps) |
| Collision grids (N9) | [OPTS-173](../../planning/issues/tasks/OPTS-173-perf-n9-class-collision-grids.md) | [iss162-178 desk note, "Spike answers, 2026-12-27"](iss162-178-sim-data-structures-2026-12-23.md) | Answered on desk: traffic half no-go (no consumer); static CSR waits for the 1.5× bench | [OPTS-239](../../planning/issues/tasks/OPTS-239-perf-collision-grid-csr-bench.md) (CSR bench) |

## Owner decisions opened (no guess made)

- [OPTS-240](../../planning/issues/tasks/OPTS-240-owner-decision-unsafe-counting-allocator.md): counting allocator for benches and tests (`stats_alloc`, no `unsafe`, or a test/bench allowance under OPTS-182). Blocks OPTS-241 and the allocation counts of OPTS-162. OPTS-182 cites an exception record (ADR 0071) that does not exist; that is recorded in the ticket.
- [OPTS-243](../../planning/issues/tasks/OPTS-243-owner-decision-chrono-overlay-tile-prefetch.md): whether Chrono-overlay tiles reuse the prefetched base parse.

## Files changed

- Desk notes, one section each: `docs/dev/research/iss162-178-sim-data-structures-2026-12-23.md`, `docs/dev/research/iss163-175-file-read-and-derived-store-2026-12-23.md`, `docs/dev/research/iss157-161-170-spawn-cost-2026-12-23.md`.
- Tickets: OPTS-167, OPTS-169, OPTS-170, OPTS-172, OPTS-173 (status rows); new OPTS-236 to OPTS-243.
- `docs/dev/BOARD.md`: spike lines, new follow-up lines, changelog, last-updated line.
- This file.

## Commits

- `fe289ebd` docs(research): start five perf spikes, status and board
- `0f94f3ec` docs(research): answer five perf spikes on the desk; open follow-up tickets OPTS-236 to OPTS-243

This file is committed on top of `0f94f3ec`. A commit cannot record its own hash, so the final hash is in the caller's report.

## Gate and merge

- `origin/master` (`950a43d7`) is already an ancestor of this branch: no merge commit is needed.
- Owner change of the same day: no full gate. Only the non-building modules run: `python scripts/local_ci.py --only 10-hygiene,20-docs,25-structure,30-script-tests`. No cargo, no build lock, no `locked_gate.py`, no full `local_ci.py`. Results are in the caller's report.
- Modules not run: all others (the build and test modules), by instruction.
- The merge into `master` in the main checkout and the push were not done from this worktree (the sandbox refuses git commands outside the worktree). See the caller's report.
