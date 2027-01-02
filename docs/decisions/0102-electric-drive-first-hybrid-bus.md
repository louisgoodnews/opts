# 0102: Electric drive of the first hybrid bus: place, model and slices

| Field | Value |
| :--- | :--- |
| **Status** | Proposed; the owner decides |
| **Date** | 2027-01-02 |
| **Decided by** | nobody yet; planning agent's proposal |
| **Scope** | [OPTS-363](../planning/issues/epics/OPTS-363-epic-electric-drive-of-the-first-hybrid-bus.md); rows DR05 to DR07, DR11 and DR12 of the [scope research](../dev/research/anima-bus-tram-scope-2027-01-02.md) |

## Context

The first bus is a diesel-electric hybrid, and traction is dynamic physics
([0101](0101-anima-bus-tram-scope-owner-answers-2027-01-02.md), answers 5 and 3). The owner asked on 2027-01-02 for
the electric drive first.

What `master` has today:

- `vehicle/fuel.rs` in `opts-sim` holds **one** store, diesel or electric, in capacity units. It drains with the
  throttle and keeps 20 % torque when an electric store is empty. It has no voltage, current or recovery, and a hybrid
  needs two stores.
- `vehicle/fuel/charge.rs` mirrors `electric_battery` when a vehicle's OMSI scripts own the charge.
- `vehicle/drivetrain` is a diesel engine with stepped gears. OMSI vehicles bypass it: their scripts hand over wheel
  torque and brake force (`ScriptDrive`), which `vehicle/step/forces.rs` applies with wheel slip, ABS and ASR.
- No traction battery, inverter, electric motor or regeneration exists.

## Options for the place

1. **New crate `opts-sim-powertrain` (L2).** Cost: one manifest change, so one whole-workspace gate and the crate records.
2. **Module of `opts-sim`.** No manifest change. But `opts-sim` depends on `opts-sim-rail`, so the tram could not use
   the motor model without a dependency cycle, and `opts-sim` is being split, not grown
   ([OPTS-066](../planning/issues/epics/OPTS-066-epic-split-opts-sim.md)).

## Proposal 1: a new crate `opts-sim-powertrain`

Option 1, because bus and tram need the same inverter and motor (research row TD02), and only a crate below both
`opts-sim` and `opts-sim-rail` can serve both. The later combustion engine and generator go into the same crate.

- **Dependencies:** `serde` and `thiserror` only. No OPTS crate, no Bevy, no file access, no OMSI names.
- **Direction:** `opts-sim` depends on it (slice 2); `opts-sim-rail` may later.
- **Checks when it is created:** `scripts/crate_graph.py --check` with a row and a node in `crate-graph.md`; a row in the
  CONTRIBUTING.md table; a page under `docs/crates/` and its `SUMMARY.md` entry; `structure_audit.py` (150 lines a file,
  80 a function); `omsi_uses.py --check` without a new use. The manifest change runs the whole workspace and `--os all`.
- **Shared-crate limit:** `opts-sim` has 34 dependents now. The new crate would have 35, and 36 once the rail crate
  uses it, below the limit of 40 ([0090](0090-gate-shared-crate-threshold-40.md)).

## Proposal 2: the model

One function advances the state by one fixed step: `step(&spec, &mut state, &inputs, dt) -> outputs`. It follows the
[determinism rules](../src/architecture/determinism-replays.md): no clock, no random numbers, fixed iteration counts.
It uses `f64`: at 64 Hz, 1 A changes the charge of a 50 Ah battery by about 9e-8 a step, close to the resolution of an
`f32` between 0.5 and 1 (6e-8), so the charge would drift by rounding. `opts-sim` converts at the border.

**Sign rule:** torque and speed are positive forwards; power and current are positive when they leave the battery.

| Part | Content |
| :--- | :--- |
| State | charge (0 to 1), polarisation voltage (V), terminal voltage of the last step (V), motor torque (Nm); slice 1b adds the temperatures of battery, inverter and motor |
| Inputs | signed torque demand (-1 to 1; the host forms it from throttle, brake pedal and selector), motor speed (rad/s), share allowed by ASR (0 to 1), regeneration allowed (ABS), auxiliary load (W), generator power (W, 0 until slice 5), ambient temperature |
| Outputs | motor and wheel torque (Nm), regeneration torque available now (Nm), battery power, current and voltage, recovered power (W), each loss (W), and the limit that was active |

Speed is an input because the motor is geared to the wheels without a clutch: the wheel step owns the rotation. Load
reaches the drive through that speed. The crate reports the rotor inertia, which the wheel step has to add
(rotor inertia times ratio squared).

### Motor and inverter

A permanent-magnet synchronous motor, averaged over the switching period. Its parameters are pole pairs `p`, flux
linkage `psi`, inductance `L` and resistance `R`. The torque limit is calculated, not declared:

