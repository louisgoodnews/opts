---
id: OPTS-127
type: epic
title: "Epic: direct Bevy dependencies outside the exempt crates (rule 4)"
status: blocked
resolution: null
priority: high
severity: major
milestone: null
epic: null
blocked_by: []
relates_to: []
commits: [3a0de5ab, 41b5cab6, c6e6abe4, a09b6364]
labels: []
created: 2026-11-30
updated: 2027-01-02
---

# OPTS-127: Epic: direct Bevy dependencies outside the exempt crates (rule 4)

| Field | Value |
| :--- | :--- |
| **Issue** | OPTS-127 (follow-up of OPTS-126; owner decisions of 2026-11-27 and the facade decisions recorded below). OPTS-126 is not changed by this issue |
| **Severity** | major (architecture: 25 crates declare `bevy` directly against rule 4 of the crate graph) |
| **Milestone** | none yet; to be assigned by the owner |
| **Status** | blocked: the open runtime checks need a game run (resource registration and one world load) |

## State at `master` (fixed 2026-12-29)

Method: `grep -rnE '^bevy(\.| )' crates/*/Cargo.toml`.

- **5 crates declare `bevy`:** `opts-bevy`, `opts-bevy-core`, `opts-game`, `opts-game-state`, and `opts-gui`.
- The 2 regressions spotted earlier on 2026-12-29 (`opts-ambient-occlusion/Cargo.toml:15` and `opts-anti-alias/Cargo.toml:15`) have been migrated onto `opts_bevy::bevy` with manual `Component` + `Resource` impls via `opts_bevy::resource_marker::register_resource_marker`, and their direct `bevy` dependencies were removed.

## State at integration `a09b6364` (checked 2026-12-01)

Method: `grep -l '^bevy\b' crates/*/Cargo.toml`.

- **5 crates declare `bevy`:** the exempt `opts-bevy`, `opts-game`, `opts-game-state` and `opts-gui`, and the
  facade `opts-bevy-core` (the one addition of decision 1, amended 2026-11-30). No other crate declares it.
  The 25 non-exempt crates of the list below no longer declare `bevy` (stages 1 to 3).
- **Stage 4 is not done.** The rule 4 text in `docs/src/architecture/crate-graph.md` is unchanged, because the
  exempt crates still declare `bevy`. The list shrinks only when they stop declaring it; it is not extended.
- **Open before closure:**
  - resource registration (`contains_resource::<T>()`) of the converted resources, in a game run;
  - the loading pipeline's tuple rebinding (`LoadAssetsParams`, `opts-game` `in_game/loading_pipeline.rs`) in a real world load;
  - owner sign-off on the `MainCamera` `Reflect` removal in `opts-main-camera` (stage 1 deviation);
  - owner question: milestone.

## Owner decisions (binding)

