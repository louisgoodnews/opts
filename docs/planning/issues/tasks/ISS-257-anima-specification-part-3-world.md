---
id: ISS-257
type: task
title: "Anima specification, part 3: world"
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

# ISS-257: Anima specification, part 3: world

## Description

Write [part 3](../../../src/anima/03-world.md) of the language specification (first draft 2026-12-31): phases, permissions, budget, shared things,
saving and replays, `test` blocks and the host interface (ADR-0061, sections 7 and 12).

## Done when

- [ ] Every rule that a compiler checks has an error code, and the grammar covers every form in the text.
  *Not done (2026-12-31):* rules without a code: `terrain.write` outside the `build` phase (section 3.4); `new Ticket {}` without `world.place` (section 3.3); a host function removed within an edition (section 3.10, which says it is not allowed, but gives no code). Hints have no code scheme. Added to the grammar: `case` (renamed enum case), `renamed` (renamed struct, enum or error), and the keys of `pack.toml` as a comment. `%` comes from part 2's grammar.
- [x] Every example of [ADR-0061](../../../src/adr/0061-anima-language.md) on this subject is correct Anima under the rules, or the ADR is changed.
  *Checked 2026-12-31:* section 7, `fn storm() uses weather.write`: a signature, correct as one (not `public`, so the permission is worked out). Section 7, `build fn embankment`: **was not correct** (`1 : 1.5` is no Anima; `height` went without a name, A140); ADR changed to `slope: 1 / 1.5` and `height: height`. Proof 2, B4 and B5: B4 correct under 3.6; B5 **was not correct**: a non-`public` function needs no `uses`, so the failure comes from `pack.toml` (A321); ADR changed. Proof 1, A7: correct under 3.8.
- [ ] A separate reader has looked for contradictions, and the points in section 3.14 are decided.
  *Not done:* O2, O3 and O4 are decided; O1 (limits) waits for proof 1 and O5 waits for the first pack that needs a `migrate` block. Reading choice to confirm: "except for `world.spawn` and `traffic.control` in packs that belong to one vehicle" is read as "the player must agree there, and is only told elsewhere". "Belongs to one vehicle" is not defined. A second reader has not looked yet.
  *Review 2026-12-31:* the second reader's review is in [anima-spec-review-2026-12-31.md](../../../dev/research/anima-spec-review-2026-12-31.md) (42 findings, two notes). The box stays open: O1 and O5 are open, and "belongs to one vehicle" is undefined (F-13).
- [x] Every need that comes from OMSI behaviour names its source in the docs (ADR-0002).
  *Checked 2026-12-31:* the train coupling of section 3.3 is OMSI's trains, source [zug](../../../src/formats/text/zug.md). The 64 steps per second (3.2) are OPTS's own, source [performance profiling](../../../src/architecture/performance-profiling.md). The two things that do not fit saving yet (3.8: 32-bit decimal numbers, AI traffic not saved) come from [ADR-0011](../../../src/adr/0011-session-save-format.md). The shared traffic generator (3.9) comes from [determinism](../../../src/architecture/determinism-replays.md). Nothing else in part 3 is taken from OMSI.
