---
id: ISS-253
type: task
title: "Research: one definition of the content language for both compilers"
status: backlog
resolution: null
priority: medium
severity: null
milestone: M-0208
epic: ISS-252
blocked_by: []
relates_to: [ISS-215]
commits: []
labels: [research]
created: 2026-12-31
updated: 2026-12-31
---

# ISS-253: Research: one definition of the content language for both compilers

## Description

Two compilers read `.vbl` today: a Python one in the project lead's vehicle building project and the Rust crate
`opts-vbl`. The project lead decided on 2026-12-31 that a written specification defines the language and that both
compilers follow it ([ADR-0061](../../../src/adr/0061-vbl-as-a-language.md), "Answered by the project lead").

This task finds out what the specification and its tests must look like. It writes no compiler code.

Questions:

1. Which syntax, units, checks and standard modules does the Python compiler accept, and where does `opts-vbl` differ?
2. Which of that fits the object model of ADR-0061, and which needs a migration for existing `.vbl` files?
3. How do other languages with several implementations keep them equal: form of the grammar, conformance tests,
   editions, treatment of differences?
4. Does the Python compiler stay a full second compiler, or does it later call the Rust one?

**Access:** the vehicle building project is on the project lead's computer and not in a repository that a cloud
session can reach (checked 2026-12-31). Question 3 needs nothing from it. Questions 1, 2 and 4 need its `src/vbl/`
and `docs/vbl/`; the summaries in `docs/dev/research/` cover only a part.

## Done when

- [ ] A report in `docs/dev/research/opts-scripting/` answers the four questions, with sources and with what could not
      be verified.
- [ ] It contains a table of differences between the two compilers, each with a proposal.
- [ ] It proposes the outline of the specification and the format of the conformance tests, with one worked test.
- [ ] Decisions for the project lead are listed with a recommendation each.
