# ISS-127: Epic: direct Bevy dependencies outside the exempt crates (rule 4)

| Field | Value |
| :--- | :--- |
| **Issue** | ISS-127 (follow-up of ISS-126; owner decisions of 2026-11-27 and the facade decisions recorded below). ISS-126 is not changed by this issue |
| **Severity** | major (architecture: 25 crates declare `bevy` directly against rule 4 of the crate graph) |
| **Milestone** | none yet; to be assigned by the owner |
| **Status** | open; not started. Docs-only record of the decisions and the current list (2026-11-30). No code stage has run |

## Owner decisions (binding)

1. **The rule 4 list does not grow.** It shrinks over time. No crate may be added to the list of crates
   that declare `bevy` directly.
2. **Direction: the facade rule.** `opts-bevy` is the single Bevy facade. Every other crate imports Bevy only
   through `opts-bevy`. `opts-bevy` depends on no crate that depends on it. Wrappers of another crate's types
   inside `opts-bevy` are not allowed (the same rule as ISS-126).
3. **Manual trait impls, not derives.** A crate whose `Component` or `Resource` types need the derive writes
   the trait impls by hand through `opts_bevy::bevy::ecs` (`component::{Component, StorageType, Mutable}`,
   `resource::{Resource, IsResource}`). A resource impl must register the `IsResource` marker (required
   component) and use sparse-set storage, as `#[derive(Resource)]` does. Without them `contains_resource::<T>()`
   is false. The regression fix `b6e85bab` (ISS-126) is the reference for this pattern.
4. **Follow-up epic.** This work is ISS-127. ISS-126 keeps its own scope and stages.

## Current list (integration `6f604f6e`, checked 2026-11-30)

Method: `[dependencies]` and `[dev-dependencies]` of every `crates/*/Cargo.toml` with a `bevy` line
(`^bevy([. =]|$)`). No crate declares `bevy` in `[dev-dependencies]`, `[build-dependencies]` or as a
`[dependencies.bevy]` table.

- **29 crates declare `bevy` directly** (all in `[dependencies]`).
- **4 exempt** (rule 4 and its amendment): `opts-bevy`, `opts-gui`, `opts-game`, `opts-game-state`.
- **25 not exempt** (this epic): 13 in layer 2, 12 in layer 3.

The ISS-126 count (25 for ISS-127, 4 exempt) is confirmed.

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

**Owner question (open, blocks stage 1):** choose one.
- (a) Split the Bevy re-export and the leaf list out of `opts-bevy` into a lower facade crate (for example
  `opts-bevy-core`) that depends on no crate with Bevy types; `opts-bevy` re-exports it and depends on the
  leaves. The leaves import the lower facade. This keeps decision 2 and the rule-4 list.
- (b) The leaves keep a direct `bevy` declaration until the facade is split. This grows nothing, but it
  leaves the leaves on the list longer.

## Stages

Each stage is a manual-impl or move change with the same logic. Each stage compiles, passes
`cargo test --workspace --no-fail-fast`, and passes `scripts/crate_graph.py --check`. Build commands go
through the sequential lock (`cargo-seq.sh`).

0. **Decide the facade cycle (owner question above).** Record the answer here. No code before it.
1. **Leaves: the `opts-bevy-*` crates and two more crates with no internal dependencies.** The five crates
   `opts-bevy-bus-stops`, `opts-bevy-ground`, `opts-bevy-instancing`, `opts-bevy-moon-material` and
   `opts-bevy-texture-sentinel`, plus `opts-main-camera` and `opts-scene-trace` (no internal dependencies). All seven are dependencies of `opts-bevy`,
   so their import route is set by the answer to the cycle question.
   Their import route follows the answer to the cycle question.
2. **Layer 2, the rest (6 crates):** `opts-audio`, `opts-consist-plan`, `opts-light-quality`,
   `opts-spatial-zones`, `opts-vehicle-script-texture`, `opts-world-stats`.
3. **Layer 3 (12 crates):** `opts-app-args`, `opts-attachments`, `opts-benchmark`,
   `opts-catalogue-service`, `opts-exhaust`, `opts-new-game-types`, `opts-notification`,
   `opts-pause-report`, `opts-shell-calendar`, `opts-shell-dialog`, `opts-shell-nav`, `opts-world-load`.
4. **Rule text, last.** Only when a crate of the exempt list (`opts-gui`, `opts-game`, `opts-game-state`)
   no longer declares `bevy`, remove it from rule 4 in `docs/src/architecture/crate-graph.md`. The list is
   never extended.

## Done when

- `grep -l '^bevy\b' crates/*/Cargo.toml` lists exactly the exempt crates of rule 4 (`opts-bevy`, `opts-gui`,
  `opts-game`, `opts-game-state`) and no other crate. Count: 29 now, 4 at the end of stage 3.
- No `derive(Component)` or `derive(Resource)` remains in a crate that was converted. Resource impls
  register `IsResource` and use sparse-set storage.
- `opts-bevy` depends on no crate that depends on it (check with `cargo metadata`, the cycle rule).
- No wrapper of another crate's type exists in `opts-bevy`.
- The rule 4 text (`crate-graph.md`) names the list the grep gives, and says the list does not grow.
- `python3 scripts/crate_graph.py --check` passes.
