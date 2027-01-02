---
id: OPTS-136
type: bug
title: "Window glass brightens and speckles with screen-space ambient occlusion on"
status: blocked
resolution: null
priority: high
severity: major
milestone: M-0175
epic: null
blocked_by: []
relates_to: []
commits: [a9a5f0f9]
labels: []
created: 2026-12-03
updated: 2027-01-02
---

# OPTS-136: Window glass brightens and speckles with screen-space ambient occlusion on

| Field | Value |
| :--- | :--- |
| **Issue** | OPTS-136 (visual check of M-0122 ambient occlusion, 2026-12-03) |
| **Severity** | major (blocks the ambient occlusion deliverable of [M-0122](../../../src/roadmap/phase-12/M-0122.md)) |
| **Milestone** | [M-0175](../../../src/roadmap/phase-12/M-0175.md) (proposed fix that did not work) and [M-0122](../../../src/roadmap/phase-12/M-0122.md) |
| **Status** | blocked: the acceptance measurements need game runs, and the visual sign-off is the owner's |

## Problem

With `graphics.aa=smaa` and `graphics.ao=on`, the bus windows get brighter and noisier than with AO off. Opaque surfaces behave normally: they darken.

Measured on the cabin pose (`bus_interior`), crops of the same frame, same build (release, `2283b200` plus the AO and glass branches):

| Crop | AO off (smaa) | AO on (smaa) | Change |
| :--- | :--- | :--- | :--- |
| Windshield (glass) mean luma | 0.503 | 0.643 | +28 % (brighter) |
| Windshield sharpness (Laplacian) | 0.143 | 0.163 | +14 % (noisier) |
| Dashboard (opaque) mean luma | 0.108 | 0.086 | -20 % (darker, as expected) |
| Seats (opaque) mean luma | 0.205 | 0.158 | -23 % (darker, as expected) |
| Ceiling (opaque) mean luma | 0.426 | 0.389 | -9 % (darker, as expected) |

The speckle is visible on the windshield and the side windows, and not on the sky seen outside the open area.

## What was tried

- **Per-pane AO override (M-0175, design A):** the glass material extension sets the PBR occlusion terms to 1 on glass pixels. Result: no change on the windshield (sharpness 0.1636 with the override, 0.1630 without). The override reaches the glass pixels, so the brightening is not coming through the pane's own occlusion terms.
- Radius, thickness and quality sweep (AO radius 0.15 to 0.5, thickness 0.05 to 0.5, quality low to ultra): darkens the cabin crop in every case, and the glass speckle stays.

## Where it can come from (not yet decided)

1. **Glass look path.** The glass look (premultiplied under reflections, blend otherwise) may add a term that AO changes. Test: AO on with `graphics.glass_reflections=false` (see Investigation).
2. **Prepass.** Enabling AO adds the depth and normal prepasses to the camera. Transparent materials are not in the prepass, so glass pixels read the depth of what is behind them. Bevy's SSAO then computes occlusion from that depth.
3. **Post-processing.** SMAA or the SSAO pass could operate on the glass pixels with depth values that do not belong to them.

## Investigation

Each step uses one variable. Steps 1 and 2 need no rebuild.

### Results so far (2026-12-03 and 2026-12-04)

- **SMAA is not the cause.** With `graphics.aa=off` and `ao=on`, the windshield is still brighter (luma 0.642, against 0.503 with AO off).
- **Glass look is not the cause.** Step 1 above: unchanged with `glass_reflections=false`.
- **The AO term at glass pixels is 1.** A debug build (temporary, reverted) that outputs the diffuse occlusion Bevy computes at each glass pixel shows white on every pane: no occlusion there. So the SSAO texture is clean at the glass, and neither the speckle nor the brightening comes from the AO term at glass pixels.
- **The first debug attempt broke the glass shader.** It imported an SSAO binding that is only declared when the SSAO define is on, so the glass pipeline failed to compile and the windows vanished. Its image was not evidence about the design.
- **Opaque surfaces darken normally** with AO on (dashboard -20 %, seats -23 %, ceiling -9 %).

