---
id: OPTS-162
type: task
title: "Allocation per traffic step and per bake: measure before choosing an allocator"
status: blocked
resolution: null
priority: high
severity: null
milestone: M-0191
epic: null
blocked_by: []
relates_to: []
commits: []
labels: []
created: 2026-12-11
updated: 2027-01-02
---

# OPTS-162: Allocation per traffic step and per bake: measure before choosing an allocator

| Field | Value |
| :--- | :--- |
| **Priority** | P1 |
| **Milestone** | [M-0191](../../../src/roadmap/phase-20/M-0191.md) (phase 20) |
| **Status** | blocked: the 50 % target and the p50 and p99 check need traffic bench runs on an idle machine. |
| **Audit** | [perf-paradigms-2026-12-11](../../../dev/audits/perf-paradigms-2026-12-11.md) §1.1 item 8; §4 item 3 |

## Summary

The traffic step allocates `Vec` and `HashMap` values in every phase (`crates/opts-traffic/src/agent/step.rs:19-27`, `gaps.rs`); `flush` drains and sorts a `HashMap` per bake (`crates/opts-bevy-instancing/src/bake.rs:92-95`). `mimalloc` is not in the dependency list.

## Owner decision (2026-12-11)

R8 approved: go ahead with allocation and scratch-buffer reuse. Measure allocation counts before choosing an allocator.

## Acceptance

- Allocation count per step and per bake recorded before and after.
- No p50 or p99 regression in the traffic bench.
- Allocator decision recorded; no global allocator added without it.

## Research (2026-12-23)

Desk research note: [iss162-178-sim-data-structures-2026-12-23](../../../dev/research/iss162-178-sim-data-structures-2026-12-23.md).

- Answered: allocation sites per step and per bake, with file:line (section 2.1, 2.2); counting options and licences `stats_alloc` MIT, `dhat` MIT OR Apache-2.0 (section 2.3); unsafe: OPTS-182 does not name bench code, precedent `fuzz_parsers.rs:18`.
- Proposed go: buffer reuse (already approved, R8). Measure first: allocator choice; no `mimalloc` without the count.
- Bench proposed: `crates/opts-benchmark/benches/traffic_alloc.rs` with `stats_alloc` (section 2.4).
- Open for the owner: whether a bench counter may use `unsafe` (OPTS-182 scope). Open for measurement: allocation counts per step and per bake (idle machine).

## Measurement (2026-12-25)

[iss162-allocations-2026-12-25](../../../dev/research/iss162-allocations-2026-12-25.md): 1,181.5, 5,646.1 and 11,225.3 allocations and reallocations per step at 1k, 5k and 10k agents. Per bake: not measured.

## Measurement (2026-12-31)

Per bake, `StaticMerger::flush` and the `bake` calls that fill it, counted with `stats_alloc` in
`crates/opts-bevy-instancing/tests/bake_allocations.rs` (decision [0075](../../../decisions/0075-counting-allocator-via-stats-alloc.md)).
The file is its own test binary, so the counting allocator affects that test only. Synthetic parts:
4-vertex quads, 8 materials, placed over a 512 m square (8 × 8 merge cells of 64 m). Setup and the
commands queue are outside the counted regions; one warm-up bake runs first. Debug profile, no
`unsafe` in OPTS.

| Parts | Merged entities | `flush`: allocations / reallocations / bytes | `bake` loop: allocations / reallocations / bytes |
| :--- | :--- | :--- | :--- |
| 100 | 66 | 138 / 22 / 134,624 | 270 / 136 / 56,020 |
| 1,000 | 72 | 150 / 22 / 142,208 | 294 / 1,056 / 198,748 |
| 10,000 | 72 | 150 / 22 / 142,208 | 294 / 2,208 / 2,569,948 |

Reading:

- `flush` cost follows the number of merged meshes, not the number of parts: about two blocks per
  merged entity plus the drained group list. The vertex and index buffers are moved into each `Mesh`,
  so `flush` does not copy them.
- The reallocations grow with the parts, and they come from the `bake` loop (`Vec` growth in
  `extend`), not from `flush`.

Buffer reuse in `flush` (step 4 of the ticket plan): **not done.** The allocations `flush` makes are
Bevy `Mesh`, `Assets` and `Commands` bookkeeping per group, and the drained group list. The vertex
buffers are owned by the mesh asset afterwards, so reusing them would need a copy or a change of
ownership. That is not a small change. The count is recorded only.

Still open: the p50/p99 check of the traffic bench, and the allocator decision (no global allocator
in the product; the counting allocator is a dev-dependency of one test binary).

## Decision brief (2026-12-31)

