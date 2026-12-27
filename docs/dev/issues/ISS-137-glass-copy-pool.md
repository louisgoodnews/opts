# ISS-137: Pool the glass copies per base material

| Field | Value |
| :--- | :--- |
| **Issue** | ISS-137 (Epic 1 of [M-0176](../../src/roadmap/phase-12/M-0176.md)) |
| **Severity** | minor (visual; AO on only) |
| **Milestone** | [M-0176](../../src/roadmap/phase-12/M-0176.md) |
| **Status** | done: `2f8a66cf` pools the glass copies per base material, both stories ticked; the [research note](../research/iss137-2026-12-24.md) says it misses on new base ids when `OPTS_INSTANCING` is off and the loader path has no test. |

## Goal

Each glass part currently adds a new copy to the glass store (`glass_copy_of` has no cache), so respawns and tile reloads accumulate assets.

## Story 1.1: the pool

- [x] Add a pool (`GlassCopyPool`, `crates/opts-bevy/src/glass/ext.rs`) keyed by the base material id, held in the session cache (`ContentCache.glass_copies`). Done: unit tests `the_pool_makes_one_copy_per_base_and_reuses_it` and `a_failed_make_pools_nothing` pass.
- [x] Keep the registry link (`register_extension`) on the first copy only. Done: the link is made inside the pool's `make` closure; the 17 glass tests pass.

## Done when

- All stories above are checked, and the gates pass.

## Research (2026-12-24)

[Research note](../research/iss137-2026-12-24.md)

The pool exists and is per load job; it reuses copies within a job when the parts cache returns the same handles, but misses on new base ids when `OPTS_INSTANCING` is off, and no test covers the loader path.
