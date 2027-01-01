---
id: OPTS-261
type: task
title: "Anima parser: declarations and types"
status: blocked
resolution: null
priority: medium
severity: null
milestone: M-0209
epic: OPTS-252
blocked_by: [OPTS-260]
relates_to: [OPTS-255]
commits: []
labels: []
created: 2026-12-31
updated: 2026-12-31
---

# OPTS-261: Anima parser: declarations and types

## Description

Syntax tree and parser for the elements and types in [specification part 1](../../../src/anima/01-types-and-objects.md), section 1.12: `use`, `struct`, `error`,
`trait`, `impl`, `enum`, `fn`, `sequence`, signatures and all types.

## Done when

- [ ] The declarations of the examples in sections 1.7 to 1.10 parse.
- [ ] `A004`, `A006`, `A101` and `A102` have conformance files.
- [ ] After an error, the next element is read normally.
- [ ] `opts-anima` passes Clippy, the structure limits and the documentation check; `scripts/local_ci.py --changed --strict` exits 0.

## Decision brief (2026-12-31)

No open question found in the ticket.

Note: it depends on OPTS-260, so the crate layer question in the OPTS-260 brief applies here too.
