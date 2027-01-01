---
id: OPTS-193
type: bug
title: "The transmap debug log labels `[matl_alpha]` mode 3 as \"blend\""
status: done
resolution: obsolete
priority: medium
severity: null
milestone: null
epic: null
blocked_by: []
relates_to: []
commits: [d25eb25d]
labels: []
created: 2026-12-14
updated: 2026-12-25
---

# OPTS-193: The transmap debug log labels `[matl_alpha]` mode 3 as "blend"

| Field | Value |
| :--- | :--- |
| **Priority** | P2 |
| **Milestone** | none assigned. Found during the `[matl_alpha]` test work (ROADMAP line near 638, deferred cleanup of M-0006). |
| **Status** | done: closed 2026-12-14 as obsolete (owner decision); the orphan file was removed in `d25eb25d`. Opened 2026-12-13. |
| **Area** | `opts-bevy` model loading, transmap composition log |

## Summary

`body_alpha_label` in `crates/opts-bevy/src/model/o3d_loading/part_builder/texture_and_material/transmap_log.rs` (around lines 12 to 18) maps the `[matl_alpha]` mode to the label written in the `transmap composition` debug log. It has arms for `Some(1)`, `Some(0)` and the glass case, and a catch-all `_ => "blend"`. Mode 3 falls into the catch-all.

The material actually built for mode 3 is not blend. `materials.rs` (around line 59 of the same part builder) gives `AlphaMode::Blend` only for mode 2 and `AlphaMode::Mask(0.5)` for every other non-zero mode. So the log says `body_alpha = "blend"` while the material is a cutout.

## Why it matters

The log label is the first thing someone reads when debugging a transmap. For mode 3 it points at the wrong alpha path. No rendering is wrong today; only the log is.

## Acceptance

- Decide what mode 3 means before changing the label. Nothing in the docs defines it (`docs/src/formats/text/sco.md`, the `[matl_alpha]` row, calls it undocumented; `community-crosscheck.md` Q-CC02 lists it as open). Until that question is answered, the label should say what the material actually is, not a guess.
- Add a test that pins the label for modes 0, 1, 2, 3 and none, and that the label matches the `AlphaMode` the material gets.
- No file over 150 code lines and no function over 80 (`scripts/structure_audit.py check`).

## Resolution (2026-12-14)

Closed as obsolete by the owner's decision (option A). `transmap_log.rs` was never compiled: it came in with the WIP commit `18b7d933` (2026-11-25, "not built"), `texture_and_material.rs` declares only `glass` and `lighting`, and nothing called `log_transmap_pass`. So the wrong `"blend"` label was never written to any log. The log that runs, `transmap slot alpha at spawn` in `part_builder/assemble.rs`, prints the material's real `AlphaMode`.

The file was removed in `d25eb25d`. What OMSI's `[matl_alpha]` mode 3 means is still open (Q-CC02 in `community-crosscheck.md`; the mutation-test line of M-0006 in `ROADMAP.md`); this issue does not answer it.
