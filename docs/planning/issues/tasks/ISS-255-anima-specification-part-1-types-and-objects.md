---
id: ISS-255
type: task
title: "Anima specification, part 1: types and objects"
status: in-progress
resolution: null
priority: medium
severity: null
milestone: M-0208
epic: ISS-252
blocked_by: []
relates_to: [ISS-253]
commits: []
labels: [docs]
created: 2026-12-31
updated: 2026-12-31
---

# ISS-255: Anima specification, part 1: types and objects

## Description

Write [part 1](../../../src/anima/01-types-and-objects.md) of the language specification: files, names, values, units,
types, `struct`, `trait`, `impl`, functions and ownership. The first draft exists since 2026-12-31.

## Done when

- [ ] Every rule that a compiler checks has an error code, and the grammar covers every form in the text.
  *Not done (2026-12-31):* rules without a code: a trait that demands another (`trait PowerDoor: Door`) when a struct lacks the demanded trait; the number of names in a pattern (section 1.7). Grammar gaps, in section 1.12, which is not edited here: `%` (`30 %`) is not a literal; `{name}` and `{speed:1}` in text are not described. See the report of 2026-12-31.
- [x] Every example of [ADR-0061](../../../src/adr/0061-anima-language.md) on this subject is correct Anima under the rules, or the ADR is changed.
  *Checked 2026-12-31 by reading each example against sections 1.1 to 1.11:* section 1 (`trait Door`, `struct SwingDoor`, `impl mut Door for SwingDoor`, `struct Musterbus_18`): correct; `Leaf` and `move_to` are not declared in the example and are taken as given. Section 9 `pipe` example: correct. Section 5 sentence "`immut` may be written": not an example, but contradicts this page (section 1.10 now says there is no `immut`); reported, ADR not changed. Section 9 `ask`, `else`, `try`, `fail` examples belong to part 4 and are checked there.
- [x] Every need that comes from OMSI behaviour names its source in the docs (ADR-0002).
  *Checked 2026-12-31:* part 1 contains no need that comes from OMSI behaviour; grep for "OMSI" finds only the tendency of O6 (authors' expectations), which is no behaviour. ADR-0061 section 9 "Part 1 has none" in the README holds.
- [ ] A separate reader has looked for contradictions, and the points in section 1.15 are decided.
  *Not done:* the author has checked the contradictions in section 1.3 (unit table), 1.2 (fault bullet, money, generics), 1.5 (names) and 1.6 (index) and fixed them; a second reader has not looked yet. O4, O5 and O6 stay open.
  *Review 2026-12-31:* the second reader's review is in [anima-spec-review-2026-12-31.md](../../../dev/research/anima-spec-review-2026-12-31.md) (42 findings, two notes). The box stays open: O4 and O6 are open.
