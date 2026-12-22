# M-0158 depot binding plan (2026-12-22)

Status: plan only. No code changed. Branch `agent/m0158-binding-plan`, base `23ee0091`.
Scope: the gameplay caller of the depot model in `opts-sim` (M-0158), the `veh_wash` binding,
and the owner decisions that block acceptance. Evidence: the M-0158 milestone
(`docs/src/roadmap/phase-16/M-0158.md`), decisions 0013 and 0023, and the code read on this date.

## Where things stand

- `opts-sim` has the depot model: `at_depot_place`, `DepotContext::at_places`, `DepotContext::check`,
  `wash` and `Tanking` (`crates/opts-sim/src/vehicle/depot.rs`). Its unit tests are in
  `crates/opts-sim/src/vehicle/depot/tests.rs`.
- The marker is spawned for `[depot]` objects (`crates/opts-world-load/src/tile/object.rs:96-103`),
  and `ground_positions` turns marker transforms into ground positions
  (`crates/opts-bevy-bus-stops/src/depot.rs:17-22`).
- Nothing outside `opts-sim` calls `DepotContext::at_places` or `depot::wash`. The only other
  mention is the doc line in `crates/opts-bevy-bus-stops/src/depot.rs:4`.
- No crate binds `veh_wash`, and no action named `wash` or `tank` exists in the action catalog
  (`crates/opts-bevy/src/action_keys/catalog.rs`). The only action in that area is `refuel` on F12
  (line 69), which calls `sim.refuel()` and is not depot-gated. The spec says F12 stays as the
  quick key.
- Decision 0023 keeps the depot places unwired until a filter exists. The corpus sample found
  placeholder dummies and a crossing among the `[depot]` objects (decision 0013, Notes).

## 1. Call chain from a bus system to `DepotContext::at_places`

A wash or tank needs four inputs: the depot places, the bus position, the bus speed, and the
clock. The chain below is the one a host system must follow. It is not implemented yet.

| Step | Function or value | File and line | Note |
| :--- | :--- | :--- | :--- |
| a | Query of the depot markers: `Query<&Transform, With<DepotPlaceMarker>>` | marker type `crates/opts-bevy-bus-stops/src/depot.rs:10`; spawned in `crates/opts-world-load/src/tile/object.rs:97` | Bevy query, no new type needed |
| b | `ground_positions(transforms)` gives `Vec<Vec2>` of (x, z) | `crates/opts-bevy-bus-stops/src/depot.rs:17-22` | Reached as `opts_bevy::bus_stops::depot::ground_positions` (re-export at `crates/opts-bevy/src/lib.rs:33`) |
| c | Bus position: `controller.sim.chassis.position` (`Vec2`) of the `VehicleController` on `PlayerVehicle` | `crates/opts-sim/src/vehicle/chassis.rs:13` | The chassis uses (X, Y) with Y north; the markers use (x, z). **Check the frame** (see Risks) |
| d | Bus speed: `controller.sim.chassis.forward_speed_m_s()` | `crates/opts-sim/src/vehicle/chassis.rs:73` | The sign is ignored by the model |
| e | `DepotContext::at_places(&places, at, speed_m_s)` | `crates/opts-sim/src/vehicle/depot.rs:55-60` (uses `at_depot_place`, lines 26-30, radius 12 m) | The first call site outside tests |
| f | `wash(&mut sim.surface, clock_seconds, ctx)` | `crates/opts-sim/src/vehicle/depot.rs:81-85` (checks at `:66-74`, then `VehicleSurface::wash` at `crates/opts-sim/src/vehicle/surface.rs:22-25`) | Clock from `SceneryClock::seconds_of_day` (`crates/opts-bevy/src/scenery_runtime/clock.rs:15`, field of the resource) |
| g | Tanking: `Tanking::start(&sim.fuel, ctx)` then `Tanking::step` each fixed step | `crates/opts-sim/src/vehicle/depot.rs:99-116` | `sim.fuel` is `Option<FuelState>` (`crates/opts-sim/src/vehicle/simulation.rs:105`); no model means no tanking |
| h | Script side: `ScriptEngine::trigger("veh_wash")` on the player's engine | `crates/opts-sim/src/script/run.rs:39` | Only when step f succeeds |

Chain for a wash, in one line: `DepotPlaceMarker` transforms → `ground_positions` → chassis position
and speed → `DepotContext::at_places` → `depot::wash(&mut sim.surface, seconds_of_day, ctx)` → `trigger("veh_wash")`.

## 2. How `veh_wash` should be bound

Two names are in play. Keep them apart:

- **Script-facing name: `veh_wash`.** This is the trigger the scripts already name (the stock
  `dirt.osc` handles it; `docs/src/formats/text/vehicles/script-sets.md:70`). The host raises it
  with `ScriptEngine::trigger` (step h). It is not a key name.
- **Player-facing action: `wash`.** This is an entry in the action catalog, the same way `refuel`
  is one (`catalog.rs:69`). It has no default chord yet (see decision 4 below).

Where the code lives, following the existing pattern:

