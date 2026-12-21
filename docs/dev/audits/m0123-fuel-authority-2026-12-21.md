# M-0123 fuel authority audit and owner decisions (2026-12-21)

| Metadata | Value |
| :--- | :--- |
| **Milestone** | [M-0123](../../src/roadmap/phase-12/M-0123.md) Fuel and Battery State |
| **Base** | `f8c64959` (master) |
| **Basis** | The game's start-procedure families in `crates/opts-bevy/src/vehicle_setup/recipes.rs`; the host feed in `crates/opts-bevy/src/vehicle_script/inputs.rs`; the fuel model in `crates/opts-sim/src/vehicle/fuel.rs` and `crates/opts-game/src/vehicle_fuel_settings.rs`; the earlier text-script read in [m0123-decisions.md](../research/m0123-decisions.md) (2026-11-24). |
| **Method** | This pass did not re-read the OMSI scripts. Script facts are taken from the 2026-11-24 research note and marked by it; a family not covered there is marked ❓. Descriptions are in our own words ([ADR-0002](../../src/adr/0002-clean-room-policy.md)). |
| **Status** | Audit and decisions only. No code or board change. |

## 1. The host feed

`host_inputs` sets `tank_percent` to the model's level times 100, or 100 for a vehicle without a model (`crates/opts-bevy/src/vehicle_script/inputs.rs:85`). The value reaches a script only when that script does not write the variable itself (the `shared` row in `crates/opts-sim/src/script/inputs/table/motion.rs`). Two consequences:

- For a family whose engine script writes `tank_percent`, the host value is never read.
- The stock fraction is 0 to 1, while the host sends 0 to 100. The one stock reader found (the Citaro cockpit) treats the value as a fraction. The feed scale is therefore wrong for any reader whose vehicle has no writer.

## 2. Model applied to every vehicle

`sync_fuel_mode` gives every session vehicle a diesel model of capacity 250 at the start share (default 0.6, or the `vehicle.fuel` setting). It never sets an electric kind from vehicle data. The model drains with the throttle and cuts drive torque at empty. Refuel (F12, or `vehicle.fuel` with `refuel`) is refused at or above 0.5 m/s.

## 3. Audit table

Families are the nine start procedures in `recipes.rs`, plus the stock engine families and electric families named in the research note. A family appears once. "Reads" means a script reads `tank_percent`; "writes" means it sets the variable each frame.

| # | Family (source of name) | Script reads `tank_percent`? | Script writes `tank_percent`? | Own fuel store | What the current model does |
| :-- | :--- | :--- | :--- | :--- | :--- |
| 1 | Citybus 530 (`recipes.rs`, stepped ignition key) | ❓ not checked | ❓ not checked | ❓ | Diesel model, host torque cut; the host value reaches the scripts if they do not write it. |
| 2 | BRT C2 (`recipes.rs`, inserted ignition key) | ❓ not checked | ❓ not checked | ❓ | As row 1. |
| 3 | Luzern VBL Citybus (`recipes.rs`, `cp_keymode`) | ❓ not checked | ❓ not checked | ❓ | As row 1. |
| 4 | Valiant 7000 family (`recipes.rs`, battery-button key) | ❓ not checked | ❓ not checked | ❓ | As row 1. |
| 5 | Citybus S31x (`recipes.rs`, four-step key) | ❓ not checked | ❓ not checked | ❓ | As row 1. |
| 6 | Studio Polygon Lite (`recipes.rs`, master switch) | ❓ not checked | ❓ not checked | ❓ | As row 1. |
| 7 | MB C2 family (`recipes.rs`, key turned by mouse) | ❓ not checked | ❓ not checked | ❓ | As row 1. |
| 8 | MB O530 G BlueTEC Hybrid (`recipes.rs`, serial hybrid) | ❓ not checked | ❓ not checked | ❓ | As row 1; the diesel generator starts itself, so a torque cut is not the only stop. |
| 9 | MAN NL / NG272 (`recipes.rs` fallback; research: `MAN_NL_NG`) | ❓ no reader found | Yes: the engine script, once per frame, from its content over a 250 capacity literal (`engine.osc:274`, `engine_GN.osc:275`) | Yes: content falls with the engine's rate; stops at empty through `engine_failure_general` (`engine.osc:143-144`) | Host value overwritten by the script, so the model does not reach the scripts. The model still cuts torque: a second cut on top of the script's. |
| 10 | MAN SD200 (`recipes.rs` fallback; research: `MAN_SD200`) | ❓ no reader found | Yes (`engine.osc:273`, `engine_X10_AI.osc:117`, capacity 250) | Yes; stop at empty (`engine.osc:141-142`) | As row 9. |
| 11 | EMT Citaro (not named in `recipes.rs`; falls to the fallback unless another procedure matches, ❓) | Yes: cockpit fuel bar and low-fuel flag (`vdv_cockpit.osc:3294`, `:3719`; solo variant `:3285`, `:3705`) | Yes (`engine.osc:312`, capacity 265) | Yes; a refill by the `veh_tank` trigger (`:43-44`) | As row 9. This is the only family where a script reads the value; it reads the script's own number, which the host value overwrites. |
| 12 | Urbino II (not named in `recipes.rs`; ❓ which procedure) | ❓ not checked | Yes (`Urbino_II_Engi.osc:262`, capacity 250) | Yes; stop at empty (`Urbino_II_Engi.osc:185-186`) | As row 9. |
| 13 | Bollore Bluebus (electric; no start recipe) | ❓ not checked | ❓ not checked | Yes, a state of charge `elec_battery_load` (0 to 1), falling with bus-bar current over `elec_battery_Q_curr` (`elec.osc:149`, `:154`) | Diesel model; the electric charge is not read. |
| 14 | Heuliez X37 Vol2 (electric; one file uses the same variable as row 13) | ❓ not checked | ❓ not checked | Yes, as row 13 (`Elec.osc`) | As row 13. |
| 15 | HH EBus2019 and HH20 EBus2021 (electric; `electric_battery`) | ❓ not checked | ❓ not checked | Yes, absolute units over `electric_battery_capacity` = 250 (`19_engine.osc:367`) | As row 13. |
| 16 | HC EBus2019 and HH20 EBus2019 (electric) | ❓ scripts not located | ❓ | ❓ | As row 13. |

