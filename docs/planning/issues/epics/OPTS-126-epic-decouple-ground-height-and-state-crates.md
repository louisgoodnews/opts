---
id: OPTS-126
type: epic
title: "Epic: decouple the five crates from Bevy through the opts-bevy facade"
status: blocked
resolution: null
priority: high
severity: major
milestone: null
epic: null
blocked_by: []
relates_to: [OPTS-084, OPTS-095]
commits: [3305691d, 97bdc7a2]
labels: []
created: 2026-11-29
updated: 2027-01-02
---

# OPTS-126: Epic: decouple the five crates from Bevy through the opts-bevy facade

| Field | Value |
| :--- | :--- |
| **Issue** | OPTS-126 (owner decision: the facade rule below, binding; it replaces "wrappers plus decoupling" of 2026-11-27) |
| **Severity** | major (architecture; the five crates did not build on `integration` because of the derive path resolution, and they break OPTS-084 and OPTS-095) |
| **Milestone** | none yet; to be assigned by the owner |
| **Status** | blocked: stages 4 to 7 are open, and Done-when needs a full workspace test run and a named, fixed `opts-game` test, which cannot be run here |

## Decision in force: the opts-bevy facade rule

This rule is binding. It replaces the wrapper design of 2026-11-27 (D-FACADE and D-MARKER, below).

1. `opts-bevy` is the single facade for Bevy. Every other crate imports Bevy only through `opts-bevy`.
2. `opts-bevy` must not depend on a crate that depends on it. The cycle rule of Cargo applies, and
   the facade must sit below its users.
3. Wrappers of another crate's types inside `opts-bevy` are not allowed. No newtype around a type of
   `opts-in-game-types`, `opts-rail-state`, `opts-game-settings`, `opts-session-vehicles` or
   `opts-ground-height` is placed in `opts-bevy`.
4. The five crates keep their types and their logic. Their Bevy derives are replaced by manual trait
   impls through the facade paths `opts_bevy::bevy::ecs::component::{Component, StorageType, Mutable}`
   and `opts_bevy::bevy::ecs::resource::Resource`. The five crates depend on `opts-bevy`, not on `bevy`
   or `bevy_ecs` directly.

**Why.** Two facts decide the design.

- *Orphan rule.* A trait from Bevy can be implemented for a type only in the crate that defines the
  trait or the type. `Component` and `Resource` are Bevy traits, and the wrapper design placed the impls
  in `opts-bevy`, for types of another crate. That impl is an orphan, so each type had to be wrapped in a
  local newtype. An impl written inside the five crates is not an orphan, because the type is local. No
  wrapper is needed.
- *Derive path resolution.* `#[derive(Component)]` and `#[derive(Resource)]` emit paths that resolve
  against the crate's own manifest. A crate that depends only on `opts-bevy` has no `bevy_ecs` entry, so
  the derived code does not compile. A manual impl that names the facade path resolves through the
  `opts-bevy` re-export and needs only the `opts-bevy` edge.

Together these make the facade the right seam: the five crates depend on `opts-bevy` alone for Bevy,
`opts-bevy` depends on none of them, and no wrapper types exist.

## Problem

The five crates `opts-ground-height`, `opts-rail-state`, `opts-game-settings`, `opts-session-vehicles`
and `opts-in-game-types` (split out of `opts-game-state` by OPTS-084) import Bevy through `opts-bevy`
(`opts_bevy::bevy::prelude::*`). Before the derive removal they also derived Bevy traits on their own
types: 15 `Component` and 6 `Resource` derives. The derive resolved its paths through the crate's manifest,
so a crate that had only `opts-bevy` did not compile. On `integration` the five crates failed for this
reason (as reported; the research did no builds).

Rule 4 (`docs/src/architecture/crate-graph.md`, lines 562-565) and OPTS-095 require that Bevy is imported
only through `opts-bevy`. Two of the five crates still reach Bevy by another route:

- `opts-game-settings` depends on `opts-gui` (the theme types, `crates/opts-gui/src/theme/`);
- `opts-session-vehicles` depends on `opts-world-stats` (`CameraSetup` holds a Bevy `Transform`,
  `crates/opts-world-stats/src/lib.rs:63-64`).

Both edges stay open until stages 5 and 6.

## Current state (integration, checked 2026-11-29)

