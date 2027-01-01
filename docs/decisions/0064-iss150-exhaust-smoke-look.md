# 0064: OPTS-150: the look of the exhaust puffs (smoke, not spheres)

- **Status:** accepted 2026-12-21 (owner chose option A)
- **Date:** 2026-12-10
- **Decided by:** research agent proposal, not yet accepted; the owner decides (see "What the owner must decide")
- **Scope:** OPTS-150 (Story 5.1), milestone M-0117; the code in `crates/opts-exhaust` (`emit.rs` `puff_assets`, the puff entity and its per-frame update in `lib.rs` and `emit.rs`)
- **Supersedes:** none

## Context

**Current look.** Each puff is a `Sphere::new(0.5)` mesh (the default UV resolution of the Bevy primitive, shared by all puffs) with one flat `StandardMaterial`: base colour (0.82, 0.82, 0.8) at alpha 0.45, `AlphaMode::Blend`, `unlit: true`, no texture (`crates/opts-exhaust/src/emit.rs:103-110`). Every puff has the same colour and alpha for its whole life. The only change over time is the scale (`PUFF_SIZE_M` 0.35 m growing to twice that over 1.5 s, `emit.rs` `age_puffs`) and the straight drift (`DRIFT_M_PER_S` = (0, 0.8, -0.6)). The result reads as small grey balls, as OPTS-150 reports for the MAN SD200 in the cockpit and external views (2026-12-08).

**What is specified already.** M-0117 asks for "a particle effect at the exhaust position, visible by temperature and engine load", and its acceptance criterion 5 asks for a visible plume in a screenshot at 5 °C and none at 30 °C idle, with a cost of at most 0.3 ms per frame with ten vehicles. That criterion is not measured yet. No document in `docs/src` or `docs/dev` specifies the visual look of a puff: the search for exhaust, puff and smoke finds the emission rule (`opts-sim::exhaust`, `MAX_PUFFS_PER_S` = 6, `PUFF_LIFETIME_S` = 1.5), the crate plan (`docs/dev/crate-split-exhaust.md`) and the vehicle-emitter notes in `docs/src/formats/text/vehicles/model_cfg.md` (lines 381-406). The model_cfg notes list the OMSI `[smoke]` fields (size and alpha at start and end, RGB, velocity). Their meaning is still an open question (Q-008), and OPTS does not read them for the look.

**Constraints that stay.**

