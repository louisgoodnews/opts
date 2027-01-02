---
id: OPTS-359
type: task
title: "Move driver aids and charge into opts-sim-aids"
status: backlog
resolution: null
priority: low
severity: null
milestone: null
epic: null
blocked_by: []
relates_to: [OPTS-066]
commits: []
labels: []
created: 2027-01-02
updated: 2027-01-02
---

# OPTS-359: Move driver aids and charge into opts-sim-aids

## Description

Move `vehicle/aids.rs` and `vehicle/fuel/charge.rs` of `opts-sim` into a crate `opts-sim-aids`
([decision 0098](../../../decisions/0098-owner-decisions-2027-01-02-crates-gates-and-process.md), OPTS-066 Q2).
If they need too much vehicle state, record that instead.

## Done when

- [ ] The crate exists with a crate-graph row, or the ticket records why not
- [ ] Consumers keep their paths