- `opts-terrain-core` exists and is Bevy-free (stage 1, commit `3305691d`).
- The derives are gone from the five crates: `grep -rE 'derive\((Component|Resource)' crates/<crate>/src`
  finds only comments that name the old derive (commit `97bdc7a2`, manual impls). Each of the five crates
  depends on `opts-bevy`, and none declares `bevy` or `bevy_ecs`.
- The manual impls are corrected by `b6e85bab` (on `integration`): the derive had also registered the
  `IsResource` marker and used sparse-set storage for resources. Without them, `app.insert_resource(T)`
  left `contains_resource::<T>()` false.
- `opts-bevy` depends on none of the five crates (`crates/opts-bevy/Cargo.toml`).
- Compile fixes on `integration`: `opts-game` (`a3e0646e`, branch `agent/opts-game-compile`), the
  `opts-world-load` field-normal call (`c6530467`, `border_normals.rs`), and the `height_service` test import
  (`17dd0caf`, which imports `opts_ground_height::ground_height::GroundIndex`; the crate root has no such
  re-export and none was added).
- Four crates declare `bevy` directly and are exempt from rule 4: `opts-bevy`, `opts-gui`, `opts-game`,
  `opts-game-state`. OPTS-127 covers the other 25.

## Stages

Each stage compiles, passes `cargo test --workspace --no-fail-fast`, and passes the structure and graph
checks on its own.

1. **`opts-terrain-core` (done, `3305691d`).** New Bevy-free crate (deps: `opts-core`, `glam`). It holds
   `TileTerrain`, `terrain_height`, `TerrainCut` and its core, the alignment and carve code,
   `GroundElevationQuery`, and `spline_stations` and `spline_pose`. `opts-bevy` re-exports the moved items
   at their old paths. The mesh builders stay in `opts-bevy`.
2. **Derives to manual impls in `opts-in-game-types`, `opts-rail-state`, `opts-session-vehicles`,
   `opts-game-settings` and `opts-ground-height` (done, `97bdc7a2`, corrected by `b6e85bab`).** The Bevy
   trait impls are written by hand through the facade paths. The types and logic are unchanged. No wrapper
   module exists in `opts-bevy`.
3. **Consumer paths (done with stage 2).** The `opts-game-state` aliases keep the old paths. No consumer
   file needed a rename.
4. **`opts-game-settings`: texture, tonemapping (open).** The derive part is done (stage 2). Open: move
   `TextureFiltering` into `opts-game-settings` (D-TEXTURE), with the sampler code staying in `opts-bevy`;
   the Bevy-free `Tonemap` stand-in in `look.rs` with the mapping in `opts-bevy` (D-TONEMAP, T-a).
5. **Theme (open, D-THEME a, extended scope).** `opts-game-settings` still has its `opts-gui` edge. The
   Bevy-free theme items move to the new crate `opts-theme-core` (deps: `chrono`, optional `serde`), and
   `opts-gui` re-exports them at the old paths. Done when `opts-game-settings` has no `opts-gui` edge, or
   the owner accepts the edge in writing.
6. **Camera (open, D-CAMERA a2).** `opts-session-vehicles` still has its `opts-world-stats` edge. `CameraSetup`
   moves to a new Bevy-free crate `opts-camera-setup` (deps: `glam`), re-exported by `opts-world-stats`;
   `opts-session-vehicles` depends on the new crate and drops its `opts-world-stats` edge. Done when
   `opts-session-vehicles` has no edge to `opts-world-stats`.
7. **Close (open).** Update the crate-graph rows of the five crates and of the new crates
   (`crate-graph.md`), the budgets, and `scripts/crate_graph.py --check`. Mark OPTS-084 stages done with
   the new paths. State in OPTS-063 that the five crates need no exemption. Update OPTS-095: its rule for the
   five crates is met by the facade rule. Run `scripts/structure_audit.py check`.

**Superseded: the wrapper stages of 2026-11-27.** The wrapper design put a module `opts_bevy::game_state::in_game`
(stage 2) and a `GroundIndex` wrapper (stage 3) in `opts-bevy`. The facade rule forbids both. Their branches
are not to be merged: `agent/iss-126-stage2` (`a34fabd1`) and `agent/iss-126-stage3` (`b1135e1a`). Neither
commit is on `integration`. The manual-impl stage (`97bdc7a2`) replaced them.

## Remaining work