1. The cap stays. `ExhaustSettings.cap` is the user setting `graphics.exhaust_particles` (range 4 to 48, default 12), shared by all emitters.
2. The nearest-N choice stays. `NEAREST_N` = 4 others besides the player's vehicle, distance fade 25 m to 100 m, AI load 0.3 (`crates/opts-exhaust/src/nearest.rs`).
3. The emission rate stays (`opts_sim::exhaust::puff_rate_per_s`). This decision changes only how a puff looks, not how many there are or where they are born.
4. The frame-time target is the M-0117 figure: at most 0.3 ms per frame with ten vehicles, measured at the current cap (12 by default, 48 at most). The look must not raise the cost at the cap beyond that target.
5. **No OMSI content.** The puff look is not built from OMSI assets, textures, `.dds` or `.o3d` files, or from OMSI binaries (ADR-0002, `docs/src/adr/0002-clean-room-policy.md`). Any texture is either self-authored (a PNG committed under the project's own licence) or generated in code at start-up from a formula. The look must not copy a smoke texture or colour table from OMSI or from a GPL project. The OMSI `[smoke]` values are not an input to the look in this decision.

## Options

### A. Soft textured billboard with a per-puff alpha curve

Each puff is a flat quad that turns to face the main camera every frame. The quad uses a soft, noisy alpha texture generated in code (for example, 64 x 64 or 128 x 128 texels of fractal value noise multiplied by a radial falloff, computed once and stored as an `Image`). Each puff carries its own curve over its age: alpha rises quickly from 0 to about 0.45, holds, then falls to 0 at the end of its life; the colour goes from a warm grey near the outlet to a lighter grey as it ages; the scale grows as today. The texture and the mesh (one quad) are shared by all puffs.

- **Cost:** a quad has 4 vertices and 2 triangles, against several hundred for the sphere, so vertex cost falls. Fill cost rises: up to 48 large translucent quads overlap in the cockpit view. A camera-facing update is one transform write per puff per frame (at most 48), which is negligible. Work to do: one generated texture, one orientation system, and an alpha-curve function (a pure function, testable without Bevy).
- **Risk:** (1) Fill rate and overdraw in close cockpit views, where a 0.7 m quad can cover a large part of the screen; this is the main frame-time risk. (2) Sorting of translucent entities can flicker when puffs overlap. (3) If the quad is not oriented, it looks wrong from the side; the orientation must follow the camera, not the vehicle. (4) A custom shader is not needed for the first version, but a `StandardMaterial` with a texture and `unlit: true` may not give the soft edge that is wanted; a custom material (a new WGSL file) is then a second step and needs owner approval.
- **How it is checked:** (a) a capture (`capture.burst` or a screenshot through the control protocol) of a cold-start bus at 5 °C at idle in the cockpit view and in an external view, before and after, named after this decision; (b) a capture at 30 °C idle, which must show little or nothing, as M-0117 criterion 5 asks; (c) a frame-time measurement on the M-0117 ten-vehicle scene at cap 12 (default) and cap 48, with `graphics.exhaust` off and on, using the frame timing of the control protocol (`debug.stats`, `frame_ms`), median over a fixed run; the difference must be within 0.3 ms; (d) a unit test for the alpha and colour curve, and a test that the texture generator is deterministic (the same bytes on every run).

### B. Mesh with noise (lumpy shared mesh)

Keep the puff as a sphere-like mesh, but build a shared lumpy mesh once in code: an icosphere subdivided to a few hundred triangles with vertices displaced by a seeded noise function. The same per-puff alpha and colour curve as option A is added. The material and the mesh stay shared, so there is no per-puff cost beyond today's.

- **Cost:** the same draw cost as today (one mesh, shared material), a higher vertex count only once at start-up. No per-frame orientation work. A one-off mesh generation step at the first puff.
- **Risk:** the silhouette stays a solid blob. Because the material is translucent and unlit, lumps read as a rock or a cloud from far away and do not look like a plume, so the look gain may be small. A noisy mesh also shows faceting under the flat unlit shading, and the outline still changes little over a puff's life. Low risk to the frame time; medium risk that the owner still says "grey balls".
- **How it is checked:** the same captures as option A (cockpit and external, cold and warm), and the same frame-time measurement at cap 12 and cap 48. The decision is judged on the captures; the frame time is expected to match today.

### C. Keep the spheres; colour and alpha ramp only

No geometry or texture change. The existing sphere stays, and only the material changes per puff over its life: colour from warm grey to light grey, alpha 0 to 0.45 to 0, with a non-linear curve, plus, optionally, a size and drift per puff chosen at spawn from a seeded generator (today every puff has the same size and drift).

- **Cost:** no extra GPU cost. Per-puff material would make the materials per puff differ, so either the materials are shared by age band (a few materials, for example 8 bands) or a per-puff colour is set through the material instance; the shared-material design of `puff_assets` would have to change. Small CPU cost.
- **Risk:** the look changes little. Round puffs with a fading alpha still read as balls at close range in the cockpit. High risk that the acceptance (puffs read as exhaust) is not met; it is useful only as a cheap first step to check the colour and fade curve before A.
- **How it is checked:** the same captures; the frame time is unchanged by construction, so one measurement at cap 12 is enough to confirm.

## Recommendation

**Option A**, with the alpha and colour curve of option C built into it from the start, and option C kept as the fallback if A misses the frame-time target.

Reasons:

- A is the only option that changes the silhouette to a soft, irregular shape, which is what makes a plume read as smoke. B changes the silhouette but keeps it solid; C changes the colour and fade only.
- The cost is bounded by the cap, not by the look. Quads are cheaper than the sphere in vertices, and the number of puffs is the same. The one real risk (fill rate in close cockpit views) is the thing the frame-time measurement at cap 48 will show.
- The generated texture keeps the clean-room rule: it is computed in code and has no OMSI source.
- If A's frame time fails at the cap, the fallback is to lower the texture size or the quad size near the camera, not to change the cap or the nearest-N choice, which stay as they are.

Suggested order of work once accepted: (1) the curve and colour ramp of C in the existing code, with a capture (small and safe, and it shows whether the fade alone is enough); (2) the generated texture and the camera-facing quad of A behind the same spawn function; (3) the frame-time measurement at cap 12 and 48 against the 0.3 ms target and the captures; (4) the owner's review on the captures.

## Consequences

- If A is accepted, `puff_assets` (`crates/opts-exhaust/src/emit.rs:103-110`) changes from a sphere to a quad and a texture, and the orientation of the puffs is updated per frame (`age_puffs`). The module overview in `crates/opts-exhaust/src/lib.rs:1-6` says "puffs"; it stays correct. The puff size and drift constants (`PUFF_SIZE_M`, `DRIFT_M_PER_S`) may need retuning for the new shape; that is a separate, small change.
- The cap, `NEAREST_N`, the fade distances, the rate and `PUFF_LIFETIME_S` are not changed by this decision.
- A new generated texture needs a deterministic test and no file in the repository from OMSI. If a PNG is committed instead of generated, it must be self-authored and listed in the licence notes.
- A custom shader (only if A's soft edge needs it) is a separate decision: it adds a WGSL file to `opts-exhaust` and a Bevy material type.
- The captures are evidence for the owner's review. Where they are stored is left to the owner; scratch output goes to the nvme scratch folder, not `/tmp`.

## What the owner must decide

1. **Which option:** A (recommended), B, or C alone. Or A with C's curve as the fallback (recommended).
2. **The look target:** realistic exhaust (grey-white, soft, slow expansion) or stylised (clearly readable puffs at a distance). The captures are judged against this target, so it must be fixed first.
3. **The frame-time budget for the look:** keep 0.3 ms per frame with ten vehicles (M-0117 criterion 5), measured at cap 12 and at cap 48, or set a different target. The default cap stays 12 unless the owner changes it.
4. **A custom shader:** allowed if the soft edge of A needs one (a second step, with its own review), or only the `StandardMaterial` path.
5. **The texture source:** generated in code (recommended, no asset file), or a self-authored PNG committed to the repository. OMSI textures are excluded either way.
6. **Who checks the captures:** the owner looks at the cockpit and external captures and signs off the look (the OPTS-150 Done-when). The agent does not sign it off.
7. **Whether the OMSI `[smoke]` fields (size and alpha start and end, RGB) should later drive the look.** This is not decided here: their meaning is open (model_cfg.md, Q-008), so this proposal does not use them.
