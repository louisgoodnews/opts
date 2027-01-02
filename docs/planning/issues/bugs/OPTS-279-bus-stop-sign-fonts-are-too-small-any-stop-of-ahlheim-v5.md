---
id: OPTS-279
type: bug
title: "Bus-stop sign fonts are too small (any stop of Ahlheim V5)"
status: backlog
resolution: null
priority: high
severity: null
milestone: M-0100
epic: null
blocked_by: []
relates_to: []
commits: []
labels: []
created: 2026-12-31
updated: 2027-01-02
---

# OPTS-279: Bus-stop sign fonts are too small (any stop of Ahlheim V5)
## Observed behaviour

Checked on 2026-10-20 at the Altenheim stop (tile 4,-15): the script-texture text on the stop signs renders tiny. The name renders at the font's native size (`AL-Hstfont-gr`, line height 78 px in a 520 × 110 field). The line-number rows render at 32 px in 60-px fields.

Those sizes are what the layout rules give, so no defect can be proven without an OMSI reference.

## Expected behaviour

Not recorded on the card. An OMSI reference or a screenshot of the stop named in the report is needed to say what size is right.

## Done when

- [ ] A screenshot of the stop named in the report, or an OMSI reference, is recorded in the issue. The project lead's screenshot or position is still awaited.
- [ ] The scaling rule in `text_texture.rs` is changed only after that evidence exists.

## Decision brief (2026-12-31)

### Q1. What font size is correct for the stop-sign text?

- **Options**
  - A. Leave the scaling rule as it is (it matches the layout rules). Benefit: no change without proof. Cost: the report stays open. Risk: the text is too small in the game.
  - B. Enlarge the script-texture scaling for all stops. Benefit: fixes the report if it is right. Cost: changes every stop of every map. Risk: text overflows fields (520x110 and 60 px rows).
  - C. Get a reference first: a screenshot of the stop named in the report (Altenheim, tile 4,-15), or an OMSI reference. Cost: a reply from the project lead. Risk: none.
- **Recommendation: C, and A meanwhile.** The ticket says no defect can be proven without a reference.
- **If the owner defers:** the report stays open; nothing changes.
- **Owner provides:** the screenshot or position from the project lead; the size the owner expects.

**Index hand-off:** Q1 (the reference first).

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: Get a reference first (Altenheim, tile 4,-15); the size stays; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
