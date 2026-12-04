# ISS-136: Window glass brightens and speckles with screen-space ambient occlusion on

| Field | Value |
| :--- | :--- |
| **Issue** | ISS-136 (visual check of M-0122 ambient occlusion, 2026-12-03) |
| **Severity** | major (blocks the ambient occlusion deliverable of [M-0122](../../src/roadmap/phase-12/M-0122.md)) |
| **Milestone** | [M-0175](../../src/roadmap/phase-12/M-0175.md) (proposed fix that did not work) and [M-0122](../../src/roadmap/phase-12/M-0122.md) |
| **Status** | open, under investigation |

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

So the brightening happens in how the glass composes with what is behind it, or in the pass setup that AO adds (the camera's depth and normal prepasses). Neither can be fixed by a glass-only shader. Next: compare the glass pass with the prepasses on and off, which needs a change to the camera setup, not the material.

1. Run the cabin pose with `smaa`, `ao=on`, and `glass_reflections=false`. **Result (2026-12-03):** the setting applied, and the windshield is unchanged (luma 0.645, sharpness 0.1625, against 0.644 and 0.1626 with reflections on). The glass look path is ruled out as the cause (candidate 1).
2. Run with `ao=on` and the glass material removed from the windshield (standard material, the current setup). Already done: no change, so the glass copy is not the cause.
3. Compare the windshield with the AO depth buffer visualised (debug view, if Bevy 0.20 exposes it) to see the depth value at glass pixels.
4. If the brightening comes from the prepass or post-processing, the fix is in how the transparent pass sees depth, not in the material. That is a render-internals change, to be scoped separately.

## Acceptance

- The source of the brightening and speckle is identified with a measured experiment, recorded here.
- A fix is chosen, with an Off value that reproduces today's picture (MAE below the card's 0.5 % limit, measured against the run-to-run noise of 0.45 to 0.81 %).
- The windshield luma with AO on is within the M-0122 contact-darkening band, and the seats still darken.
