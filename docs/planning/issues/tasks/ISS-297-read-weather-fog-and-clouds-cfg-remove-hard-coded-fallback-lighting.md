---
id: ISS-297
type: task
title: "Read Weather fog and clouds.cfg; remove hard-coded fallback lighting"
status: in-progress
resolution: null
priority: medium
severity: null
milestone: M-0025
epic: null
blocked_by: []
relates_to: []
commits: []
labels: []
created: 2026-12-31
updated: 2026-12-31
---

# ISS-297: Read Weather fog and clouds.cfg; remove hard-coded fallback lighting
## Description

Audit finding F-008. Reading of the `Weather/*.owt` fog and `clouds.cfg` was done on 2026-10-17. The hard-coded fallback lighting stays.

## Done when

- [ ] The hard-coded fallback lighting is removed, and the lighting comes from the fog and cloud files.
- [ ] A test shows that the lighting follows those files.
