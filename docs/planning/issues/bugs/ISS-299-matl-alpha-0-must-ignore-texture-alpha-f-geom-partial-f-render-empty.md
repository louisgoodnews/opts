---
id: ISS-299
type: bug
title: "[matl_alpha] 0 must ignore texture alpha (F-GEOM-PARTIAL, F-RENDER-EMPTY)"
status: in-progress
resolution: null
priority: high
severity: null
milestone: M-0054
epic: null
blocked_by: []
relates_to: []
commits: []
labels: []
created: 2026-12-31
updated: 2026-12-31
---

# ISS-299: [matl_alpha] 0 must ignore texture alpha (F-GEOM-PARTIAL, F-RENDER-EMPTY)
## Observed behaviour

With `[matl_alpha] 0`, the texture alpha is used. The findings F-GEOM-PARTIAL and F-RENDER-EMPTY (236) and the silent `unknown` ones are the evidence named on the card.

## Expected behaviour

`[matl_alpha] 0` ignores the texture alpha.

Status on the card: implemented (`9a57c94e`), not corpus-verified.

## Done when

- [ ] The corpus check is run on the affected objects.
- [ ] The findings F-GEOM-PARTIAL and F-RENDER-EMPTY are re-triaged on the corpus result.