**Cause found (2026-12-04): the normal prepass.** With AO on, the camera has a normal prepass (which SSAO requires). When a normal prepass is present, Bevy takes each pixel's shading normal from that prepass (`bevy_pbr-0.20.0`, `mesh.rs:3607-3608`, `pbr_fragment.wesl:61-62`). A pane is blended, so the prepass holds the normal of the opaque surface behind it, and the pane is lit as if it were that surface. The AO term was never the cause, which is why the occlusion override could not fix it.

**Confirmed by a fix:** the glass shader sets the pane's shading normal to its own world normal (`glass_ao.wesl`, after `pbr_input_from_standard_material`). Cabin pose, `smaa`, `ao=on`:

| Windshield | Luma | Sharpness |
| :--- | :--- | :--- |
| AO off (`smaa`) | 0.503 | 0.143 |
| AO on, before the fix | 0.643 | 0.163 |
| AO on, normal override | 0.499 | 0.145 |

The speckle and the haze are gone, the opaque surfaces still darken, and the frame reads cleanly.

AO off with the same override: the windshield is unchanged (luma 0.5030 against 0.5031; sharpness 0.1429 against 0.1429), and the whole-frame difference is 0.2 to 0.55 %, inside the run-to-run noise of 0.45 to 0.81 %. This is a glass-only fix, so it contradicts the earlier conclusion that a glass-only shader cannot help.

## Acceptance

- The source of the brightening and speckle is identified with a measured experiment, recorded here.
- A fix is chosen, with an Off value that reproduces today's picture (MAE below the card's 0.5 % limit, measured against the run-to-run noise of 0.45 to 0.81 %).
- The windshield luma with AO on is within the M-0122 contact-darkening band, and the seats still darken.

## Decision brief (2026-12-31)

### Q1. Which fix for the glass brightening with AO on?

- **Options**
  - A. Glass shader sets the pane's shading normal to its own world normal (`glass_ao.wesl`). Benefit: the measured cause is addressed; the windshield luma returns to 0.499 against 0.503 with AO off; glass-only. Cost: a small shader change. Risk: low; the opaque surfaces still darken.
  - B. Disable the normal prepass when AO is on. Benefit: fixes the cause for all materials. Cost: SSAO needs the prepass, so AO quality falls. Risk: medium, global.
  - C. Accept the brightening. Cost: the M-0122 contact darkening is not met on glass. Risk: visible defect.
- **Evidence:** `crates/opts-bevy/src/shaders/glass_ao.wesl` exists (verified 2026-12-31). The table and the cause (normal prepass) are in the ticket lines 67-77 (measured by the ticket's author; not re-measured here). The Bevy line references (`bevy_pbr-0.20.0`) are **unverified**.
- **Recommendation: A.** The fix is measured and reversible.
- **If the owner defers:** the M-0175 design stays unfixed, and the M-0122 AO deliverable stays blocked.

### Q2. The acceptance limit is below the measured run-to-run noise

- The acceptance asks for a mean absolute error below 0.5 % for the Off value. The measured noise is 0.45 to 0.81 % (ticket lines 79-84). The limit cannot be met reliably at the upper noise.
- **Options**
  - A. Raise the limit to cover the measured noise (for example 1 %, with the reason recorded). Benefit: an honest test. Cost: a looser limit. Risk: small drift undetected.
  - B. Reduce the noise (fixed seed, more repeats, median). Cost: runtime. Risk: none.
  - C. Keep 0.5 % and accept that the test may fail for noise. Risk: false failures.
- **Recommendation: B, and A only if B cannot reach 0.5 %.**
- **Owner provides:** the limit value, and a visual sign-off of the cabin view with AO on.

**Index hand-off:** Q1 (fix A) and Q2 (the noise limit) block the sign-off.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: The pane's shading normal is its own world normal; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
- **Q2.** Decision 2027-01-02: Reduce the noise first (fixed seed, repeats, median); raise the limit only if 0.5 % stays out of reach; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).

2027-01-02 swarm b07: blocked, the cause is fixed (`a9a5f0f9`); the Off value against reduced run-to-run noise (decision 0099, OPTS-136 Q2) needs game runs, and the visual sign-off of the cabin view is the owner's
