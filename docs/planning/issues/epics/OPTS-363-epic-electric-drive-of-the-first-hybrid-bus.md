---
id: OPTS-363
type: epic
title: "Epic: electric drive of the first hybrid bus"
status: backlog
resolution: null
priority: high
severity: null
milestone: null
blocked_by: []
relates_to: [OPTS-042, OPTS-066, OPTS-252, OPTS-364]
commits: []
labels: []
created: 2027-01-02
updated: 2027-01-02
---

# OPTS-363: Epic: electric drive of the first hybrid bus

## Summary

The first bus is a diesel-electric hybrid ([decision 0101](../../../decisions/0101-anima-bus-tram-scope-owner-answers-2027-01-02.md),
answer 5), and the owner wants its electric drive first. OPTS has a fuel or charge level that drains with the throttle,
but no traction battery, inverter, electric motor or regeneration. This epic adds them as a physical model, connects it
to the vehicle, and then adds the diesel generator.

Design, equations, tests and owner questions: [decision 0102](../../../decisions/0102-electric-drive-first-hybrid-bus.md), **accepted** on 2027-01-02.

## Issues

- None yet. Slice 1 is worked under this epic.

## Done when

- [x] The owner has decided on 0102, and its seven questions are answered
- [ ] Slice 1: the pure model (battery, inverter, motor) exists with unit tests, and both energy balances hold at every step
- [ ] Slice 1b: temperatures of battery, inverter and motor limit the drive, with unit tests
- [ ] Slice 2: `VehicleSimulation` drives and brakes with it; headless tests pass and vehicles without it are unchanged
  - [x] Wiring, brake blending, ABS, ASR, rotor inertia, consumption modes and save state, with headless tests (`79da52f4`)
  - [ ] Game run: driving feel (pull-away, release braking, change between motor and service brake)
  - [ ] Game run: feel of the brake pedal, also with a full battery and on a low-grip road
  - [ ] Game run: frame cost with many vehicles that have the drive
  - [ ] Game run: save and load in the game, and refuel, on a vehicle with the drive
  - [ ] A vehicle file can state the data of the drive; until then no vehicle in the game has it, and the game runs wait for it
- [ ] Slice 3: the values and demands are available to scripts as a typed table; the Anima binding waits for OPTS-252
- [ ] Slice 4: the HUD and the control protocol show charge and power
- [ ] Slice 5: the diesel generator and the energy management work, and the charge stays in its window over a city cycle
- [ ] Game runs for slices 2 to 5 are done, or each is a blocked ticket of its own

## Notes

- **2027-01-02, owner answers.** The owner accepted [decision 0102](../../../decisions/0102-electric-drive-first-hybrid-bus.md)
  with its recommendations: series hybrid; new crate `opts-sim-powertrain` (L2, no Bevy); no charging from a plug; until
  slice 5 the bus runs on its small battery, filled by the refuel action; the motor brakes lightly when the accelerator is
  released and up to its limit on the brake pedal; mode *Off* keeps the charge and the power limits, *Accelerated* scales
  the change of charge in both directions; OMSI hybrid buses keep their scripts' own drive.
- **2027-01-02, slice 2, headless part.** `VehicleSimulation` drives and brakes with the model (`79da52f4`);
  [Electric Drive, section 7](../../../src/simulation/electric-drive.md#7-in-the-vehicle) describes the rules. The slice stays
  open for the items above. Vehicles without the drive gave the same state bit for bit in five scenarios. The zero-throttle
  cut still removes a braking torque of the **scripts**; that is [OPTS-364](../bugs/OPTS-364-zero-throttle-cut-removes-script-braking-torque.md).

## Resolution

Open.