Prepared by a desk-research agent from the ticket and the linked notes. Nothing here is decided. No build or bench was run; the counts below are copied from the ticket's measurement sections and marked as such.

**Evidence, cited by the ticket (not re-run by me).** Per step: 1,181.5, 5,646.1 and 11,225.3 allocations and reallocations at 1k, 5k and 10k agents (`docs/dev/research/iss162-allocations-2026-12-25.md`). Per bake: `flush` makes about 138 to 150 allocations and 22 reallocations, nearly constant from 1,000 to 10,000 parts; the `bake` loop makes 294 allocations and 2,208 reallocations at 10,000 parts and 2.57 MB (ticket, 2026-12-31). The counting test exists: `crates/opts-bevy-instancing/tests/bake_allocations.rs:1-5` (verified), and `stats_alloc` is a dev-dependency of that crate (verified in `crates/opts-bevy-instancing/Cargo.toml`).

**Code pointers (verified).** `crates/opts-bevy-instancing/src/bake.rs:92-95` (`flush` drains and sorts groups). `crates/opts-traffic/src/agent/step.rs:19-27` (per-step `Vec` values, as the ticket says).

### Question 1. Should the product use a global allocator (for example `mimalloc`)?

- **(A) No, not now.** Benefit: no product-wide change; the counts show the bake growth is in the code, not the allocator. Cost: traffic p50 may stay as it is. Risk: low.
- **(B) Add `mimalloc` globally.** Benefit: fewer allocator calls across the game. Cost: a C build dependency, and no measurement ties it to traffic. Risk: moderate; it affects every crate.
- **(C) Use a counting allocator only in a bench or test** (already the case).

**Recommendation: (A).** The ticket itself says no global allocator without a recorded decision; the measurements point at the `Vec` growth in `bake` and the per-step `Vec`s, which a code change can remove.

**If the owner defers:** nothing changes; no global allocator is added.

**Owner provides:** the decision to record "no global allocator" in the ticket.

### Question 2. Should buffer reuse in `flush` be done?

- **(A) Yes, reuse the vertex and index buffers.** Cost: the buffers are moved into each `Mesh` asset, so reuse needs a copy or a change of ownership; the ticket calls this "not a small change". Risk: copying costs as much as allocating.
- **(B) No for `flush`; pre-size the `bake` vectors instead.** The ticket's own data says the reallocations come from `Vec` growth in `extend` inside `bake`, not from `flush`. Pre-sizing those vectors is a small, testable change (untested by me; it needs a build).
- **(C) Close the allocation work with the recorded counts.**

**Recommendation: (B), then re-measure with `bake_allocations.rs`.** If the reallocation count does not fall, choose (C).

**If the owner defers:** the counts stay recorded; the ticket stays in progress.

**Owner provides:** the decision; a build and a test run come later.

### Question 3. What allocation reduction counts as success, and which idle-machine window runs the traffic bench?

The ticket has no numeric target for the per-step reduction and no p50/p99 acceptance number beyond "no regression". Options: (A) set a reduction target now, for example 50 % fewer allocations per step, with the owner confirming; (B) accept "no regression" only. **Recommendation: (A)**, because without a number the ticket cannot close. The p50/p99 check needs an idle machine; the owner should name a window.

**Owner provides:** the target number and the window.

### Also for the owner: the counting-allocator decision

`stats_alloc` was chosen by the agent on 2026-12-27 (OPTS-240, option (a); record 0075). The supply-chain check was recorded on 2026-12-31. The owner should confirm that choice, because the ticket's "no `unsafe` without a decision" rule depends on it.

**Evidence gaps.** I did not re-run any allocation count or bench; the numbers in this brief come from the ticket and the linked record.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: No global allocator; see [0096](../../../decisions/0096-owner-decisions-2027-01-02-performance.md).
- **Q2.** Decision 2027-01-02: Pre-size the vectors in `bake`; leave `flush` alone; see [0096](../../../decisions/0096-owner-decisions-2027-01-02-performance.md).
- **Q3.** Decision 2027-01-02: The target is 50 % fewer allocations per step, with no p50 or p99 regression; see [0096](../../../decisions/0096-owner-decisions-2027-01-02-performance.md).

## Swarm b08 (2027-01-02)

2027-01-02 swarm b08: blocked, the 50 % target and the p50 and p99 check need traffic bench runs on an idle machine. Checked on `origin/master`: counts before the change are recorded (per step and per bake); no count after a change and no p50 or p99 comparison exist. Open code work (decision [0096](../../../decisions/0096-owner-decisions-2027-01-02-performance.md)): fewer allocations per step (target 50 %) and pre-sized vectors in `bake`. "No global allocator" is decided (Q1).
