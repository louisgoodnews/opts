---
id: OPTS-263
type: task
title: "Anima type checker without ownership"
status: blocked
resolution: null
priority: medium
severity: null
milestone: M-0209
epic: OPTS-252
blocked_by: [OPTS-262]
relates_to: [OPTS-255]
commits: []
labels: []
created: 2026-12-31
updated: 2026-12-31
---

# OPTS-263: Anima type checker without ownership

## Description

Names, types, units, traits, implementations and results of [specification part 1](../../../src/anima/01-types-and-objects.md), without the codes `A190` to `A198`.
To be split into slices before it starts.

## Done when

- [ ] Every rule with a code, except ownership, has a conformance file.
- [ ] `opts-anima` passes Clippy, the structure limits and the documentation check; `scripts/local_ci.py --changed --strict` exits 0.

## Decision brief (2026-12-31)

One open question: how is the type checker split into slices before it starts (the ticket says so at line 24)?

- **a. Three slices: names and types; units, traits and implementations; results and errors (recommended).** Benefit: smaller reviews and earlier tests. Cost: more tickets. Risk: slices depend on each other.
- **b. One slice.** Benefit: one ticket. Cost: large. Risk: the 150-line file limit in `CLAUDE.md` section 9 forces a split anyway.
- **Scope note:** ownership (codes A190 to A198) is excluded. The ownership check was answered by the project lead (`docs/src/adr/0061-anima-language.md`, "Answered by the project lead", Ownership check), so it is not an open question.
- **Owner needs:** approve the slicing or delegate it. No other decision.
