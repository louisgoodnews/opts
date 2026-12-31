---
id: ISS-135
type: task
title: "Visual check of glass with ambient occlusion"
status: in-progress
resolution: null
priority: low
severity: minor
milestone: M-0175
epic: null
blocked_by: []
relates_to: []
commits: [fc48e17f]
labels: []
created: 2026-12-04
updated: 2026-12-25
---

# ISS-135: Visual check of glass with ambient occlusion

| Field | Value |
| :--- | :--- |
| **Issue** | ISS-135 (Epic 4 of [M-0175](../../../src/roadmap/phase-12/M-0175.md)) |
| **Severity** | minor (visual; blocks the AO deliverable of M-0122) |
| **Milestone** | [M-0175](../../../src/roadmap/phase-12/M-0175.md) |
| **Status** | in progress: the owner accepted the before and after images (`fc48e17f`); Story 4.1 and bookkeeping boxes are unticked, and M-0175 (2026-12-13) still asks for a human sign-off |

## Goal

The speckle must be gone at the cabin pose, and the interior must still be shaded.

## Story 4.1: the cabin pose comparison

- [ ] Run the game at `bus_interior` with `graphics.aa=smaa` and `graphics.ao=on`, and with `ao=off`, using the scratch harness under `opts-scratch/work/m0122/`. Verified by: the screenshots.
- [ ] Compare the pane crop with `r1-smaa-ao_bus_interior.png`: no speckle. Verified by: image metrics on the same crop as the M-0122 notes.
- [ ] Check the seats stay darker than with `ao=off`. Verified by: the cabin crop metric and a look at the image.

## Story 4.2: bookkeeping

- [ ] Record the result in M-0122 Notes and the board. Verified by: the roadmap and board checks pass.
- [x] Ask the project lead for the before and after look before closing. Done 2026-12-04: the owner accepted the images (artifact https://claude.ai/artifact/E7ABSXQ98K66Yg3n2BfLmn).

## Done when

- All stories above are checked, and the gates pass.

## Research (2026-12-24)

[Research note](../../../dev/research/iss135-2026-12-24.md)

The cabin-pose numbers are in ISS-136 and M-0175, but the Story 4.1 boxes are unticked, no after-fix seat value exists, and the owner sign-off conflicts with the 2026-12-13 note in M-0175.
