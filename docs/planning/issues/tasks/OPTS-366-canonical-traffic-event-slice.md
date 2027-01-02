---
id: OPTS-366
type: task
title: "Validate canonical traffic event vertical slice"
status: blocked
resolution: null
priority: high
severity: null
milestone: null
epic: null
blocked_by: [OPTS-365]
relates_to: []
commits: []
labels: []
created: 2027-01-02
updated: 2027-01-02
---

# OPTS-366: Validate canonical traffic event vertical slice

## Description

Coordinate M-0118 and existing event consumers. Evaluate TrafficEvent::ArrivedAtStop as the first slice; retain existing behavior and use a Bevy-independent public event contract.

Coordination: [GitHub #62](https://github.com/louisgoodnews/opts/issues/62), [platform reports PR #60](https://github.com/louisgoodnews/opts/pull/60). Milestone assignment and all-branch ID collision check pending before Ready.

## Done when

- [ ] Typed immutable event envelope and stable tick ordering specified and tested
- [ ] Headless producer and presentation adapter observe the same facts; rejected commands emit no success event
- [ ] Regression tests and local CI pass

## Resolution

Pending.
