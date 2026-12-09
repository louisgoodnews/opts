# M-0046 Phase A: inventory of the world-loader boundary

| Metadata | Value |
| :--- | :--- |
| **Milestone** | [M-0046](../src/roadmap/phase-4/M-0046.md) World Loader, Phase A (Plan) |
| **Issue** | [ISS-069](issues/ISS-069-world-loader-home-in-opts-bevy.md) (the target crate is an open owner decision) |
| **Status** | Documents only, 2026-12-09. No code changed. Written from the tree at `master` `273dd415`. |
| **Relates to** | [ISS-064](issues/ISS-064-epic-split-opts-game.md), [editor implementation strategy](../src/editor/implementation-strategy.md) §4 (Sprint 1, item 4) |

Phase A asks for two things: the interface between `WorldLoadJob` (game session: map choice, entry
point, vehicle) and the loader (tiles, caches, decode pool), and the list of `opts-game` types that
still have to move. The list below is based on the current code, not on the M-0046 text, which
predates the ISS-064 split.

## 1. Where the code stands

The M-0046 text asks to move the loader from `opts-game/src/in_game/omsi_world/` into `opts-bevy`.
The loader was moved elsewhere first:

| Piece | Home now | Evidence |
| :--- | :--- | :--- |
| `WorldLoadJob` and the closure it reaches (tiles, terrain, splines, scenery, sky, text textures, job, reload, traffic, pedestrians, rail, vehicle segments) | crate `opts-world-load` (about 4,060 lines of Rust, 38 `mod` or `pub mod` lines in `lib.rs`) | `crates/opts-world-load/src/lib.rs:1-8`; `crates/opts-world-load/Cargo.toml` |
| Traffic, pedestrians, articulated-segment spawning | `opts-world-load` (`traffic.rs`, `pedestrians.rs`, `vehicle.rs`) | ISS-069, Evidence |
| Repaint discovery | `opts-repaints` (a dependency of `opts-world-load`) | `crates/opts-world-load/Cargo.toml` line 34 |
| Consumers that only read the job | still `opts-game`: `omsi_world/ground_follow`, `omsi_world/overlay`, `omsi_world/overlay_info`, `omsi_world/spatial_zone_overlay` | `crates/opts-game/src/in_game/omsi_world/mod.rs` |

So M-0046's "move into `opts-bevy`" is not what happened. ISS-069 records that the owner has to
choose between two targets: `opts-world-load` as the final home, or a further move into `opts-bevy`.
This inventory does not choose.

## 2. Interface between the job and the loader

The job is `WorldLoadJob` in `crates/opts-world-load/src/load_job.rs:72`. Its fields group as follows.

| Group | Fields (visibility) | Types it reaches |
| :--- | :--- | :--- |
| Tile queue and build state | `queue` (`pub(super)`), `building` (`pub(super)`) | tile grid coordinates, `tile_build::TileBuild` |
| Streaming | `stream_budget`, `stream_mode`, `stream_status` (`pub`), `stream_focus` (`pub(super)`) | `opts_stream_budget::policy` |
| Spline and ground caches | `sli_cache`, `spline_index`, `tile_ground`, `tile_splines`, `tile_aligned` (`pub(super)`) | `SplineRecord`, `opts_attachments::SplineIndex`, `GroundIndex`, `MapSplineInstanceRecord` |

The loader is entered through systems and free functions, not through methods on the job. The
`opts-game` side re-exports them under their old paths in `crates/opts-game/src/in_game/omsi_world/mod.rs`
(the `pub use` block at lines 28–49 and the `pub(crate) use` blocks at lines 25–26 and 51–53). About
100 names cross this boundary: systems such as `stream_world_tiles`, `advance_tile_loading`,
`load_next_tile` and `begin_world_load`, and types such as `LoadAssets` (`load_job.rs:28`),
`SessionRequest`, `TileRoot`, `TrafficState` and `WorldStats`.

