---
id: OPTS-058
type: bug
title: "MAN EN92 bus roof is partially transparent"
status: blocked
resolution: null
priority: low
severity: minor
milestone: null
epic: null
blocked_by: []
relates_to: []
commits: [82079af5]
labels: []
created: 2026-11-24
updated: 2027-01-02
---

# OPTS-058: MAN EN92 bus roof is partially transparent

| Field | Value |
| :--- | :--- |
| **Issue** | OPTS-058 (local register: [issues-2026-11-18](../../../audit/issues-2026-11-18.md)) |
| **Severity** | minor (player) |
| **Milestone** | to be triaged |
| **Status** | blocked: needs a game run that reproduces the MAN EN92 roof view and records the camera position (decision 0099). |

## Problem

The roof of the MAN EN92 bus is partly transparent: the roof surface does not hide what is behind it (report 2026-11-24, with a screenshot of the bus at a stop; the screenshot is not stored in the repo).

## Next

1. Reproduce on the MAN EN92 in the game and record the camera position where the roof is see-through.
2. Check the model material of the roof (blend mode, alpha, cull) in the vehicle model and its material file, without copying game content into the repo.
3. Fix and add a test that the roof material is opaque, or document the intended transparency.

## Investigation (2026-11-24, branch `agent/iss058-fix`)

Status: **blocked on an owner decision; no code change.** The cause is not confirmed.

### What the model text says (facts from `model_EN92.cfg`, text only)

- The roof body is `EN92\EN92_wagenkasten.o3d` (cfg line 5112). Its only material is `EN92_1.tga`, with
  `[matl_envmap]`, `[matl_bumpmap]` and an empty `[matl_transmap]` (line 5136: the first parameter line is blank, so
  `model_arity` reads no transmap). It has no `[matl_alpha]`, no `[alphascale]` and no `[matl_noZwrite]`.
- The roof hatches `EN92_Dachluke_{H,V}*.o3d` (cfg lines 3768 and 4018) use the same `EN92_1.tga` with the same empty
  transmap, and no `[matl_alpha]`.
- The dirt overlay `EN92_wagenkasten_dreck.o3d` (line 6348) is a blended overlay (`[matl_alpha] 2`,
  `[alphascale] Dirt_Norm`). It is a separate mesh with a dirt texture, not the roof surface.

So the cfg does not ask for a transparent pass on the roof. Per `[matl_alpha]` and `[matl_transmap]` rules
(`crates/opts-bevy/src/material.rs` `uses_texture_alpha`, `TextureOverride::is_alpha_overlay`), the roof is opaque
by the text.

### What decides the alpha mode in the loader

`crates/opts-bevy/src/material.rs`:
- `effective_diffuse_alpha` (line 47): a diffuse alpha below 0.01 is read as 1.0 (opaque).
- `o3d_material_to_standard_material` (line 79) and `x_material_to_standard_material` (line 136): a diffuse alpha
  below 0.999 selects `AlphaMode::Blend`.

For `EN92_1.tga` with no `[matl_alpha]` and no transmap, the roof is therefore transparent only if the diffuse alpha
stored in the `.o3d` material for that slot is between 0.01 and 0.999. That value is in the binary `.o3d` file, which
this investigation did not read (ADR-0002 and the rule for this issue: no inspection of OMSI binaries). The
transparency therefore cannot be confirmed or excluded from the text files.

### What is needed to decide

1. Owner decision: may the diffuse alpha of the `EN92_wagenkasten.o3d` material (and the `Dachluke` hatches) be read
   with the repo's existing `o3d_materials` tool (a read of the binary, outside this investigation's rules)? Or is the
   roof transparency to be checked in the game only?
2. If the diffuse alpha is between 0.01 and 0.999: OMSI draws the material with its own alpha, so the transparency is
   the model's intent unless the owner says otherwise. The fix would then be a model/material decision, not a loader fix.
   If the alpha is 0 or missing, the loader already reads it as opaque (`effective_diffuse_alpha`), and the cause is
   elsewhere (for example the sort order of the blended dirt overlay on the roof).
3. Game reproduction (step 1 of Next) is not done in this pass: a build of `opts-game` is needed first, and it does not
   change the decision above.

## Decision brief (2026-12-31)

### Q1. May the repository read the roof material's alpha from the binary `.o3d` file?

- **Options**
  - A. Allow a read of the diffuse alpha with the existing `o3d_materials` tool. Benefit: decides the cause from data. Cost: it is a binary read of an OMSI file, which the ticket itself rules out. Risk: a clean-room policy exception (ADR-0002, CLAUDE.md §8).
  - B. Reproduce in the game first: record the camera position and the material from the game, no binary read. Benefit: stays within policy; shows the real symptom. Cost: a game run. Risk: the symptom may be the dirt overlay's sort order, not the roof.
  - C. Close as intended model transparency. Cost: if it is a defect, a visible bug stays. Risk: medium.
- **Evidence**
  - `EN92_1.tga` has no `[matl_alpha]`, no `[alphascale]`, and an empty transmap (ticket lines 44-50, from `model_EN92.cfg`, unverified here).
  - Loader threshold: `effective_diffuse_alpha` in `crates/opts-bevy/src/material.rs:48` (verified); the blend branch is in the same file (cited at line 79, unverified).
  - Contradiction in the ticket: the header says "fixed in code (`82079af5`)", while the investigation section says "blocked on an owner decision; no code change". Confirm which is true.
- **Recommendation: B first, then A only if the game run cannot show the cause.** The policy question should be answered by the owner, not assumed by the agent.
- **If the owner defers:** the roof stays as it is; the ticket stays blocked.
- **Owner provides:** (1) the policy decision A or not; (2) a game screenshot with the camera position; (3) confirmation whether `82079af5` changed this roof or only a test.

**Index hand-off:** Q1 (policy decision on binary reads) is the decision; the game check is needed anyway.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: Reproduce in the game first and record camera position and material; no binary read for now; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).

## Blocked (2027-01-02)

2027-01-02 swarm b01: blocked, needs a game run and an installation. `82079af5` is on `master` (threshold 0.99 in `crates/opts-bevy`, with a material test); its commit body reports a run in the game with the roof slot opaque, but no camera position or screenshot is recorded in the repository, so the check decision 0099 asks for is open. The older "no code change" investigation section above predates `82079af5`.