- **One failing `opts-game` test.** The `opts-game` suite on `integration` reports 738 passed and 1 failing:
  a settings profile round-trip. The test name is not recorded here; it is to be recorded from the run and
  fixed before the close-out run. Reported from an owner run; not re-run in this docs-only close-out.
- **`opts-world-load`: flaky test.** `sync_tile_zones_gives_the_covered_spline_zone_to_the_registry`
  (`crates/opts-world-load/src/tile/zones_system_tests.rs:50`) is flaky. Its cause is not recorded here; it
  needs its own fix before the close-out run.
- **Stages 4 to 7 above** (open). These are the code stages that remove the `opts-gui` and `opts-world-stats`
  edges and close the crate graph.

## Decision record

Rows marked *Superseded* are kept for the record and are not in force. The research note of 2026-11-27
(`docs/dev/research/decouple-five-crates-2026-11-27.md`, on `agent/decouple-research` and `agent/decouple-plan`,
not on `integration`) was written for the wrapper design: its wrapper sections are superseded by the facade rule.

| Decision | Taken | Why | Status |
| :--- | :--- | :--- | :--- |
| D-FACADE: keep old names through facade aliases | Yes (2026-11-27) | Consumers keep their imports | Superseded: the wrapper design is replaced by the facade rule; the old-name aliases in `opts-game-state` stay |
| D-WRAP: wrapper stages 2 and 3 in `opts-bevy` (`a34fabd1`, `b1135e1a`) | Yes (2026-11-27) | Derives could not be removed without wrappers | Superseded: the orphan rule and the facade rule forbid wrappers of other crates' types in `opts-bevy`; the branches are not merged |
| D-MARKER: unit markers | Stay in `opts-bevy` as wrapper markers | Derives only in `opts-bevy` | Superseded: markers stay in `opts-in-game-types`, impl written by hand |
| D-ENTITY: entity IDs as data | `u64` bits (`Entity::to_bits`) | No `bevy_ecs` in the data crates | Open: the reason was the wrapper design; the facade rule allows `Entity` through `opts-bevy`. Re-decide at the entity fields (`opts-rail-state`, `opts-session-vehicles`) |
| D-TONEMAP: Bevy mapping location | `opts-bevy` (T-a) | Bevy stays in `opts-bevy` | In force; not started |
| D-TEXTURE: `TextureFiltering` | `opts-game-settings`, re-exported by `opts-bevy` | Zero consumer edits | In force; not started |
| D-THEME: theme crate and scope | New `opts-theme-core`, wider scope accepted | Accent colour and custom field are Bevy-bound | In force; not started |
| D-CAMERA: camera | a2: only `CameraSetup` moves to a new crate; `opts-world-stats` keeps Bevy | 9 consumer files, 6 edits, against 73 for a1 | In force; not started |
| D-RAIL: rule 4 list | Does not grow; shrinks over time (OPTS-127) | Owner decision, 2026-11-27 | In force |
| Facade rule (this file, top) | Yes (owner, binding) | Orphan rule and derive path resolution (above) | In force |

## Out of scope

- The rule 4 list and the 25 crates that declare `bevy` directly (OPTS-127).
- The OMSI and map work (OPTS-067 and the `omsi_world` split), except the coordination noted in stage 4.
- The `opts-debugger` epic (OPTS-096).
- Behaviour changes of any kind. Each stage is a move or a type change with the same logic.

## Done when

- None of the five crates declares `bevy` or `bevy_ecs`; each depends on `opts-bevy` for Bevy and nothing
  else of Bevy. Grep of `src/`, `tests/` and `Cargo.toml` finds no `bevy` or `bevy_ecs` token, except in
  comments that say so.
- No `#[derive(Component)]` or `#[derive(Resource)]` remains in the five crates (manual impls only).
- `opts-bevy` depends on none of the five crates, and the crate graph has no cycle.
- No wrapper of another crate's type exists in `opts-bevy`.
- The five crates have no edge to `opts-gui` or `opts-world-stats` (stages 5 and 6), or the owner has
  accepted each edge in writing.
- `opts-terrain-core` depends on no `opts-bevy` and no Bevy crate.
- Each new crate has a budget entry and a crate-graph row, and `scripts/crate_graph.py --check` passes.
- The `opts-game` test suite has no failing test (the settings profile round-trip is fixed).
- `cargo test --workspace --no-fail-fast` passes on `integration` after the last stage, and no consumer
  path changed.