1. **The rule 4 list does not grow.** It shrinks over time. No crate may be added to the list of crates
   that declare `bevy` directly. **Amended 2026-11-30 (owner's choice of option (a) below):** the one
   addition is the new lower facade crate `opts-bevy-core`, which declares `bevy` and is named in rule 4
   and in the crate-graph page. No other crate is added.
2. **Direction: the facade rule.** `opts-bevy` is the single Bevy facade. Every other crate imports Bevy only
   through `opts-bevy`. `opts-bevy` depends on no crate that depends on it. Wrappers of another crate's types
   inside `opts-bevy` are not allowed (the same rule as OPTS-126).
3. **Manual trait impls, not derives.** A crate whose `Component` or `Resource` types need the derive writes
   the trait impls by hand through `opts_bevy::bevy::ecs` (`component::{Component, StorageType, Mutable}`,
   `resource::{Resource, IsResource}`). A resource impl must register the `IsResource` marker (required
   component) and use sparse-set storage, as `#[derive(Resource)]` does. Without them `contains_resource::<T>()`
   is false. The regression fix `b6e85bab` (OPTS-126) is the reference for this pattern.
4. **Follow-up epic.** This work is OPTS-127. OPTS-126 keeps its own scope and stages.

## Current list (integration `6f604f6e`, checked 2026-11-30)

Method: `[dependencies]` and `[dev-dependencies]` of every `crates/*/Cargo.toml` with a `bevy` line
(`^bevy([. =]|$)`). No crate declares `bevy` in `[dev-dependencies]`, `[build-dependencies]` or as a
`[dependencies.bevy]` table.

- **29 crates declare `bevy` directly** (all in `[dependencies]`).
- **4 exempt** (rule 4 and its amendment): `opts-bevy`, `opts-gui`, `opts-game`, `opts-game-state`.
- **25 not exempt** (this epic): 13 in layer 2, 12 in layer 3.

The OPTS-126 count (25 for OPTS-127, 4 exempt) is confirmed.

| Layer | Crates that declare `bevy` (not exempt) |
| :--- | :--- |
| L2 (13) | `opts-audio`, `opts-bevy-bus-stops`, `opts-bevy-ground`, `opts-bevy-instancing`, `opts-bevy-moon-material`, `opts-bevy-texture-sentinel`, `opts-consist-plan`, `opts-light-quality`, `opts-main-camera`, `opts-scene-trace`, `opts-spatial-zones`, `opts-vehicle-script-texture`, `opts-world-stats` |
| L3 (12) | `opts-app-args`, `opts-attachments`, `opts-benchmark`, `opts-catalogue-service`, `opts-exhaust`, `opts-new-game-types`, `opts-notification`, `opts-pause-report`, `opts-shell-calendar`, `opts-shell-dialog`, `opts-shell-nav`, `opts-world-load` |

Use of Bevy in the 25 (grep evidence, 2026-11-30; `derive` = `derive(Component` or `derive(Resource`,
`path` = `bevy::` or `opts_bevy::bevy::` in code outside `use` lines and comments):

| Use | Crates | Count |
| :--- | :--- | :--- |
| Derive only (derives, no path reference; prelude glob imports not counted) | `opts-app-args`, `opts-bevy-bus-stops`, `opts-exhaust`, `opts-main-camera`, `opts-shell-dialog`, `opts-world-stats` | 6 |
| Derive and types in logic | `opts-audio`, `opts-bevy-instancing`, `opts-catalogue-service`, `opts-light-quality`, `opts-new-game-types`, `opts-shell-calendar`, `opts-shell-nav`, `opts-spatial-zones`, `opts-vehicle-script-texture`, `opts-world-load` | 10 |
| Types and logic, no derive | `opts-attachments`, `opts-benchmark`, `opts-bevy-ground`, `opts-bevy-moon-material`, `opts-bevy-texture-sentinel`, `opts-consist-plan`, `opts-notification`, `opts-pause-report`, `opts-scene-trace` | 9 |

The grep split is a first estimate. Crates with `use bevy::prelude::*` use Bevy types without a path, so
"derive only" is confirmed only by the compile of each stage. 16 of the 25 crates have `derive(Component|Resource)`
lines (`opts-world-load` 36, `opts-shell-nav` 20, `opts-light-quality` 7, `opts-spatial-zones` 5, `opts-audio` 4,
`opts-exhaust` 4, `opts-new-game-types` 4, `opts-bevy-instancing` 2, `opts-shell-dialog` 2, others 1).

## Blocker found while recording the list: the facade cycle

Stage 1 as planned (the `opts-bevy-*` leaves first) collides with decision 2. `opts-bevy` depends on the
crates that would have to import it: `opts-bevy-bus-stops`, `opts-bevy-ground`, `opts-bevy-instancing`,
`opts-bevy-moon-material`, `opts-bevy-texture-sentinel`, `opts-main-camera`, `opts-scene-trace`, `opts-audio`,
`opts-light-quality` and `opts-spatial-zones` (`crates/opts-bevy/Cargo.toml`). It also re-exports `bevy`
(`crates/opts-bevy/src/lib.rs:21`). A crate that `opts-bevy` depends on cannot depend on `opts-bevy` (cycle).

**Owner answer (2026-11-30, by question): option (a), "Lower facade crate".** A new crate `opts-bevy-core`
holds the Bevy re-export (`pub use bevy;`) and the surface the leaves need. The leaves import through it.
`opts-bevy` re-exports it and depends on the leaves; there is no cycle. Decision 2 is kept.

**Conflict recorded (not silently accepted).** Option (a) is not free of decision 1: `opts-bevy-core` must
declare `bevy` directly, so one crate is added to the list of crates that declare `bevy`. Decision 1 said the
list does not grow. The owner chose (a) knowing this, and decision 1 is amended once, exactly: the new
facade crate `opts-bevy-core` is the only addition, named in rule 4 and in the crate-graph page. No other
crate may be added. The amendment is the owner's choice of 2026-11-30.

**Stage 0 is done** with this answer. The list after stage 0 is 29 declaring crates plus the new facade, which
makes 30 at the start of stage 1 (`opts-bevy-core` added, nothing removed yet).

## Stages

Each stage is a manual-impl or move change with the same logic. Each stage compiles, passes
`cargo test --workspace --no-fail-fast`, and passes `scripts/crate_graph.py --check`. Build commands go
through the sequential lock (`cargo-seq.sh`).

0. **Decide the facade cycle: done 2026-11-30, option (a), with decision 1 amended once (see above).**
1. **Leaves: the `opts-bevy-*` crates and two more crates with no internal dependencies.** The five crates
   `opts-bevy-bus-stops`, `opts-bevy-ground`, `opts-bevy-instancing`, `opts-bevy-moon-material` and
   `opts-bevy-texture-sentinel`, plus `opts-main-camera` and `opts-scene-trace` (no internal dependencies). All seven are dependencies of `opts-bevy`,
   so their import route is set by the answer to the cycle question.
   Their import route follows the answer to the cycle question.

   **Stage 1 as run (2026-11-30, branch `agent/iss127-facade`).** The ten leaves are `opts-bevy-bus-stops`,
   `opts-bevy-ground`, `opts-bevy-instancing`, `opts-bevy-moon-material`, `opts-bevy-texture-sentinel`,
   `opts-main-camera`, `opts-scene-trace`, `opts-audio`, `opts-light-quality` and `opts-spatial-zones`. Each
   declares `opts-bevy-core` instead of `bevy`, and imports as `opts_bevy_core::bevy::...` (`src` and `tests`).
   The facade `opts-bevy-core` (new, declares `bevy`, depends on no workspace crate) re-exports Bevy and
   holds `resource_marker::register_resource_marker`, the `IsResource` registration of the derive.
   `opts-bevy` keeps its own `bevy` declaration (exempt) and re-exports `opts_bevy_core::bevy`.
   Derives replaced by hand-written impls (the derive resolves `bevy` through the manifest and fails
   without it): `Component` 7 types, `Resource` 13 (sparse-set, `IsResource` registered through the helper),
   `SystemSet` 2, `Message` 2, `Asset` and `VisitAssetDependencies` 2, `TypePath` 2, and `AsBindGroup` 1
   (`MoonMaterial`, non-bindless, in `opts-bevy-moon-material/src/bind_group.rs`, the layout and bind group of
   the derive). `Component` impls carry the clone behaviour the derive selected: `ComponentCloneBehavior::clone` for `Clone` types, `Default` for the others (the two resources without `Clone`).
   **Deviation, owner to confirm:** `MainCamera` (`opts-main-camera`) lost `#[derive(Reflect)]` and
   `#[reflect(Component)]`. No code registers or reads its reflection (`grep` finds no `register_type` or
   type-registry lookup of it), and a hand-written `Reflect` impl for a unit marker was not justified.
2. **Stage 2 (7 crates, done on `agent/iss127-stage2` and merged; not in stage 3):** `opts-app-args`, `opts-attachments`,
   `opts-benchmark`, `opts-catalogue-service`, `opts-consist-plan`, `opts-exhaust`, `opts-new-game-types`.
   (`opts-audio`, `opts-light-quality` and `opts-spatial-zones` were moved to stage 1, by the owner's stage 1
   list of 2026-11-30.) After stage 1, 15 non-exempt crates still declared `bevy`.
3. **Stage 3 (8 crates, done on `agent/iss127-stage3`; the second half of the 15):** `opts-notification`,
   `opts-pause-report`, `opts-shell-calendar`, `opts-shell-dialog`, `opts-shell-nav`,
   `opts-vehicle-script-texture`, `opts-world-load`, `opts-world-stats`. Each removes its direct `bevy` line and
   imports through `opts_bevy::bevy`. Derives replaced by hand-written impls: `Resource` as sparse-set with the
   `IsResource` marker (`opts_bevy::resource_marker`, a re-export added to `opts-bevy`); `SystemParam` derives
   replaced by tuple type aliases (`LoadAssetsParams` and similar) or a plain struct with a `From` impl. Six
   files (`opts-shell-nav/src/{nav,frame,registry}.rs`, `opts-world-load/src/traffic.rs`,
   `opts-world-load/src/traffic/scheduled.rs`, `opts-world-load/src/tile/streaming.rs`) moved their generated
   impls to child modules `bevy_impls.rs` in a folder of the same name. Outside the eight crates, one
   import line changed in `opts-game` (`in_game/loading_pipeline.rs`, `LoadAssetsParams`, and its re-export in
   `in_game/omsi_world/mod.rs`). Still declaring `bevy` after stage 3 (12 crates): the exempt four (`opts-bevy`,
   `opts-game`, `opts-game-state`, `opts-gui`), the facade `opts-bevy-core`, and the seven stage 2 crates.
   Runtime check not done: the resource registration (`contains_resource::<T>()`) of the converted resources
   needs a game run.
4. **Rule text, last.** Only when a crate of the exempt list (`opts-gui`, `opts-game`, `opts-game-state`)
   no longer declares `bevy`, remove it from rule 4 in `docs/src/architecture/crate-graph.md`. The list is
   never extended.

## Done when

- `grep -l '^bevy\b' crates/*/Cargo.toml` lists exactly the exempt crates of rule 4 (`opts-bevy`, `opts-gui`,
  `opts-game`, `opts-game-state`) and the facade `opts-bevy-core` (decision 1 amendment), and no other crate.
  Count: 5 at `a09b6364` (checked 2026-12-01); 29 at the 2026-11-30 check.
- No `derive(Component)` or `derive(Resource)` remains in a crate that was converted. Resource impls
  register `IsResource` and use sparse-set storage.
- `opts-bevy` depends on no crate that depends on it (check with `cargo metadata`, the cycle rule).
- No wrapper of another crate's type exists in `opts-bevy`.
- The rule 4 text (`crate-graph.md`) names the list the grep gives, and says the list does not grow.
- `python3 scripts/crate_graph.py --check` passes.

## Decision brief (2026-12-31)

**Number of open questions: 4.**

**Status check (grep, 2026-12-31).** `grep -l '^bevy\b' crates/*/Cargo.toml` is the ticket's method. The rule-4 list is the four exempt crates plus the facade `opts-bevy-core`. The remaining work is stage 4 (rule text) and the runtime checks.

### Q1. Sign-off on the `MainCamera` reflection removal (stage 1 deviation)

- **A. Accept.** The ticket found no `register_type` or type-registry lookup of `MainCamera`. The current file `crates/opts-main-camera/src/lib.rs:14-15` derives only `Debug, Clone, Copy, Default`, as the ticket says. Benefit: no hand-written `Reflect` for a unit marker. Cost: a type that can no longer be reflected. Risk: a future reflection use fails at compile time, not at runtime, so the risk is low.
- **B. Restore `Reflect`** with a manual impl. Benefit: no behaviour change at all. Cost: a manual impl the ticket found unjustified.

**Recommendation: A.** The ticket's reasoning holds for what the repository does today.

### Q2. Runtime checks that need a game run

Two checks are open: `contains_resource::<T>()` for the converted resources, and the loading pipeline's tuple rebinding (`LoadAssetsParams`, `crates/opts-game` `in_game/loading_pipeline.rs`) in a real world load. Both need a run. **Owner needs:** one game session with a world load and a resource-presence log. Not done here.

### Q3. Milestone

Unassigned. **Owner needs:** name the milestone.

### Q4. Rule 4 text (stage 4)

The ticket says the rule text changes only when an exempt crate (`opts-gui`, `opts-game`, `opts-game-state`) drops `bevy`. Those three still declare it (the ticket's 2026-12-29 state). So stage 4 cannot happen soon. **Recommendation:** amend the wording now to say the list shrinks and does not grow (decision 1), which is true today, and leave the names for later. **If the owner defers:** the rule text describes a list that no longer matches the ticket's own 2026-12-29 state.

**Owner needs:** Q1 (A); a game run for Q2; a milestone for Q3; a yes to the Q4 wording.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: Accept the removal of `MainCamera` reflection; see [0098](../../../decisions/0098-owner-decisions-2027-01-02-crates-gates-and-process.md).
- **Q2.** Open on 2027-01-02, not decided. Recommendation: One world load with a resource-presence log; see [0098](../../../decisions/0098-owner-decisions-2027-01-02-crates-gates-and-process.md).
- **Q3.** Open on 2027-01-02, not decided. Recommendation: The owner names the milestone; see [0098](../../../decisions/0098-owner-decisions-2027-01-02-crates-gates-and-process.md).
- **Q4.** Decision 2027-01-02: The list does not grow. `crate-graph.md` rule 4 already says so; the owner aligns the other places; see [0098](../../../decisions/0098-owner-decisions-2027-01-02-crates-gates-and-process.md).

## Decisions of 2027-01-02, round 2

Taken by the decision agent under the owner's advance authorisation, unless the line names the owner.

- **Q3.** Decision 2027-01-02: None. What remains is the rule text and one game run. See [0100](../../../decisions/0100-owner-decisions-round-2-2027-01-02.md). Follow-up: this ticket.

## Blocked (2027-01-02)

2027-01-02 swarm b06: blocked, the open runtime checks need a game run (resource registration and one world load). Checked: on `origin/master`, exactly `opts-bevy`, `opts-bevy-core`, `opts-game`, `opts-game-state` and `opts-gui` declare `bevy`; rule 4 in `crate-graph.md` (with its two amendments) names them and says the list does not grow; `crate_graph.py --check` reports 0 differences. What remains (decision 0100, Q3) is one game run with a world load that shows the converted resources present (`contains_resource`) and the `LoadAssetsParams` tuple working.
