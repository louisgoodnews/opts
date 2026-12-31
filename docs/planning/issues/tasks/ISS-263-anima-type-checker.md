---
id: ISS-263
type: task
title: "Anima type checker without ownership"
status: backlog
resolution: null
priority: medium
severity: null
milestone: M-0209
epic: ISS-252
blocked_by: [ISS-262]
relates_to: [ISS-255]
commits: []
labels: []
created: 2026-12-31
updated: 2026-12-31
---

# ISS-263: Anima type checker without ownership

## Description

Names, types, units, traits, implementations and results of [specification part 1](../../../src/anima/01-types-and-objects.md), without the codes `A190` to `A198`.
To be split into slices before it starts.

## Done when

- [ ] Every rule with a code, except ownership, has a conformance file.
- [ ] `opts-anima` passes Clippy, the structure limits and the documentation check; `scripts/local_ci.py --changed --strict` exits 0.
