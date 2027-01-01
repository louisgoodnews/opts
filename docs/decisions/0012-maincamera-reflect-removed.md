# 0012: MainCamera keeps its Reflect removal

| Field | Value |
| :--- | :--- |
| **Status** | decided |
| **Date** | 2026-12-01 |
| **Decided by** | coordinator, on the research recommendation (option 1) |
| **Scope** | OPTS-127 stage 1 (commit 3a0de5ab), `crates/opts-main-camera/src/lib.rs` |

## Context
OPTS-127 replaced the derives of `MainCamera` with manual impls. The `Reflect` derive and `#[reflect(Component)]` went with them. The owner was asked to sign off on the removal.

## Options
1. Keep removed. No code registers or reads `MainCamera` by reflection, and the runtime behaviour is unchanged. Chosen.
2. Restore through `opts_bevy_core::bevy::reflect` as a hand-written impl. Needs a hand-written `Reflect` impl and maintenance; adding a `bevy` dependency to `opts-main-camera` breaks the OPTS-127 rule.
3. Restore with a test that registers the type. Same manual cost, guards a feature nobody uses.

## Decision
Option 1. The removal stands.

## Consequences
A future scene save, inspector or Bevy Remote Protocol feature will not see `MainCamera` by type path until option 2 is done. Revisit when such a feature is planned.
