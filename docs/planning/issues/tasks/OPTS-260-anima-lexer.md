---
id: OPTS-260
type: task
title: "Anima lexer"
status: blocked
resolution: null
priority: medium
severity: null
milestone: M-0209
epic: OPTS-252
blocked_by: []
relates_to: [OPTS-255]
commits: []
labels: []
created: 2026-12-31
updated: 2027-01-02
---

# OPTS-260: Anima lexer

| Field | Value |
| :--- | :--- |
| **Status** | blocked: done-when 3 asks `local_ci.py --changed --strict` to exit 0, which for a new crate builds the whole workspace; not run in this session |

## Description

Create the crate `opts-anima` and its lexer after [specification part 1](../../../src/anima/01-types-and-objects.md), sections 1.1 to 1.3 and 1.13:
tokens with positions, comments, names, reserved words, numbers, units, money, texts and new lines.

## Done when

- [ ] Every token kind of part 1 has a test, including `1..3`, `30 %`, `10 m/s`, `2.90 EUR` and texts with `{}`.
- [ ] `A001`, `A002`, `A003` and `A008` each have a test with line and column.
- [ ] `opts-anima` passes Clippy, the structure limits and the documentation check; `scripts/local_ci.py --changed --strict` exits 0.

## Decision brief (2026-12-31)

One open question, found outside the ticket text.

**Q1. Is `opts-anima` a new crate, or is the Anima front end part of `opts-script-lang`?** The ticket creates `opts-anima` (line 23). ADR-0061 says `opts-script-lang` becomes the internal form of the language, and that authors see only the outward language (`docs/src/adr/0061-anima-language.md:514`, "One language for authors"). The ADR also lists "Extend `opts-script-lang` only" among the alternatives (line 470, with the reason "No declarative level, no part model"). Two readings are possible.
- **a. New crate `opts-anima` for the outward language, with `opts-script-lang` as the internal form (recommended).** Benefit: the ticket stands, and it matches the ADR's rejected-alternative reasoning at line 470. Cost: two crates to keep in step. Risk: the boundary is unclear without a written rule.
- **b. Put the lexer and parser into `opts-script-lang`.** Benefit: one crate, no boundary. Cost: the L2 crate grows; the 150-line file limit applies. Risk: the internal language and the author language get mixed.
- **Recommendation:** a, with the boundary written into the ADR before OPTS-260 starts.
- **Layer note:** `opts-anima` has no row in the crate table of `CONTRIBUTING.md`; `opts-script-lang` is listed as L2 (`CONTRIBUTING.md:62`). `CLAUDE.md` section 9 makes that table binding.
- **If the owner defers:** OPTS-260 cannot start cleanly; the crate boundary is the blocker.
- **Owner needs:** choose a or b, and confirm the L2 layer.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: A new crate `opts-anima`, layer L2, for the outward language; `opts-script-lang` is the internal form; see [0097](../../../decisions/0097-owner-decisions-2027-01-02-anima-editor-and-assets.md).

## Swarm note

2027-01-02 swarm b10: blocked, done-when 3 asks `local_ci.py --changed --strict` to exit 0, which for a new crate builds the whole workspace; not run in this session

No code is written: `opts-anima` does not exist on master. The layer decision (0097) is settled; the ADR and the crate table of CONTRIBUTING still need the boundary and the row.