1. **Host system in `opts-bevy`**: a new file `crates/opts-bevy/src/vehicle_script/depot.rs`, next
   to `breakdown.rs`. It holds `depot_service_system` (the fixed-step counterpart of
   `electrics_breakdown_system`, `breakdown.rs:57-87`) and a pure helper that runs steps e–h for one
   vehicle. Register it in `VehicleScriptPlugin::build` (`crates/opts-bevy/src/vehicle_script.rs`
   around line 137+). Add `mod depot; pub use depot::*;` as `breakdown` is done (lines 17-20).
   The `VehicleScripts` component already has the engine (`engine: Mutex<ScriptEngine>`).
2. **Action and key in `opts-game`**: an action `wash` in `catalog.rs` (group `drive`), read through
   `ActionKeys::just_pressed("wash")`. The pressed-key handler calls the pure helper from step 1
   for the player's vehicle.
3. **Control protocol in `opts-game`**: `crates/opts-game/src/control_depot.rs`, mirroring
   `control_breakdown.rs` and `control_fuel.rs`. It registers `vehicle.wash` in
   `crates/opts-game/src/control.rs` next to `control_fuel::register` (line 68). It answers
   `refused` with the `DepotRefusal` name, so tests and tools can drive the wash without a key.

Keep the `[depot]` filter out of the binding. The binding reads `DepotPlaceMarker` only, so when
the filter from decision 0023 lands, it goes into the marker spawn (`object.rs:96`), not into the
system. That keeps the binding small and the filter testable on its own.

## 3. The test that fails before the binding and passes after

Name: `vehicle_script::depot::tests::a_wash_at_a_placed_depot_clears_dirt_and_raises_veh_wash`
(in `crates/opts-bevy/src/vehicle_script/depot/tests.rs`).

Setup: a player vehicle with `VehicleSurface { dirt: 0.8, .. }` at a chassis position 3 m from a
`DepotPlaceMarker` transform, speed 0; a clock at second 100; a script engine whose `veh_wash`
handler is a recorder (or the stock `dirt.osc` in a fixture).

Action: send the `wash` action (or call the pure helper) once.

Assertions:
- `surface.dirt == 0.0` and `surface.wiped_at == Some(100.0)`. Before the binding the dirt is still
  `0.8`: that assertion fails on the parent commit, with the text in the commit body.
- the engine reports `veh_wash` as raised (the recorder sees one event).

Second test, same file (a red-then-green pair for the refusal path):
`a_wash_away_from_every_depot_place_raises_nothing`: dirt stays 0.8 and `veh_wash` is not raised.

The control test `vehicle.wash` in `crates/opts-game/tests/control_protocol/drive/` checks the
same two outcomes through the protocol, with `refused: true` for a bus away from a depot.

Per CLAUDE.md section 4, the red test must be recorded against the parent commit of the fix.

## 4. Owner decision: station tanking

Acceptance 2 says "tanking at a station takes the modelled time". The model and the places only
cover depots:

- The formats give no place for a depot or a station (decision 0013). The `[depot]` objects are
  the only source, and they are not clean (decision 0023).
- Nothing in OPTS identifies a station as a tanking place. The bus stop code reads stops, not
  fuel stations, and the spec does not name a station place source.
- The model (`Tanking::start`) takes a depot context only. Adding a station needs a second place
  type, a second decision on which objects count, and its own in-game check.

Options:
- **A.** Keep station tanking in scope. Needs a station place source decision, a new marker, and a
  corpus check like decision 0013. More than one milestone's work.
- **B.** Narrow acceptance 2 to depots and move station tanking to a follow-up milestone.

**Recommendation: B.** The depot path is the one with a place source, and the open checks (the
filter and the in-game check) already fill this milestone. Narrow acceptance 2 to "tanking at a
depot takes the modelled time" and the scope line 2 the same way. Open a follow-up milestone for
station tanking with its own place-source research. This needs the owner's yes, since it changes
the acceptance wording.

## 5. Dated in-game check that remains

Acceptance 3 is still open. Record it in M-0158 Notes when it is run:

- Date (YYYY-MM-DD), map, the `DepotPlaceMarker` `id_code`, and the `.sco` name of the object.
- Steps: stop the bus on the object's place (inside 12 m), press `wash` and confirm the dirt goes
  to 0; drive off and press `wash` again and confirm the refusal; then F12 tanking and confirm the
  wait.
- Pick the object only after the filter from decision 0023 is decided. A placeholder or crossing
  must not be used for the check.
- The run needs the rustrim locks (CLAUDE.md section 4) and a game run, so it is run by a person
  with the game installed, not by this plan.

## Risks and checks before the binding merges

- **Frame of the marker.** `ground_positions` reads `Transform.translation` (x, z). The chassis
  position is (X east, Y north). Confirm with the coordinate helpers in `crates/opts-bevy/src/coords`
  that the two match, or convert in step c. Add a test for it.
- **World versus local transform.** The marker is spawned as a child of the tile
  (`object.rs:96-103`). If the transform is local, `ground_positions` gives the wrong place. Confirm
  it is world-space before the wash is tied to it.
- **`veh_wash` meaning.** The raise rule and parameters are unverified (events.md section 7). The
  host-side clear of dirt and the script's own `Dirt_Wiped` rule might count the wash twice. Run
  the stock script once in the test to see both.
- **Filter.** Decision 0023 holds the binding until the placeholder and crossing objects are
  excluded or checked in game.

## Bookkeeping (not done here)

M-0158's Status line, BOARD and the phase page still say "no gameplay caller". They change when
the binding branch starts (CLAUDE.md section 6), not in this plan commit.