## Decision brief (2026-12-31)

**Number of open questions: 4.** The epic's in-force decisions are listed in its decision table; the brief covers the ones that are open.

**Status check (grep, 2026-12-31).** The two edges that stages 5 and 6 remove are still present: `crates/opts-game-settings/Cargo.toml:17` (`opts-gui`) and `crates/opts-session-vehicles/Cargo.toml:19` (`opts-world-stats`). The new crates `opts-theme-core` and `opts-camera-setup` do not exist yet in `crates/`. So stages 4 to 7 are, as the ticket says, open.

### Q1. Entity IDs in data crates (D-ENTITY)

- **A. Keep `u64` bits (`Entity::to_bits`) in data fields.** Benefit: the data crates stay plain, and saved files hold no Bevy type. Cost: a conversion at each boundary. Risk: a bad conversion can point at the wrong entity.
- **B. Use `Entity` through the `opts-bevy` facade.** Benefit: the type is checked. Cost: the data crate carries a Bevy type. Risk: low, since the facade rule allows it.

**Recommendation: A for any field that is saved, and B for in-memory fields.** The ticket marks this "re-decide at the entity fields (`opts-rail-state`, `opts-session-vehicles`)". **If the owner defers:** the `u64` choice stays.

### Q2. Theme scope (D-THEME, extended scope accepted?)

The ticket says the extended scope is "in force". The new crate `opts-theme-core` would carry `chrono` and an optional `serde`, and `opts-gui` re-exports the items. **Recommendation: proceed as in force**, and check that no `serde` feature leaks to crates that do not need it. **If the owner defers:** `opts-game-settings` keeps its `opts-gui` edge, which the ticket's *Done when* allows only if the owner accepts it in writing.

### Q3. Camera (D-CAMERA a2)

Only `CameraSetup` moves to a new Bevy-free crate. **Recommendation: proceed as in force**; the ticket's own numbers (9 consumer files, 6 edits, against 73 for option a1) support it. **If the owner defers:** `opts-session-vehicles` keeps its `opts-world-stats` edge.

### Q4. The failing `opts-game` test and the flaky `opts-world-load` test

The ticket does not name the failing settings test, and gives no cause for the flaky one (`crates/opts-world-load/src/tile/zones_system_tests.rs:50`). These are not design decisions; they need a run. **Owner needs:** run `cargo test -p opts-game` and record the failing test name; run the zones test ten times to confirm flakiness. Neither run was done here (no build, per the brief).

**Note for the owner.** The ticket refers to "`integration`" as the current state. `CLAUDE.md` section 2 says `integration` is not a merge target and is an ancestor of `master`. Check which branch the close-out run should use.

**Owner needs:** confirm Q1 (A for saved fields, B in memory); confirm Q2 and Q3 as in force; the test run in Q4.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: Saved fields use `u64` bits; in-memory fields may use `Entity` through the facade; see [0098](../../../decisions/0098-owner-decisions-2027-01-02-crates-gates-and-process.md).
- **Q2.** Decision 2027-01-02: Go on with the extended theme scope; check that `serde` does not leak; see [0098](../../../decisions/0098-owner-decisions-2027-01-02-crates-gates-and-process.md).
- **Q3.** Decision 2027-01-02: Go on with a2: only `CameraSetup` moves; see [0098](../../../decisions/0098-owner-decisions-2027-01-02-crates-gates-and-process.md).
- **Q4.** Decision 2027-01-02: The failing test is named and the zones test is run ten times under the build lock; see [0098](../../../decisions/0098-owner-decisions-2027-01-02-crates-gates-and-process.md).

## Blocked (2027-01-02)

2027-01-02 swarm b06: blocked, stages 4 to 7 are open, and Done-when needs a full workspace test run and a named, fixed `opts-game` test, which cannot be run here. Checked: on `origin/master`, the five crates declare no `bevy` and hold no `derive(Component|Resource)`. Stages 4 to 7 are open: `opts-game-settings` still depends on `opts-gui`, `opts-session-vehicles` on `opts-world-stats`, and neither `opts-theme-core` nor `opts-camera-setup` exists. The Done-when items on the `opts-game` suite and `cargo test --workspace`, and the test runs of decision 0098 (Q4), need full builds that were not allowed in this pass.
