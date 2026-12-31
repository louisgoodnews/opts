---
id: ISS-260
type: task
title: "Anima lexer"
status: in-progress
resolution: null
priority: medium
severity: null
milestone: M-0209
epic: ISS-252
blocked_by: []
relates_to: [ISS-255]
commits: []
labels: []
created: 2026-12-31
updated: 2026-12-31
---

# ISS-260: Anima lexer

## Description

Create the crate `opts-anima` and its lexer after [specification part 1](../../../src/anima/01-types-and-objects.md), sections 1.1 to 1.3 and 1.13:
tokens with positions, comments, names, reserved words, numbers, units, money, texts and new lines.

## Done when

- [ ] Every token kind of part 1 has a test, including `1..3`, `30 %`, `10 m/s`, `2.90 EUR` and texts with `{}`.
- [ ] `A001`, `A002`, `A003` and `A008` each have a test with line and column.
- [ ] `opts-anima` passes Clippy, the structure limits and the documentation check; `scripts/local_ci.py --changed --strict` exits 0.
