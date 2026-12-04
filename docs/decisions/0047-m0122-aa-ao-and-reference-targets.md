# 0047: M-0122 anti-aliasing default, ambient occlusion coupling and the image-metric starting targets

| Field | Value |
| :--- | :--- |
| **Status** | decided |
| **Date** | 2026-12-03 |
| **Decided by** | the project owner, on the recommendations of two research agents (anti-aliasing: `ade6fa15`; reference targets: `a4eeef17`), recorded by the coordinating session |
| **Scope** | M-0122 deliverables: the anti-aliasing setting (`6dc71a8b` on `agent/m0122-aa`, not merged), ambient occlusion, the image-metric checks of acceptance criteria 3 and 5 |

## Context

[M-0122](../src/roadmap/phase-12/M-0122.md) needs an anti-aliasing setting and ambient occlusion (AO). Bevy 0.20's SSAO is skipped unless `Msaa::Off`, and the game's main camera runs MSAA 4x by default. Acceptance criterion 5 says each new effect's Off value must reproduce today's picture (MAE below 0.5 %). The unmerged commit `6dc71a8b` maps the anti-aliasing "off" to no anti-aliasing at all, which is not today's picture.

## Decision

1. **Default anti-aliasing stays MSAA 4x.** The options are `msaa4` (the default), `smaa` and `off`. TAA is not offered in this milestone. MSAA 4x is the only mode that keeps alpha-to-coverage foliage smooth and leaves today's picture unchanged.
2. **Criterion 5's "Off value" for anti-aliasing is `msaa4`,** the setting value that reproduces today's picture, so criterion 5 is met as written and no waiver is granted. The option named `off` in the commit (no anti-aliasing at all) is a separate choice and is not the criterion-5 Off value.
3. **AO is available only when anti-aliasing is not MSAA.** AO runs with `smaa` (the recommended pairing) or `off`. With the default `msaa4`, AO stays off. Enabling AO must say why it is unavailable.
4. **Image-metric starting targets are accepted as proposals,** to be confirmed by measurement and the owner's look:
   - contrast (luma standard deviation, full frame): 0.15 to 0.30, to be replaced by the median of the Phase 8 screenshots plus or minus 15 % once measured;
   - darkest pixel: at least 0.02;
   - ground sharpness (Laplacian) on the cobble and kerb crops: at least 100 % of the pre-change image, within the 1 % reproducibility tolerance of `visual-ab.md`;
   - AO contact darkening under the bus and in the cabin: at least 3 % darker than the image without AO;
   - bloom halo on a white sign: at most 8 px, where the light is more than 2 % above the no-bloom image (no tool measures this yet);
   - shadow edge crispness: deferred to [M-0091](../src/roadmap/phase-8/M-0091.md).
5. **The bus-stop scene is `Bad_Huegelsdorf_2020` with `MAN_SD200/MAN_SD77.bus`.** The poses in `scripts/visual-views/m0122-reference.poses` are tuned to a real bus stop on that map in a later step.

## Consequences

- No default picture changes. AO and SMAA are opt-in.
- The image-metric checks (criterion 3) are not yet measured. The frame-time criterion (criterion 1) is still not measured on a verified bus-stop view; the owner decision of 2026-12-03 on that criterion stands in the M-0122 notes.
- The milestone stays In Progress until the AO and anti-aliasing work and the A/B report are done, and the owner has looked at the result.

## Open

- Frame-time cost of each anti-aliasing mode and of AO on the RTX 3060 at 1920x1080 (not measured).
- SMAA foliage quality against MSAA on the cutout views (not seen).
- TAA is not in scope; if it is wanted later, it needs its own decision (ghosting limit on pans).
