---
id: OPTS-321
type: epic
title: "Epic: Anima run speed and memory per instance"
status: blocked
resolution: null
priority: medium
severity: null
milestone: null
epic: null
blocked_by: [OPTS-262, OPTS-323]
relates_to: [OPTS-263, OPTS-322]
commits: []
labels: [docs, research]
created: 2026-12-31
updated: 2026-12-31
---

# OPTS-321: Epic: Anima run speed and memory per instance

## Description

Make Anima scripts cheap to run at fleet scale. Proposals P4 to P8 and P11 of the report
[anima-runtime-proposals-2026-12-31.md](../../../dev/research/anima-runtime-proposals-2026-12-31.md).

Planned child tasks (no files yet):

- Basic-block budget charging (P4), after decision D2 in [OPTS-323](../tasks/OPTS-323-anima-performance-spec-decisions.md).
- Static call depth for `tick` with preallocated frames (P5).
- Struct-of-arrays instance state with compile-time field slots (P6), after the part 3 layout question.
- Batched `tick` over instances of one type (P7), only after P6 is measured.
- Sleep and wake for quiet instances (P8), after a measurement of no-op ticks and decision D3.
- Units erased after checking (P11).

## Done when

- [ ] Instructions and ns per tick for a bus with all systems, and bytes per instance, are measured.
- [ ] Each child task above is filed, or dropped with a measured reason.