- Torque: `T = 1.5 * p * psi * iq`.
- Inverter current limit: `id^2 + iq^2 <= Imax^2`.
- Voltage limit, with `we = p * |w|` and the resistance neglected:
  `(L*iq)^2 + (L*id + psi)^2 <= (Udc / (sqrt(3) * we))^2`.

The two limits give constant torque at low speed and field weakening above it. A lower battery voltage lowers the
speed at which torque falls. The three cases (current limit, both limits, voltage limit alone) have closed formulas.

- Torque follows the limited demand with a first-order lag, implicit: `T += (Tlim - T) * dt / (tau + dt)`. The currents
  themselves settle in milliseconds, faster than a 64 Hz step, so they are treated as settled.
- Losses: copper `1.5 * R * (id^2 + iq^2)`, iron and friction (rising with speed), inverter (fixed part plus a part
  per ampere).

### Battery

Open-circuit voltage `Uoc` from a cell table over the charge, a series resistance `R0` and one resistor-capacitor pair
for the slow voltage drop. With `U = Uoc - Upol` and terminal power `P`:

- Current: `I = (U - sqrt(U^2 - 4*R0*P)) / (2*R0)`. Charge: `d(soc)/dt = -I / Q`.
- The current is limited by the cells, by the lowest and highest terminal voltage, and by the charge window. An empty
  battery therefore gives no drive power, and a full one takes no charge. This replaces the 20 % rule for this drive.

### Order of a step, and limits

1. Torque limit from speed and the last terminal voltage.
2. Lagged torque, within that limit.
3. Electrical power of this torque plus auxiliaries. If the battery cannot supply or take it, the torque is reduced by
   bisection with a fixed number of steps.
4. Current, voltage, charge and polarisation from the **applied** torque.

The electrical power while braking has a minimum: beyond it, more brake torque returns less energy because of copper
loss. The search starts at zero torque and stops at that minimum, so it has one solution.

Maximum regeneration is the smallest of: motor limit at this speed, battery charge limit plus auxiliary load, and a
fade to zero near standstill (so the motor never pushes the bus backwards). A full battery still covers the
auxiliaries by regeneration.

### Energy balance

Every step must satisfy these, within 1e-6 of the power turned over:

- DC link: `Pbattery + Pgenerator = T*w + Pcopper + Piron + Pinverter + Paux + Presistor`
- Battery: `Uoc * I = Pbattery + R0 * I^2 + Upol * I` (the last term is part loss, part storage in the capacitor)

`Pgenerator` and `Presistor` are zero in slice 1. They are in the interface from the start, so slice 5 adds a source and
does not change the balance. The engine interface is then: requested electrical power in; delivered electrical power,
engine speed (rpm), fuel flow (g/s) and waste heat (W) out.

### First data set

A fictional 12 m bus, as [0097](0097-owner-decisions-2027-01-02-anima-editor-and-assets.md) chose for the first bus.
**All numbers are OPTS assumptions, not data of a real bus.**

| Parameter | Value |
| :--- | :--- |
| Battery | 180 cells in series, 50 Ah, about 33 kWh, 677 V at 60 % charge, `R0` 0.15 ohm, 350 A out, 250 A in |
| Motor | `p` 4, `psi` 0.5 Vs, `L` 1.0 mH, `R` 0.02 ohm, 400 A, `tau` 0.05 s |
| Gear, wheel, mass | 10:1 at 96 %, 0.48 m radius, 18 t |
| Auxiliaries | 8 kW |

A throwaway calculation with these equations and values (2027-01-02, not in the repository) gave 1,200 Nm up to about
1,460 rpm; 0 to 50 km/h in 13.8 s on the flat with the battery's current limit active; and 0.35 of 0.48 kWh kinetic
energy returned when braking from 50 to 5 km/h at 1 m/s2, net of auxiliaries. Both balances closed to rounding. It shows
that the equations fit together; it does not show that the values match a real bus.

## Proposal 3: slices

Each slice is one worktree and one queue batch.

### Slice 1: pure model

- **Input:** this record. **Output:** the crate with battery, motor, inverter and step, without users. No game, Anima or Bevy.
- **Acceptance (unit tests):**
  - Both balances hold at every step of a drive cycle with driving, coasting, braking and standstill.
  - Torque is constant below the corner speed, falls above it, and falls earlier at a lower voltage.
  - Full battery: no charging current, and regeneration covers the auxiliaries only. Empty battery: no drive torque.
  - Forward and reverse are mirror images; zero speed gives no regeneration torque; no output is NaN for extreme inputs.
  - 64 Hz and 256 Hz agree within 1 % in energy over the cycle; two runs give the same bits.
  - Invalid data (zero resistance, unsorted cell table) is an error, not a panic.
- **Game run:** none.

