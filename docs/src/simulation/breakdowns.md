# Breakdowns, Failures and Repair: Decision Memo

| Metadata | Value |
| :--- | :--- |
| **Milestone** | [M-0157](../roadmap/phase-16/M-0157.md) (GAP-03 in the [parity matrix](../../audit/omsi-parity-matrix-2026-11-18.md)) |
| **Status** | 🟢 Decided 2026-11-30: breakdowns are wanted, the setting defaults to Off. The first slice (electrics) is in progress on `agent/m0157-breakdowns` |
| **Code** | `opts_sim::vehicle::breakdown` (model, mode, repair; tests in `breakdown/tests.rs`), `opts-bevy` `vehicle_script/breakdown.rs` (the variable bridge; tests in `breakdown/tests.rs`), `opts-game` `vehicle_breakdown_settings.rs` (setting and sync), `control_breakdown.rs` (`vehicle.breakdown`, the repair) |
| **Setting** | `vehicle.breakdowns`: `off` (default) or `on`, category *Vehicle*; reference in the [settings reference](../reference/settings.md) |

## 1. Decision

The owner's answer to the decision the M-0157 card asks for: **breakdowns are wanted**. They are a setting, **default Off**, so a game that does not turn it on behaves as before. The card's first slice is one failure class with a repair action; this memo picks the class (section 4) and records what is not decided.

## 2. Scope

In scope for M-0157:

1. One failure class, driven by the vehicle's failure variable, behind the setting.
2. A repair action that clears the same variable.
3. Tests for the failure state, the repair and the default.

Out of scope (deferred, with the milestone that owns it):

- Repair at a depot, the time it takes and the place it must happen: [M-0158](../roadmap/phase-16/M-0158.md). The first slice repairs from a control command, anywhere, and says so.
- Engine-raised triggers (`E7` in the [catalogue](../architecture/catalogue-schema.md), the `Elec_Malfunction_*` and `malfunction_gettime` triggers of the corpus). The first slice must not depend on them; see section 5.
- Saving the fault across a reload (the first slice starts every session with no fault).
- Failures of AI vehicles. Only the player's vehicle gets the setting, because only the player's vehicle has a repair action.
- A failure rate taken from OMSI (section 3).
- Other classes: drivetrain, engine, doors, bulbs and collision damage.

## 3. What the OMSI option values are

**Not known.** The facts, with their sources:

- The parity matrix cites manual §3.3.7 (maintenance and repair) and records that the *maintenance status* option was not found in the docs (`docs/audit/omsi-parity-matrix-2026-11-18.md`, rows "Maintenance status" and "Repair"). The option's name, its levels and its failure rates are therefore unknown to OPTS.
- The options dialogue is not in the corpus. The shipped `options.cfg` (152 lines) and the 75 `option_presets/*.oop` files are documented in [engine configuration](../formats/text/engine-config.md) and [misc types](../formats/text/misc-types.md#oop). Neither page names a failure or maintenance keyword. This was checked by searching the format pages for the words failure, malfunction, damage, repair and maintenance; no keyword was found.
- The scripts read the lifespan factor `wearlifespan` (2,208 uses). Its meaning is documented in [predefined variables](../formats/text/vehicles/predefined-variables.md): scripts fail the drive when the error distance exceeds `Fehlertoleranz * WearLifespan`. The value of `Fehlertoleranz` and the drive distances are not known. OPTS feeds `wearlifespan` 1000, which means no breakdowns in the scripts (`WEARLIFESPAN_NO_BREAKDOWNS`, `opts-sim/src/script/inputs/families.rs`).

So the rate of any OPTS breakdown is an **OPTS model assumption**, labelled as such in the code, like the fuel rates in [fuel and battery](fuel-battery.md#values-are-opts-assumptions). The setting is a plain on/off, because the OMSI option has no known levels to copy.

## 4. Failure classes considered

The corpus counts are the parity matrix's (uses over the installed scripts).

| Class | Variable (corpus uses) | Where the flag is read | Trigger it needs today | Verdict |
| :--- | :--- | :--- | :--- | :--- |
| **Electrics** | `elec_failure_general` (1,584) | `elec.osc`: the main busbar stays off while the flag is set (OPTS-014 notes, read in prose) | none for the flag itself; the scripts raise it through their own malfunction logic, which needs E7 | **Chosen** |
| Drivetrain | `antrieb_failure_general` (1,095) | drive and gears | as electrics | Rejected for the first slice: a stopped drivetrain reshapes the driving loop (the card's own risk) |
| Engine | `engine_failure_general` (563) | engine start and torque | as electrics | Rejected: it overlaps the starter path, which has its own test set |
| Doors | `door_back_failure` (219) | `door-3.osc` family | as electrics | Rejected: fewer uses, and the door logic has several interlocks to check first |
| Bulbs | `wearlifespan` with `lights_malfunction_*` (805 buses) | lights | engine-raised `malfunction_reset` and `malfunction_gettime` | Deferred (E7) |
| Collision damage | `collision.osc` uses `elec_failure_general` (the [script set table](../formats/text/vehicles/script-sets.md) lists it; whether it writes it was not checked) | electrics | the engine `collision` trigger with the collision inputs | Deferred; the collision inputs exist, but the trigger is not raised by the host |

**Choice: electrics.** The reasons:

1. It is the largest failure variable that a flag alone can drive. The corpus scripts already read the flag, so OPTS sets a variable and does not have to emulate a script's malfunction logic.
2. The flag gates the busbar, which feeds the lights, the EFAD, the doors and the starter. A breakdown is therefore visible to the player at once, and the effect can be checked in a rig: the battery-off path already has a rig test (OPTS-014, `vehicle_setup::tests::battery_off`).
3. It does not need the E7 triggers, which the card forbids for the first slice.

**Caveat (must be checked in the game).** Which busbar consumers stop when the flag is set, and whether the engine keeps running, is read from the scripts in prose and has not been run. The in-game check (card acceptance 3) is open.

## 5. Mechanism of the first slice

- **The model** (`opts_sim::vehicle::breakdown`, pure, no Bevy): a `BreakdownMode` (`Off` by default, `On`), an `ElectricsFault` with the distance to the next fault and a `failed` flag. Driving adds the distance covered; when the distance is used up the flag is set and no further distance counts until repair. Repair clears the flag and draws the next distance. The distance is drawn from a sample the caller supplies, so tests are exact and a run can be replayed.
- **The variable**: the host resolves `elec_failure_general` for a vehicle whose scripts drive the main busbar (`electrics_flag_of`, `opts-bevy/src/vehicle_script/breakdown.rs`). After each step of the player's vehicle the bridge sets it to 1 when a fault comes and to 0 when the fault is gone. It writes only on a change, so a flag the scripts set themselves (collisions) is not overwritten each frame. With the mode Off nothing is written, except clearing a fault that stood when the mode was switched off.
- **Player only**: `electrics_breakdown_system` runs on the player's vehicle (`With<PlayerVehicle>`). The fault seed is fixed (`FAULT_SEED`), so a replay fails at the same metre.
- **Scripts' own failure logic stays off**: `wearlifespan` stays at 1000, so the scripts never draw a breakdown distance of their own. Only the host's flag causes a failure.
- **Repair**: a control command clears the flag on the player's vehicle. It is refused while the vehicle moves (the same stopped rule as refuel, `STOPPED_BELOW_M_S`), which makes the repair a stop-and-fix action. A depot restriction is deferred to M-0158.

## 6. What the driving loop gains and loses

**Gains**

- A fault the driver must answer: the busbar drops, the lights and doors go with it, and the bus must be stopped and repaired.
- A reason for the repair action and a place for M-0158 to attach the depot rule.
- A real test of the electrics path under a changing flag, not only at start.

**Loses or risks**

- **Determinism.** Breakdown distances are random. They must come from a seeded or caller-supplied sample, or replays (see [determinism and replays](../architecture/determinism-replays.md)) will diverge.
- **Stranded runs.** A fault on a timetabled run can make the player miss stops until they repair. The first slice repairs anywhere when stopped, so it does not strand a run for long; M-0158 must decide the depot rule.
- **Each frame gets one more check** in the script bridge, and the setting adds a sync system like the fuel one.
- **Saves.** A fault is not saved in the first slice. A reload clears it; this is a known gap, not a design choice.

## 7. Acceptance mapping

| Card criterion | State |
| :--- | :--- |
| 1. Decision recorded with the owner's answer | Done: section 1 and the card status (2026-11-30) |
| 2. Failure state shown; repair clears it; setting default Off | Tests in place: the model (`breakdown/tests.rs`, opts-sim: 8 tests, including the failure state, repair and the seeded distance), the bridge (opts-bevy: a fault takes the busbar down through the script, the repair brings it back, mode Off writes nothing), the default (`BreakdownMode::default()` and the registered setting, opts-game: `the_default_is_off`, `the_registered_default_is_off_in_the_vehicle_category`) and the repair command (`control_breakdown.rs`). The HUD readout is not built: the player sees the fault only as the busbar going down |
| 3. Dated in-game check of one failure and one repair | **Not done.** It needs a game run on a machine with OMSI assets and a player at the wheel; it cannot be done in a build or test run |

## 8. Open questions for the owner

1. Is electrics the right first class, or does the owner want drivetrain (more uses, larger change)?
2. Should AI vehicles ever break down? The first slice says no.
3. Is a stopped-only repair acceptable until M-0158 adds the depot?
