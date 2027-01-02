# `opts-sim` — Simulation Core for OPTS

| Metadata | Value |
| :--- | :--- |
| **Crate** | `opts-sim` |
| **Layer** | L4 · Simulation Core |
| **Kind** | Library (`lib.rs`) |
| **Status** | 🟢 Active Implementation |
| **Last Updated** | 2027-01-02 |

---

## 🎯 Purpose

`opts-sim` provides pure Rust, deterministic physics and transit simulation algorithms. It contains the models for vehicle dynamics, multi-axle steering kinematics, powertrain torque propagation, braking, suspension deflection, schedule execution, and passenger movement.

Per OPTS architectural rules (ADR-0001, ADR-0003), `opts-sim` is **completely decoupled from Bevy**. It executes headlessly with fixed time-step integration, ensuring deterministic reproducibility, automated testability, and replay capability.

---

## 📤 Public API Surface

### 1. Vehicle Simulation Controller (`opts_sim::VehicleSimulation`)
- `VehicleSimulation`: Primary facade orchestrating vehicle dynamics, axles, drivetrain, and suspension.
  - `new_standard_bus(mass_kg: f32, wheelbase_m: f32) -> Self`: Constructs a standard 12m transit bus.
  - `from_manifest(manifest: &BusManifest) -> Self`: Ingests a parsed OMSI vehicle manifest directly.
  - `step(&mut self, dt: f32)`: Advances the entire simulation by fixed delta time `dt` seconds.
  - `chassis: ChassisState`: World 2D position, linear velocity, heading, and acceleration.
  - `axles: Vec<AxleState>`: Ordered list of vehicle axles with wheel rotation and Ackermann angles.
  - `drivetrain: DrivetrainModel`: Powertrain engine, automatic transmission, and braking forces.
  - `suspension: SuspensionModel`: Static weight distribution and dynamic longitudinal load transfer.
  - `consist: Vec<TrailerKinematics>`: the following units of an articulated bus or tram, stepped with the chassis and serialised with it (`#[serde(default)]`). `attach_trailer(..)` adds a unit, `consist_alpha_rad(k)` gives its joint angle.
  - `trailer_loads: Vec<UnitLoad>`, `consist_mass_kg()`, `friction_loads_n()`, `hitch_force_n(k)`: the consist's mass and axles (`vehicle::consist`, M-0053 Part 2). The longitudinal equation acts on `Σ m`; script drive torque is limited by `ROAD_FRICTION` times the static load on the driven axles of all units, brake force by the load on all axles.
  - `teleport(position, heading_rad)`: places the chassis and re-seeds the consist straight behind it; `teleports` counts the calls so readers can notice them. `reseed_consist()` does the re-seeding alone.
  - `inputs: VehicleInputs`: Active driver analog and digital control state.

### 2. Vehicle Controls (`opts_sim::VehicleInputs`, `GearPosition`)
- `VehicleInputs`:
  - `set_steering(value: f32)`: Normalized steering `[-1.0, 1.0]`.
  - `set_throttle(value: f32)`: Normalized throttle `[0.0, 1.0]`.
  - `set_service_brake(value: f32)`: Normalized service brake `[0.0, 1.0]`.
  - `set_retarder_stage(stage: u8)`: Retarder braking stages (0 to 5).
  - `set_parking_brake(engaged: bool)`: Spring parking handbrake state.
  - `set_gear(gear: GearPosition)`: `Neutral`, `Drive`, `Forward(u8)`, `Reverse`.

### 3. Axle & Wheel Kinematics (`opts_sim::AxleState`, `WheelState`, `AxleConfig`)
- `AxleState`:
  - `compute_ackermann_angles(wheelbase_m, track_width_m, central_angle_rad) -> (f32, f32)`: Computes differential inner and outer wheel turn angles with zero-angle division guards.
  - `apply_steering(&mut self, central_angle_rad, wheelbase_m)`: Updates road wheel angles.
  - `update_rotation(&mut self, forward_velocity_m_s, dt)`: Advances cumulative spin angles.
- `WheelState`: Dynamic rolling radius, angular velocity, steer angle, and vertical load.

### 4. Powertrain & Resistances (`opts_sim::DrivetrainModel`, `EngineSpec`, `TransmissionSpec`)
- `DrivetrainModel`:
  - `step(&mut self, inputs, speed_m_s, wheel_radius_m, vehicle_mass_kg) -> DrivetrainForces`
- `EngineSpec`: Idle RPM, max RPM, peak torque curve ($T_e$), and rated power.
- `TransmissionSpec`: Automatic forward ratios, reverse ratio, final drive differential, and shift thresholds.
- `AerodynamicSpec`: Frontal drag area and retarding aerodynamic force ($F_{\text{drag}} = \frac{1}{2}\rho C_d A v^2$).