**Counts.** 16 rows: the nine start procedures in `recipes.rs` (rows 1 to 9; the fallback procedure is row 9, and row 10 also falls to it), the stock engine families (rows 9 to 12) and the electric groups (rows 13 to 16). Rows 1 to 8 and 13 to 16 are not checked for `tank_percent` in the 2026-11-24 note and need a corpus read before any owner decision depends on them. Confirmed: four writers (rows 9 to 12) and one reader (row 11). Electric vehicles get the diesel model today, so no electric charge reaches the model.

**Unit.** The content unit is ❓ (probably litres). Who raises `veh_tank` is ❓ (the script or the host); no non-script file of the four writers raises it.

## 4. Owner decisions

**Decision 1: authority for `tank_percent`.** Options: (A) the host is authoritative and writes the script's content each frame, which needs a capacity table per family; (B) the script owns the level for families that write it, the host mirrors it read-only, and the feed becomes the 0 to 1 fraction; (C) keep two models, as now. *Recommendation: B.* It keeps one store per family, the stock stop at empty still works, and the existing vehicles save already holds the content. The host feed must change from times 100 to the fraction, and acceptance criterion 3 must follow.

**Decision 2: which families read the model and which keep their own.** Options: (A) every family reads the model; (B) only families with no writer read the model, and the four writers plus any other writer keep their script store; (C) defer until rows 1 to 8 and 12 to 16 are read. *Recommendation: B, with C for the rows not yet checked.* Rows 9 to 12 already write their own content, so the model must not overwrite it. Electric rows need their own rule (follow-up item, per the research note), and the unchecked rows should be read before they are assigned.

**Decision 3: refuel when stopped.** Options: (A) keep the built rule, refuel below 0.5 m/s in either direction and refuse at or above it, with the toast and the protocol refusal; (B) allow refuel only at a depot or station; (C) allow a slow refill while moving. *Recommendation: A.* It is built and tested for forward and reverse. The threshold value itself is not pinned by a test (tests use 0 and 5 m/s), so the decision should record 0.5 m/s as the value. The older M-0123 note that the rule is not applied is stale and should be fixed with the next milestone update.

**Decision 4: full tank for saves without the `fuel` section.** Options: (A) full tank (criterion 5 as written); (B) keep the start share of 0.6, as now; (C) use the script's saved tank content when the vehicle has one, otherwise full. *Recommendation: C.* The saved content is the real fuel for the script-writing families, so an old save restores what the player had; a full tank is the fallback. The "variable exists" test must come from the declared variables, because an empty tank is not saved. Criterion 5 should name this source.

**Decision 5: `[petrolstation]` scope.** Options: (A) keep F12 when stopped as the only refuel, and move stations to a follow-up; (B) refuel only at flagged stations; (C) F12 plus a station option that fills at the stock rate. *Recommendation: A for M-0123.* The keyword's effect in the game is known only from the wiki, so option B would rest on an unverified link and could strand a vehicle. The `.sco` parser currently drops the flag and should keep it for the follow-up.

## 5. Links and checks

- `python3 scripts/check_links.py`: result recorded in the commit report.
- No `cargo` run; this is a docs-only change.
- Related: [M-0123](../../src/roadmap/phase-12/M-0123.md), [m0123-decisions.md](../research/m0123-decisions.md), [fuel-battery.md](../../src/simulation/fuel-battery.md).