### Slice 1b: heat

- **Input:** slice 1's losses. **Output:** one temperature each for battery, inverter and motor, and lower limits when
  hot or when the battery is cold. Answer 3 of 0101 names heat as part of the dynamics; it is separate only to keep
  slice 1 small.
- **Acceptance (unit tests):** the steady temperature equals loss times thermal resistance plus ambient; torque falls
  continuously to the limit; stored heat plus heat given off equals the losses.
- **Game run:** none.

### Slice 2: host wiring

- **Input:** slice 1. **Output:** `VehicleSimulation` owns an optional electric drive and applies its torque through the
  existing wheel path, so slip, ABS and ASR work.
- **To build in:**
  - One source of wheel torque for each vehicle: this drive, `ScriptDrive`, or the old drivetrain. OMSI vehicles stay as they are.
  - The cut at zero throttle in `vehicle/step.rs` also removes negative torque. Regeneration must not pass through it.
  - The ASR share goes in before the drive step, so the battery pays only for torque that is applied. ABS stops regeneration.
  - Brake blending: regeneration first, the service brake fills the rest of the demand.
  - Rotor inertia in the wheel step; the battery state in the save; the setting `vehicle.fuel_mode`.
- **Acceptance (headless tests in `opts-sim`):** 0 to 50 km/h in 10 to 17 s with the first data set; the same pedal
  gives the same deceleration within 5 % with a full and a half-full battery; no creep at zero throttle; the parking
  brake holds; save and load continue with the same bits; vehicles without the drive give unchanged results.
- **Game run (blocked later):** driving feel, and frame cost with many vehicles.

### Slice 3: script interface

- **Input:** slice 2. **Output:** a typed table of readable values (charge, voltage, current, power, torque, motor speed,
  temperatures, active limit) and accepted demands (drive, regeneration level, readiness), each with unit and range.
- **Two parts:** the neutral host table can be built at once. The Anima binding waits for the hand-over to the physics
  (language gap 2, [OPTS-252](../planning/issues/epics/OPTS-252-epic-vbl-as-a-complete-language.md)).
- **Acceptance:** a headless test reads every value with its unit and rejects a demand outside its range; a vehicle that
  has no electric drive reports "absent", not 0. OMSI variables keep their meaning.
- **Game run (blocked later):** one vehicle whose script reads and commands the drive.

### Slice 4: display

- **Input:** slice 3's table. **Output:** charge and a power gauge (drive and recovery) in the HUD, and a control protocol
  command that returns the same values.
- **Acceptance:** widget tests for driving, recovering, empty and absent; the state is readable without colour; a protocol test.
- **Game run (blocked later):** screenshots in the supported sizes and a person's look.

### Slice 5: diesel generator and energy management

- **Input:** slices 1b and 2. **Output:** combustion engine with speed and fuel flow, generator, fuel tank beside the
  battery, brake resistor, and a controller that starts, loads and stops the engine from charge and demand.
- **Acceptance (unit tests):** both balances hold with the generator; fuel energy equals electrical output plus losses;
  charge stays in its window over a repeated city cycle; the engine does not start and stop in quick succession; with an
  empty tank the bus drives on the battery until it is empty.
- **Game run (blocked later):** engine sound and exhaust that follow the engine and not the throttle; driving feel.

**Order:** 1, then 1b and 2 in either order, then 3, 4 and 5. Slice 5 does not need 3 or 4.

## Open questions for the owner

1. **Series or parallel hybrid?** In a series hybrid the engine only drives a generator; in a parallel one it also turns
   the wheels. *Recommendation: series.* "Diesel-electric" points to it, and it needs no clutch or gearbox. Slices 1 to 4
   are the same either way; only slice 5 changes.
2. **May the new crate `opts-sim-powertrain` be created?** *Recommendation: yes,* for the tram reason above.
3. **Does the battery charge from a plug?** *Recommendation: no.* It charges by braking and, from slice 5, by the engine.
4. **What does the bus run on between slices 2 and 5?** *Recommendation:* on its small battery alone, with the refuel
   action filling it. Giving it a large battery for that time would mean tuning twice.
5. **When does the motor brake?** *Recommendation:* lightly when the accelerator is released, and up to its limit on the
   brake pedal. The alternative is the brake pedal only.
6. **What do the consumption modes do?** *Recommendation:* *Off* holds the charge but keeps the power limits;
   *Accelerated* multiplies the change of charge in both directions.
7. **Do OMSI hybrid buses keep their scripts' own drive?** *Recommendation: yes.* This drive is for vehicles that state
   its data; mixing both would count energy twice.

## Consequences

If accepted: one ticket for each slice under OPTS-363; slice 1 can start at once with the answer to question 2. A
specification page for the drive is written with slice 1, before its code. No code, specification or rule changes with
this record.
