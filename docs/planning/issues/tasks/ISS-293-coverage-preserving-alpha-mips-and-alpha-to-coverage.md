---
id: ISS-293
type: task
title: "Coverage-preserving alpha mips and alpha-to-coverage"
status: in-progress
resolution: null
priority: high
severity: null
milestone: M-0059
epic: null
blocked_by: []
relates_to: []
commits: []
labels: []
created: 2026-12-31
updated: 2026-12-31
---

# ISS-293: Coverage-preserving alpha mips and alpha-to-coverage
## Description

Coverage-preserving mips are partly in place: the coverage mode of `generate_mip_chain` (`2e8e2338`) and the DXT chains (`23f669cd`). Tests verified passing on `master` on 2026-12-31 (`opts-bevy --lib texture::mips` 9/9).

Open: alpha-to-coverage.

## Done when

- [ ] Alpha-to-coverage is implemented.
- [ ] The alpha-to-coverage path has a test.
