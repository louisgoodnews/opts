# `opts-sim-powertrain`

| Metadata | Value |
| :--- | :--- |
| **Layer** | L2 · Simulation (no internal OPTS dependency) |
| **Role** | Electric drive as a pure model: traction battery, inverter, electric motor, brake blending |
| **Kind** | Library (`opts_sim_powertrain`) |
| **Charter** | [Decision 0102](../decisions/0102-electric-drive-first-hybrid-bus.md) · [Electric Drive](../src/simulation/electric-drive.md) |
| **Status** | Slice 1 of OPTS-363: the model and its unit tests. `opts-sim` uses it since slice 2 (`vehicle::electric`) |
| **Last Updated** | 2027-01-02 |

## Purpose

Bus and tram need the same inverter and motor, so the model lives below `opts-sim` and `opts-sim-rail`. The crate has
no Bevy, no file access, no clock, no random numbers and no OMSI names. The combustion engine and generator of slice 5
go into the same crate.

## Modules

| Module | Content |
| :--- | :--- |
| `spec`, `error` | `DriveSpec`, its check into a `CheckedSpec` (also when it is read from a file), and `SpecError` |
| `battery` | `BatterySpec`: open-circuit voltage, current for a power, `PowerWindow` |
| `inverter` | `InverterSpec`: current limit, flux limit from the voltage, losses |
| `motor` | `MotorSpec`: torque limit with field weakening, currents for a torque, losses |
| `brake` | `BrakeSpec::split`: motor part and service brake part of a brake demand, as numbers |
| `mode` | `ConsumptionMode`: *Off*, *Realistic*, *Accelerated* |
| `step` | `step(&spec, &mut state, &inputs, dt)` with `DriveState`, `DriveInputs`, `DriveOutputs` |
| `data` | `first_bus()`: a fictional 12 m bus; every value is an OPTS assumption |
| `limits` (`ActiveLimit` is public), `operating` | Searches for the largest allowed torque; motor and inverter at one speed |

## Use

Build a `DriveSpec`, call `check()` once, create a `DriveState`, and call `step` once in each fixed step. For braking,
pass `DriveOutputs::regeneration_available` of the last step to `BrakeSpec::split` and its `motor_demand` back into
`DriveInputs` with `braking` set.

## Dependencies

`serde` and `thiserror` only.

## Related

[Crate Graph](../src/architecture/crate-graph.md) · [Fuel and Battery](../src/simulation/fuel-battery.md)
