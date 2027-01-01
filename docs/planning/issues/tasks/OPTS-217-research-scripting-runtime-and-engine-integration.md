---
id: OPTS-217
type: task
title: "Research: scripting runtime and engine integration"
status: done
resolution: completed
priority: medium
severity: null
milestone: M-0202
epic: null
blocked_by: []
relates_to: []
commits: [28c23244]
labels: []
created: 2026-12-25
updated: 2026-12-25
---

# OPTS-217: Research: scripting runtime and engine integration

| Field | Value |
| :--- | :--- |
| **Priority** | P2 |
| **Milestone** | [M-0202](../../../src/roadmap/phase-22/M-0202.md) |
| **Status** | done: report `28c23244` in [217-runtime-and-engine.md](../../../dev/research/opts-scripting/217-runtime-and-engine.md). |
| **Area** | scripting language, runtime, editor (no code yet) |
| **Kind** | research |

## Summary

Decide how scripts run: an embedded interpreter or compiler, the Bevy ECS bindings, the tick rate and determinism rules (M-0184), resource and time limits, and hot reload. Survey embeddable runtimes with their licences.

## Acceptance criteria

- A report compares at least three runtimes with licence, size and determinism notes.
- Integration with the ECS and the fixed tick is described with the determinism rules applied.
- Sandboxing and resource limits are specified.
