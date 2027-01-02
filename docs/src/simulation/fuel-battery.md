# Fuel and Battery

| Metadata | Value |
| :--- | :--- |
| **Status** | 🚧 In progress (2026-11-16): the model, the setting, the save section, the control command and the HUD readout (on-screen check open) are in; the bar gauge, the VM variable, a key or menu refuel action and the audit of the stock scripts are open |
| **Code** | `opts_sim::vehicle::fuel` (`FuelState`, `FuelMode`, the step and the torque cut in `fuel/sim.rs`), `opts-game` `vehicle_fuel_settings.rs`, `control_fuel.rs`, `save/sections/fuel.rs` |
| **Milestone** | [M-0123](../roadmap/phase-12/M-0123.md) |
| **Settings** | `vehicle.fuel_mode` (see the [settings reference](../reference/settings.md)) |

## 1. The model

Each session vehicle may carry a `FuelState`: a store of `capacity` units with `content` left, a `kind` (diesel or electric) and the player's `mode`. It lives on the vehicle's simulation (`VehicleSimulation::fuel`, `None` for a vehicle without the model; saves from before it load with `None`).

- **Consumption.** The store drains by `rate_per_s(throttle)`: the idle rate at throttle 0 and the full-throttle rate at throttle 1, linear in between. Every step of the drive takes the throttle pedal (not `engine_n` or the torque; the design's "throttle times engine speed" is kept for later).
- **Modes.** `Off` never changes the level. `Realistic` uses the rates once. `Accelerated` multiplies them by 10.
- **Torque cut.** At empty a diesel keeps no drive torque (`torque_factor` 0): the step multiplies the tractive force and the script's wheel torque by it, so the vehicle coasts. An empty battery keeps 20 % (limp mode). `Off` always keeps 100 %.
- **Low level.** `is_low` is true at 10 % of the capacity or less.
- **Refuel.** `VehicleSimulation::refuel` fills the store. A level can be set (`set_level`, 0 to 1).

### Values are OPTS assumptions

The OMSI files of the corpus do not state these numbers in a form the model reads, so they are model assumptions, not OMSI values:

| Constant | Value | Meaning |
| :--- | :--- | :--- |
| `DIESEL_IDLE_L_PER_H` | 3 | diesel burn at idle (litres per hour) |
| `DIESEL_FULL_L_PER_H` | 60 | diesel burn at full throttle |
| `ELECTRIC_IDLE_UNITS_PER_H` | 2 | electric draw at idle (capacity units per hour) |
| `ELECTRIC_FULL_UNITS_PER_H` | 120 | electric draw at full throttle |
| `DEFAULT_CAPACITY` | 250 | tank (litres) or store used when the vehicle data names none |
| `ACCELERATED_FACTOR` | 10 | multiplier of *Accelerated* |
| `LOW_LEVEL` | 0.10 | low-level warning threshold |
| `EMPTY_ELECTRIC_TORQUE_FRACTION` | 0.2 | torque an empty battery keeps |

The milestone's ❓ items stay open: the unit of the scripts' `engine_tank_content` and the tank constant, and whether `veh_tank` is raised by the vehicle or expected from the host. Until they are settled, the host model is the authority for the torque cut and the scripts keep their own `engine_tank_content`.

## 2. Setting, start and the player's vehicle

`vehicle.fuel_mode` (*Fuel and battery*: `off`, `realistic`, `accelerated`, default `realistic`, a proposal for the project lead to confirm). Every frame `sync_fuel_mode` gives each session vehicle a model when it has none, at the start share of the *Fuel* setting (`vehicle.fuel`, default 0.6), and sets the mode. The model is diesel with `DEFAULT_CAPACITY`. A vehicle whose scripts store `electric_battery` is turned into an electric model after each script step (see *Electric state of charge* below).

## 3. Control protocol

`vehicle.fuel` (debug) answers the player's vehicle's model: `{model, kind, capacity, content, level, mode, low, torque_factor}`, or `{model: false}`. With `level` (0 to 1) it sets the charge, with `refuel: true` it fills the store first, unless the refuel is refused (`refused: true`, see below). A level outside 0 to 1 is `-32602`; `1001` without a player vehicle.

## 4. Save

The `fuel` section (version 1, `Vehicles` stage, after the vehicles exist) holds the model of each live session vehicle. Restore keeps the saved content, capacity and kind, and the mode of the live setting. A file without the section never reaches the apply: its vehicles keep the fresh models at the start share instead of a full tank, which the milestone asked for and is not met yet.

## 5. Electric state of charge

Decided 2027-01-02 ([decision 0099](../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md), OPTS-042): `electric_battery` is the one source. Neither name is in the predefined-variable list; both come from earlier readings of the vehicle scripts of an installation ([research note](../../dev/research/iss042-043-abs-asr-soc-2026-12-23.md), sections 4.1 to 4.3), not re-read since.

| Variable | Unit | Read by OPTS |
| :--- | :--- | :--- |
| `electric_battery` | absolute charge, full at the constant `electric_battery_capacity` (250 in the scripts read). The scripts do not name the unit; that it is kWh is an unverified inference, and so is the plausibility of 250 | yes (`opts_sim::vehicle::fuel::charge`, `opts_bevy::vehicle_script::charge`) |
| `elec_battery_load` | fraction 0 to 1 (a second family of vehicles) | no |

When the scripts write `electric_battery`, the model becomes electric, takes capacity and charge from the scripts, and does not drain the charge itself. A missing capacity constant reads as `DEFAULT_CAPACITY`. Vehicles of the `elec_battery_load` family keep the host model.

### Vehicles with the electric drive

A vehicle fitted with the [electric drive](electric-drive.md) uses this model only as a display: the content is the usable charge in ampere hours and follows the battery. The rates and the 20 % rule do not apply. A content that something else writes (refuel, control protocol, save) is taken over by the battery at the next step.

## 6. Not yet done

- **HUD readout, on-screen check open.** Built (`hud/fuel_hud.rs`, `update/fuel.rs`): the widget `fuel` shows the level in percent and `fuel-low` shows `LOW` or `OK` (a word, not only a colour) at or below 10 %, in the bottom-left instrument row of the bus, articulated bus and trolleybus profiles. The widget `fuel-bar` draws the level as a bar gauge (track and fill, alarm colour at the low level) after the readout in the same row. All are hidden when the setting is *Off* (no readout). A person still has to look at them on screen.
- **VM variable: value fed, authority open.** `tank_percent` is a host input (`HostInputs::tank_percent`, row in the input table, `shared`): the level times 100, or 100 for a vehicle without a model. Like the throttle, a script that writes `tank_percent` keeps its own value and the host leaves it alone; the stock scripts write it from `engine_tank_content` (`engine_GN.osc:275`), so for them the host value is not used. Which owner each vehicle family should have needs the audit first.
- **Refuel action: key, on the road and rail vehicles.** The action `refuel` (`controls.drive.refuel`, default **F12**) fills the store on press when the vehicle is stopped: below 0.5 m/s in either direction (exactly 0.5 counts as moving). A press while it moves is refused, the store stays as it is and a toast says so. The protocol says the same: `vehicle.fuel` with `refuel: true` answers `refused: true` in that case (`refused: false` after a refill, absent without `refuel`; protocol 1.37.0).
- **Depot tanking (model, M-0158).** `opts_sim::vehicle::depot` fills the store at a depot only, while stopped. `Tanking::start` takes the missing content over `FILL_UNITS_PER_MIN` (60 units per minute, an OPTS assumption), and the refill happens when the time has run out. The caller supplies whether the vehicle is at a depot, since the map has no depot place yet; no key or protocol command uses it.
- **Stations.** Refuelling at `[petrolstation]` objects is a stretch decision for a follow-up milestone.
- **Audit.** The table of which vehicles use `engine_tank_content`, `tank_percent`, `veh_tank` and which electric vehicles expose a charge.