Interface rules that Phase B must keep:

1. `opts-world-load` never depends on `opts-game`. The consumers import from it, not the other way round.
2. A type that a consumer names (`PositionReadout`, `WorldPos`, `WorldStats`, `ScheduledTraffic`,
   `TrafficState`) stays `pub` in the loader and keeps its old path through the re-export.
3. The control and hot-reload hooks reach the job through the re-exported names (for example
   `ReloadPlan`, `TileUnload`). A move of the names changes those call sites in the same change.

## 3. Types in `opts-game` that still belong to the loader boundary

These are the `opts-game` items that Phase B would still have to look at. None of them needs to
move into the loader, because they only read loader state.

| Module | Public items | Uses from the loader and other crates |
| :--- | :--- | :--- |
| `omsi_world/ground_follow.rs`, `ground_follow/` | `follow_ground`, `sample_consist_ground` | `opts_sim::vehicle::ground` (`GroundSample`, `TILT_RATE`), `opts_core::formats::map::TileGrid` |
| `omsi_world/overlay.rs`, `overlay/` | `spawn_debug_overlay`, `update_debug_overlay`, `DebugOverlayText`, `DebugWheelVars`, `WheelVarsText`, `track_position`, `log_final_position`, toggles | `PositionReadout`, `WorldPos`, `WorldStats`, `opts_bevy::VehicleController`, `opts_bevy::set_position_tag` |
| `omsi_world/overlay_info.rs` | `DeveloperDetail`, `PanelFacts` | `TrafficState`, `ScheduledTraffic`, `opts_traffic::{LaneKind, LaneRules}` |
| `omsi_world/spatial_zone_overlay.rs` | `pub(crate)` only | `opts_bevy::spatial_zones::overlay` (`draw_zone_overlay`, `ZoneOverlay`) |

Other `opts-game` code reaches the loader through the same re-exports: 95 files under `crates/opts-game/src`
name `omsi_world`. A rename or move of a re-exported name therefore touches many files; the
re-export block is the one place to change.

## 4. The `opts-bevy` → `opts-gui` edge

Phase B asks to drop `opts-gui` from `opts-bevy` (`crates/opts-bevy/Cargo.toml:24`). Seven files
under `crates/opts-bevy/src` import `opts_gui`:

* the reporting module: `reporting/mod.rs`, `reporting/modal.rs`, `reporting/capture.rs`;
* the control handlers: `control/handlers/ui.rs`, `control/handlers/ui_ext.rs`,
  `control/handlers/ui_ext/scroll/reveal.rs`;
* `vehicle_sim/input.rs`.

The reporting modal is the item M-0046 names for a move to `opts-game` or an `opts-reporting-ui`
module. It is not moved. `opts-world-load` also lists `opts-gui` with the `serde` feature
(`crates/opts-world-load/Cargo.toml:26`), so the loader is itself a `opts-gui` user, which the M-0046
text does not mention.

## 5. Phase B and C status

| Item | State |
| :--- | :--- |
| Move `ground`, `tile_ground`, `tile`, `trees`, `job` | Moved to `opts-world-load` (under ISS-064) |
| Move traffic, pedestrians, segment spawning, repaint discovery | Moved (see §1) |
| Move the reporting modal; drop `opts-gui` from `opts-bevy` | Open (§4) |
| Phase C: headless test on a synthetic map through the plugin | Open; not part of this inventory |

## 6. Open decisions (owner)

1. The target crate for the loader: `opts-world-load` (then M-0046's target text changes) or a
   move into `opts-bevy` (ISS-069, item 1). Blocks the wording of Phase B.
2. Where the reporting modal goes (`opts-game` or a new `opts-reporting-ui` crate). Needed before
   `opts-bevy` can drop `opts-gui`.

Until item 1 is decided, the editor's slice S1 (native tile loop) does not depend on this move: it
rebuilds whole tiles through the loader as it is (strategy §2, "the first slice rebuilds whole tiles").
