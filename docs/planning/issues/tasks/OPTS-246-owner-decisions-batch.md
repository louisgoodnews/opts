---
id: OPTS-246
type: task
title: "Owner decisions open after the 2026-12-27 research"
status: done
resolution: completed
priority: high
severity: null
milestone: null
epic: null
blocked_by: []
relates_to: [OPTS-221, OPTS-223, OPTS-243, OPTS-240]
commits: [01341e89]
labels: []
created: 2026-12-27
updated: 2026-12-31
---

# OPTS-246: Owner decisions open after the 2026-12-27 research

| Field | Value |
| :--- | :--- |
| **Priority** | P1 |
| **Milestone** | none |
| **Status** | decided 2026-12-27 by the agent: items 1 to 4 decided. Records [0075](../../../decisions/0075-counting-allocator-via-stats-alloc.md) and [0076](../../../decisions/0076-integer-float-strict.md); OPTS-221, OPTS-223, OPTS-243 and OPTS-240 carry the consequences. |
| **Area** | process and tooling |
| **Source** | docs/dev/research/owner-questions-2026-12-27.md |

## Summary

Four decisions block work: (1) integer to float widening in the checker (OPTS-221), (2) the host surface for vehicles and persons (OPTS-221, depends on OPTS-223), (3) the counting allocator for benches (OPTS-240, and OPTS-182 cites a missing ADR 0071), (4) whether Chrono overlay tiles reuse the base parse (OPTS-243). Each option and a recommendation is in the research note.

## Acceptance criteria

- Each decision recorded in its ticket and, where it changes a rule, in docs/decisions/.
- OPTS-221 host surface split into the parts that can close now and the parts that wait for OPTS-223.
- OPTS-182 points at a real decision record.

## Decisions (2026-12-27, by the agent)

1. **Widening:** strict. `int` and `float` do not mix. [0076](../../../decisions/0076-integer-float-strict.md). Follow-up in [OPTS-221](OPTS-221-checker-static-types-with-inference-object-kind-ownership-declared-out.md).
2. **Host surface:** fields per kind now, no new field, typed handles after OPTS-223; placeholders listed with the ticket that supplies each. See [OPTS-221](OPTS-221-checker-static-types-with-inference-object-kind-ownership-declared-out.md) and [OPTS-223](OPTS-223-engine-boundary-read-snapshot-manifest-command-buffer-applied-after-th.md).
3. **Allocator:** `stats_alloc`, no OPTS `unsafe`. [0075](../../../decisions/0075-counting-allocator-via-stats-alloc.md). OPTS-182 now points there.
4. **Chrono overlays:** reuse the base parse, prefetch window 2. Count of overlay tiles unknown. [OPTS-243](OPTS-243-owner-decision-chrono-overlay-tile-prefetch.md).

Acceptance criteria: each decision is in its ticket; the two that change a rule have a record (0075, 0076); OPTS-221 is split into what closes now and what waits for OPTS-223; OPTS-182 points at a real record.

Not decided here: item 5 (OPTS-245, the hook) is decided in its own ticket and is not installed.
