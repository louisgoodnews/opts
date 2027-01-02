---
id: OPTS-368
type: task
title: "Reconcile hybrid event sourcing with traffic replay"
status: blocked
resolution: null
priority: medium
severity: null
milestone: M-0211
epic: null
blocked_by: [OPTS-365, OPTS-366]
relates_to: [OPTS-191]
commits: []
labels: []
created: 2027-01-02
updated: 2027-01-02
---

# OPTS-368: Reconcile hybrid event sourcing with traffic replay

## Description

Extend the existing OPTS-191 replay design rather than duplicating implementation. Preserve decision 0071 traffic scope and 64-step keyframes until an approved amendment.

Coordination: [GitHub #64](https://github.com/louisgoodnews/opts/issues/64), [platform reports PR #60](https://github.com/louisgoodnews/opts/pull/60). Milestone assignment and all-branch ID collision check pending before Ready.

## Done when

- [ ] Canonical field ownership and input log/event history/checkpoint compatibility specified
- [ ] Event offsets, RNG and pending waits restore consistently
- [ ] Recovery and same-build same-machine replay hash tests pass

## Resolution

Pending.
