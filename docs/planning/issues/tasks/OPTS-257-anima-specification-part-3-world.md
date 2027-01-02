---
id: OPTS-257
type: task
title: "Anima specification, part 3: world"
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

# OPTS-257: Anima specification, part 3: world

| Field | Value |
| :--- | :--- |
| **Status** | blocked: done-when 1 needs the review findings that decision 0097 postpones (F-18 `uses` missing in the grammar) and codes for the ticket's own list |

## Description

Write [part 3](../../../src/anima/03-world.md) of the language specification (first draft 2026-12-31): phases, permissions, budget, shared things,
saving and replays, `test` blocks and the host interface (ADR-0061, sections 7 and 12).

## Done when

- [ ] Every rule that a compiler checks has an error code, and the grammar covers every form in the text.
  *Not done (2026-12-31):* rules without a code: `terrain.write` outside the `build` phase (section 3.4); `new Ticket {}` without `world.place` (section 3.3); a host function removed within an edition (section 3.10, which says it is not allowed, but gives no code). Hints have no code scheme. Added to the grammar: `case` (renamed enum case), `renamed` (renamed struct, enum or error), and the keys of `pack.toml` as a comment. `%` comes from part 2's grammar.
- [x] Every example of [ADR-0061](../../../src/adr/0061-anima-language.md) on this subject is correct Anima under the rules, or the ADR is changed.
  *Checked 2026-12-31:* section 7, `fn storm() uses weather.write`: a signature, correct as one (not `public`, so the permission is worked out). Section 7, `build fn embankment`: **was not correct** (`1 : 1.5` is no Anima; `height` went without a name, A140); ADR changed to `slope: 1 / 1.5` and `height: height`. Proof 2, B4 and B5: B4 correct under 3.6; B5 **was not correct**: a non-`public` function needs no `uses`, so the failure comes from `pack.toml` (A321); ADR changed. Proof 1, A7: correct under 3.8.
- [x] A separate reader has looked for contradictions, and the points in section 3.14 are decided. (met: see the swarm note of 2027-01-02)
  *Not done:* O2, O3 and O4 are decided; O1 (limits) waits for proof 1 and O5 waits for the first pack that needs a `migrate` block. Reading choice to confirm: "except for `world.spawn` and `traffic.control` in packs that belong to one vehicle" is read as "the player must agree there, and is only told elsewhere". "Belongs to one vehicle" is not defined. A second reader has not looked yet.
  *Review 2026-12-31:* the second reader's review is in [anima-spec-review-2026-12-31.md](../../../dev/research/anima-spec-review-2026-12-31.md) (42 findings, two notes). The box stays open: O1 and O5 are open, and "belongs to one vehicle" is undefined (F-13).
- [x] Every need that comes from OMSI behaviour names its source in the docs (ADR-0002).
  *Checked 2026-12-31:* the train coupling of section 3.3 is OMSI's trains, source [zug](../../../src/formats/text/zug.md). The 64 steps per second (3.2) are OPTS's own, source [performance profiling](../../../src/architecture/performance-profiling.md). The two things that do not fit saving yet (3.8: 32-bit decimal numbers, AI traffic not saved) come from [ADR-0011](../../../src/adr/0011-session-save-format.md). The shared traffic generator (3.9) comes from [determinism](../../../src/architecture/determinism-replays.md). Nothing else in part 3 is taken from OMSI.

## Decision brief (2026-12-31)

Three open questions. Source: `docs/src/anima/03-world.md:313-321` (open table) and ticket lines 29-34.

### Q1. The numbers of all limits (O1). Open until proof 1 measures them.
- **Recommendation:** defer. The measurement tool (`anima profile`) is named in the text; whether it exists is unverified.
- **Owner needs:** nothing now.

### Q2. Larger changes between versions than `formerly` can express (O5): is a `migrate` block needed?
- **Recommendation:** defer until the first pack needs it (the table says so). Do not add the grammar now.
- **Owner needs:** nothing now.

### Q3. Which packs need the player's agreement? "Belongs to one vehicle" is not defined (decided point O3; review finding F-13).
Source: `docs/src/anima/03-world.md:95` and row O3 at line 319.
- **a. A pack declares the vehicle it belongs to in `pack.toml`.** Benefit: checkable. Cost: a format change. Risk: packs that span vehicles need a rule too.
- **b. The player agrees to every `world.spawn` and `traffic.control`, whatever the pack (recommended).** Benefit: simplest and safest. Cost: more prompts. Risk: low.
- **c. The player is only ever told.** Benefit: simplest. Cost: weaker consent. Risk: the decided point O3 would be reversed.
- **Recommendation:** b. It keeps the decided point simple and removes the undefined term.
- **Owner needs:** choose a, b or c.

Notes for the author: the rules without a code (terrain writes outside `build`, `new Ticket {}` without `world.place`, host functions removed within an edition) need codes before part 3 is implemented (ticket line 29).

## Verification note (2027-01-02, branch `agent/verify-wave7`, origin/master `9653ac3b`)

Still in-progress. Checked on master: part 3 is `docs/src/anima/03-world.md` (`81a7dfff`, `9c3cdbd7`), and the review is `docs/dev/research/anima-spec-review-2026-12-31.md`. Open:
- Done-when 1: rules without a code (terrain write outside `build`; `new Ticket {}` without `world.place`; host function removed within an edition) are not shown closed on master.
- Done-when 4 (section 3.14 decided): O1 (limits) and O5 (`migrate` block) are still **Open** at `03-world.md:317` and `:321`; the term "belongs to one vehicle" is undefined (review F-13, row O3 decided only on that term).

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: The limits wait for proof 1; see [0097](../../../decisions/0097-owner-decisions-2027-01-02-anima-editor-and-assets.md).
- **Q2.** Decision 2027-01-02: No `migrate` block until a pack needs it; see [0097](../../../decisions/0097-owner-decisions-2027-01-02-anima-editor-and-assets.md).
- **Q3.** Decision 2027-01-02: The player agrees to every `world.spawn` and `traffic.control`, whatever the pack. This changes decided point O3; see [0097](../../../decisions/0097-owner-decisions-2027-01-02-anima-editor-and-assets.md).

## Swarm note

2027-01-02 swarm b10: blocked, done-when 1 needs the review findings that decision 0097 postpones (F-18 `uses` missing in the grammar) and codes for the ticket's own list

Decision 0097 postpones the Medium findings of the spec review (F-18: `rules` and `speech` take `uses` in the text, their productions do not). The three rules without a code in done-when 1 also still have none. Applied: F-04, O1, O3 and O5 of section 3.14 (the player agrees to every `world.spawn` and `traffic.control`). Done-when 3: second reader as in `033cd940` (ticked).
