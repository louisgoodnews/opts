---
id: ISS-279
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
updated: 2026-12-31
---

# ISS-279: Bus-stop sign fonts are too small (any stop of Ahlheim V5)
## Observed behaviour

Checked on 2026-10-20 at the Altenheim stop (tile 4,-15): the script-texture text on the stop signs renders tiny. The name renders at the font's native size (`AL-Hstfont-gr`, line height 78 px in a 520 × 110 field). The line-number rows render at 32 px in 60-px fields.

Those sizes are what the layout rules give, so no defect can be proven without an OMSI reference.

## Expected behaviour

Not recorded on the card. An OMSI reference or a screenshot of the stop named in the report is needed to say what size is right.

## Done when

- [ ] A screenshot of the stop named in the report, or an OMSI reference, is recorded in the issue. The project lead's screenshot or position is still awaited.
- [ ] The scaling rule in `text_texture.rs` is changed only after that evidence exists.
