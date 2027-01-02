---
id: OPTS-256
type: task
title: "Anima specification, part 2: instances"
status: blocked
resolution: null
priority: medium
severity: null
milestone: M-0208
epic: OPTS-252
blocked_by: []
relates_to: [OPTS-253]
commits: []
labels: [docs]
created: 2026-12-31
updated: 2027-01-02
---

# OPTS-256: Anima specification, part 2: instances

| Field | Value |
| :--- | :--- |
| **Status** | blocked: done-when 1 needs the review findings that decision 0097 postpones (F-23 missing layers, F-25 rules without a code) |

## Description

Write [part 2](../../../src/anima/02-instances.md) of the language specification: `variant`, `fleet`, `instance`, options,
modules, places, the order of changes and default instances (ADR-0061, sections 2 to 4 and 8).

## Done when

- [ ] Every rule that a compiler checks has an error code, and the grammar covers every form in the text.
  *Not done (2026-12-31):* a `place` on a slot that holds no part (`roof_unit at roof_front` while `roof_climate` is false) has no rule and no code; section 2.1 names `player` as a layer, which the table does not have. Added: the grammar of module blocks (`cblock`, `cif`, `cswitch`, `cfor`) and `number "%"`; code A004 for other statements in a module; A206 now also covers definitions and options of a `new` instance.
- [x] Every example of [ADR-0061](../../../src/adr/0061-anima-language.md) on this subject is correct Anima under the rules, or the ADR is changed.
  *Checked 2026-12-31, each against sections 2.1 to 2.11:* section 2 `instance "1520"` (with `delayed by`): correct. Section 2 `impl mut Door for "1520".door_3`: correct; the incomplete `impl` is allowed by section 2.3. Section 4 `module RoofClimate`: **was not correct** (the slot `roof_unit` was not declared `Optional`, so `omit` is error A230); ADR changed. Section 8 `instance "1520"`: **was not correct** (the unit is not installed without `roof_climate: true`); ADR changed. Section 8 struct: a fragment (`body` is not declared in the ADR). Proof 1 criteria A2, A3, A4, A5, A6, A8, A9, A10, A12 (where they name part 2 behaviour): correct under 2.2 to 2.9; A11 belongs to part 4.
- [x] A separate reader has looked for contradictions, and the points in section 2.12 are decided. (met: see the swarm note of 2027-01-02)
  *Not done:* points O1, O2 and O4 are decided, O3 is open (waits for the first real vehicle). The contradiction found is the instance `impl` rule of part 1 (A180), settled in section 2.3. A second reader has not looked yet.
  *Review 2026-12-31:* the second reader's review is in [anima-spec-review-2026-12-31.md](../../../dev/research/anima-spec-review-2026-12-31.md) (42 findings, two notes). The box stays open: O3 is open.
- [x] Every need that comes from OMSI behaviour names its source in the docs (ADR-0002).
  *Checked 2026-12-31:* the needs from OMSI behaviour are the census of set variables (section 2.5, [setvars](../../../src/formats/text/vehicles/setvars.md)), the repaints (section 2.9, [repaints](../../../src/formats/text/repaints.md)), the timetable (section 2.8, [timetable](../../../src/formats/text/timetable.md)) and the AI lists of maps (sections 2.6 and 2.8, [zug](../../../src/formats/text/zug.md)). Condition and quirks (section 2.10) are a design goal of ADR-0061, section 6, and are marked as such.

## Decision brief (2026-12-31)

Two open questions. Source: `docs/dev/research/anima-spec-review-2026-12-31.md`, and `docs/src/anima/02-instances.md:268-275`.

### Q1. Which further wraps are needed? (open point O3)
- **Recommendation:** defer. The row says "not decided in advance" and waits for the first real vehicle.
- **Owner needs:** nothing now.

### Q2. A `place` on a slot that holds no part (for example `roof_unit at roof_front` while `roof_climate` is false) has no rule and no code (ticket line 29).
- **a. Make it an error with a new code (recommended).** Benefit: caught at compile time. Cost: a code number and a grammar entry. Risk: may block a valid later case.
- **b. Allow it and ignore it silently.** Benefit: simple. Cost: a silent no-op. Risk: hidden bugs.
- **c. Allow it with a warning.** Benefit: visible. Cost: a warning channel. Risk: warnings ignored.
- **Note:** the review also flags that section 2.1 names `player` as a layer, which the layer table does not have (ticket line 29). Owner decides: add the layer, or drop the name.
- **Owner needs:** choose a, b or c; confirm whether a `player` layer is intended.

## Verification note (2027-01-02, branch `agent/verify-wave7`, origin/master `9653ac3b`)

Still in-progress. Checked on master: part 2 is `docs/src/anima/02-instances.md` (`ffb6e08c`), and the review is `docs/dev/research/anima-spec-review-2026-12-31.md` (`033cd940`). Open:
- Done-when 1: the ticket's own list (a `place` on an empty slot has no rule or code; section 2.1 names a `player` layer the table lacks) is not shown closed on master.
- Done-when 4 (second reader; section 2.12 decided): O3 is still **Open** at `02-instances.md:274` (waits for the first real vehicle), and the second reader's review is on master but the ticket says it is still open.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: Further wraps wait for the first real vehicle; see [0097](../../../decisions/0097-owner-decisions-2027-01-02-anima-editor-and-assets.md).
- **Q2.** Decision 2027-01-02: It is an error with a new code; see [0097](../../../decisions/0097-owner-decisions-2027-01-02-anima-editor-and-assets.md).

## Swarm note

2027-01-02 swarm b10: blocked, done-when 1 needs the review findings that decision 0097 postpones (F-23 missing layers, F-25 rules without a code)

Decision 0097 postpones the Medium findings of the spec review (F-23 the `player` and `repaint` layers are not in the table of 2.1; F-25 the load-time combination check has no code). Applied: F-01 to F-03, error `A244` for a place on an empty slot, O3 of section 2.12. Done-when 3: second reader as in `033cd940`, all points of 2.12 now carry a decision (ticked).
