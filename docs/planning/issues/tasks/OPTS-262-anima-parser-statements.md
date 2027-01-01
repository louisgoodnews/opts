---
id: OPTS-262
type: task
title: "Anima parser: statements and expressions"
status: blocked
resolution: null
priority: medium
severity: null
milestone: M-0209
epic: OPTS-252
blocked_by: [OPTS-261]
relates_to: [OPTS-255]
commits: []
labels: []
created: 2026-12-31
updated: 2026-12-31
---

# OPTS-262: Anima parser: statements and expressions

## Description

Statements, expressions and patterns of [specification part 1](../../../src/anima/01-types-and-objects.md), sections 1.5, 1.6 and 1.12, with the order of operators.

## Done when

- [ ] Every complete example of part 1 parses.
- [ ] `A005`, `A007`, `A143` and `A146` have conformance files.
- [ ] Prefixes and random deletions of the examples never cause a panic or an endless loop.
- [ ] `opts-anima` passes Clippy, the structure limits and the documentation check; `scripts/local_ci.py --changed --strict` exits 0.

## Decision brief (2026-12-31)

No open question found in the ticket.

Note: the ticket takes the order of operators from part 1 (sections 1.5, 1.6 and 1.12). I did not verify that order in this brief; unverified.
