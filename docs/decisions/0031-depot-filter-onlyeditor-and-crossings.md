# 0031: The depot-place filter drops editor-only dummies and crossing objects

| Field | Value |
| :--- | :--- |
| **Status** | decided |
| **Date** | 2026-12-02 |
| **Decided by** | coordinator, on the research recommendation (option A) |
| **Scope** | depot places from `[depot]` objects (decisions 0013, 0023); `crates/opts-world-load/src/tile/object.rs` |

## Context
Decision 0023 keeps the depot wash unwired until the `[depot]` flag is filtered. The corpus check found 71 flagged files; the sample had placeholders and crossings among the depot-like objects.

## Options
A. Drop objects whose `.sco` has `[onlyeditor]` (11 placements, all dummies), and drop objects whose `.sco` has `[path]` and whose path or `[groups]` matches `kreuz` or `crossing` (8 placements). The corpus result: 52 kept, 19 dropped. Chosen.
B. Use `[path]` alone. Rejected: it would drop Spandau Bus Depot, a real depot.
C. Use `[script] Betriebshof.osc`. Rejected: only two files, too narrow.
D. Use proximity to tile splines. Rejected: cannot separate depots from crossings.

## Decision
Option A. The filter is applied where the depot marker is spawned. Tests: an `[onlyeditor]` depot is not a place; a crossing depot is not a place; a plain `[depot]` mesh is. A corpus test is skipped when OMSI is absent.

## Consequences
The name rule is a heuristic: a crossing without those words in its path or group would be kept (false positive). Wiring the wash and tanking into play remains a separate step after an in-game check at a real depot (decision 0023).

## Notes

### 2026-12-02: implementation (M-0158, `agent/depot-filter`, commit `ad1659ae`)

- The test is `SceneryObject::is_depot_place` (`crates/opts-omsi-scenery/src/formats/scenery/sco/depot.rs`). `crates/opts-world-load/src/tile/object.rs` spawns the depot marker only for objects that pass it. The editor-only branch and the wash and tank wiring are unchanged.
- Unit tests (`sco/depot/tests.rs`, 8 tests): an `[onlyeditor]` depot is not a place; a `[path]` depot with a `Kreuzungen` group is not; a `[path]` depot whose file path is under `Kreuzungen` or `crossing` is not; a plain `[depot]` mesh is; a Spandau-like `[path]` depot (`Zane/Omnibushof_S.sco`) is; an `[onlyeditor]` after a mesh is not; a crossing word in a sub-group alone does not make a crossing. Red before the change: the calls did not compile (E0599, `is_depot_place` not found). Green after: 8 of 8.
- Corpus test (`crates/opts-omsi/tests/depot_place_corpus.rs`, skipped without the install): 71 `.sco` files in `Sceneryobjects` carry `[depot]`; they are placed 71 times on 41 distinct files; 52 placements are kept and 19 are dropped (11 `[onlyeditor]`, 8 crossings). The counts match the Consequences of this decision.
- Reading of the groups clause. The text says "its path or `[groups]`". Matching any group gives 9 crossings, 51 kept and 20 dropped, because `Spryndorf Betriebshof.sco` (a depot) has the sub-group `Crossings` under `Tarik`. The count above needs the top `[groups]` category only, which is what the code does. The coordinator should confirm this reading.
- The `[onlyeditor]` test covers the whole file, not only the object before the first mesh. A test that looked only before the first mesh kept 11 dummies (62 kept, 9 dropped).
- Known false negatives: the name rule also drops real depots filed under a crossing name, for example `X10 Kreuzungen\Betriebshof Stahnsdorf.sco`, `ADDON_Rheinhausen\Zane_Crossings\Depot_Rheinstrasse.sco` and `3D-Kreuzungen\Kreuz_Betriebshof.sco`. Wash and tank stay unwired (decision 0023) until the in-game check.
- Gate: `cargo test --workspace --all-features --no-fail-fast`: 3601 passed, 1 failed. The failure is `settings_screen::tests::content::facts::the_content_page_builds_within_a_frame_and_fills_in_when_the_facts_arrive` in opts-game, a wall-clock assertion (under 1500 ms) that failed under machine load; it passes on a rerun (3.1 s). `structure_audit check`, `crate_graph --check` and `roadmap_audit --check` exit 0.