- `vehicle::electric::ElectricDrive` (OPTS-363, slice 2): the model of [`opts-sim-powertrain`](opts-sim-powertrain.md) on a vehicle. `VehicleSimulation::fit_electric_drive(spec, level, auxiliary_load_w)` fits it; `uses_electric_drive()` is false while the scripts hand over a drive. See [Electric Drive](../src/simulation/electric-drive.md#7-in-the-vehicle).

### 5. Suspension & Weight Transfer (`opts_sim::SuspensionModel`)
- `compute_static_loads(axle_positions, mass_kg) -> Vec<f32>`: Equilibrium axle weight distribution.
- `compute_dynamic_loads(static_loads, axle_positions, mass_kg, accel_y) -> Vec<f32>`: Inertial weight transfer.
- `update_axle_suspension(&self, axle, static_n, dynamic_n, dt)`: Spring deflection and damper forces.

### 6. Articulation (`opts_sim::TrailerKinematics`, `TrailerState`)
- `TrailerKinematics`, `TrailerState` (`vehicle::trailer`, added 2026-10-11): the following segment of an articulated bus or tram. Its front coupling is pinned to the leader's rear coupling, and its rear axle rolls without side slip ($\dot\psi = (v_H \cdot r)/L$), with the joint limit taken from `[coupling_front_character]`. This is the model rendering uses; see [Articulated Vehicles](../src/architecture/articulation.md). The state is part of `VehicleSimulation` (`consist`) and serialisable (`reseed`, `alpha_against`); the older `ArticulationJoint` with fixed geometry was removed in [M-0053](../src/roadmap/phase-4/M-0053.md) Part 1.
- `vehicle::trailer_front` (M-0053, trailer-front joint, stage 1, `787d8f6a`): `joint_transform(H, α, β, γ)` is the trailer's rigid motion about its hitch `H`, `J = T(H) · R_rel · T(-H)` with `R_rel = Rz(-α) · Rx(-β) · Ry(-γ)` in the OMSI frame. The sign derivation (clockwise α, the render's pitch and roll) is in the module header and pinned by `trailer_front/tests.rs` against the render's own rotation. The bellow's trailer end is posed with it; the render side is in [opts-bevy](opts-bevy.md#8c-articulated-vehicles-opts_bevyarticulation--m-0022-addendum-2026-10-11).

- `UnitLoad` (`vehicle::consist`; `from_input`/`from_input_or`, `with_axles`; plain `VehicleInput`/`AxleInput` since M-0178 S3), `VehicleSimulation::{attach_trailer, set_trailers, consist_mass_kg, head_mass_kg, driven_mass_kg, friction_loads_n, hitch_force_n}` (2026-10-14, merged with the earlier consist-mass fix `655c8b6`): per following unit its mass and axle positions/driven flags. The chassis keeps the head's mass (its axle loads and suspension use it); the mass that accelerates and brakes is `consist_mass_kg()`; script traction is limited by μ times the static load on the driven axles of all units (a head with no axle marked driven counts as driven on all), braking by the whole consist. Filled by `spawn_trailer_chain` for road consists (a trailer without a stated mass takes the mass of the unit in front; rail consists keep their own dynamics).
- Ground following (`vehicle::ground`, M-0053 Part 3): `ground_probes()` names the points to sample per unit, `apply_ground(samples, dt)` filters height/pitch/roll with the fixed step, `joint_angles_deg(k)` gives `(β, γ)`; `head_body`/`consist_bodies` are serialised.

### 7. OMSI Script Engine (`opts_sim::script`)
- `ScriptEngine`: compiles a vehicle's `.osc` files to bytecode and runs them on a stack machine. Per frame the host sets system values, calls `run_frame`/`trigger`, reads variables and drains events. The engine is deterministic, apart from a seeded random generator.
- `tokenize`/`Token` (lexer), the compiler, `VariableStore`, `ConstTable`, `Curve`, `Interner` and `Stacks` (string stack), plus `load_vehicle_scripts` and `load_scenery_scripts`, which load the script, constfile, varlist and string-list sets named by a `.bus` or a `.sco` (one shared loader, `script::load`). `ScriptEngine::fork` gives a placed scenery object its own variables on a shared compiled program.
- Design: [Script VM](../src/architecture/script-vm.md); language: [`.osc`](../src/formats/text/vehicles/osc.md). It compiles all 6,062 corpus scripts (M-0026).

### 8. Pedestrians (`opts_sim::pedestrian`)
- `FootLane`, `lanes_from_spline`, `lanes_from_object`: footpath lanes from the type-1 `[path]` records of `.sli` and `.sco`.
- `PedestrianNet`, `Walker`, `LaneId`, `Advance`, `End`: lane network with geometric junctions, and walkers moving on it.
- `gait`/`Gait`: walking speed to joint angles (`[walk_param]`).
- Design: [Pedestrians](../src/simulation/pedestrians.md) (M-0050).

---

## 📦 Dependencies & Rationale

| Dependency | Purpose |
| :--- | :--- |
| `opts-core` | Reads vehicle manifests (`.bus`), axles, mass, dimensions, and path graphs. |
| `opts-sim-powertrain` | Traction battery, inverter, motor and brake blending of the electric drive. |
| `glam` | Fast, SIMD-friendly 2D/3D vector and transform math. |
| `serde` | Serialization for savegames and replay snapshots. |
| `thiserror` | Strongly typed library error handling. |
| `tracing` | Structured telemetry and diagnostics without console pollution. |

---

## 🧭 Design Decisions

1. **Zero Bevy Dependency:** `opts-sim` is strictly engine-agnostic. It runs in headless servers, batch simulations, and unit tests without windowing or GPU requirements.
2. **Fixed-Step Determinism:** All state integration uses fixed $\Delta t$ semi-implicit Euler integration with bit-identical outputs.
3. **Defensive Boundary Clamping:** Clamps division-by-zero during straight-ahead Ackermann steering, enforces mechanical articulation turntable stops, and clamps zero velocity under friction braking to prevent residual micro-jitter.

---

## 🔗 Cross-References

- [Vehicle Physics Specification](../src/simulation/vehicle_physics.md)
- [Coordinate Systems](../src/architecture/coordinates.md)
- [Milestone M-0022](../src/roadmap/phase-4/M-0022.md)
