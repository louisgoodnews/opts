---
id: ISS-300
type: bug
title: "F-TEXT-NOT-SHOWN (408): text textures fed by named string variables"
status: backlog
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

# ISS-300: F-TEXT-NOT-SHOWN (408): text textures fed by named string variables
## Observed behaviour

Text textures fed by named string variables are not shown (finding F-TEXT-NOT-SHOWN, 408). Missing font bitmaps are asset defects.

## Expected behaviour

Text textures fed by named string variables are shown. Owner: E3 in M-0054 phase E.

## Done when

- [ ] Each affected object is checked, and its cause is recorded: missing font bitmap, asset defect or code.
- [ ] Code defects are fixed and covered by a test.
- [ ] Asset defects are recorded with the object names.
