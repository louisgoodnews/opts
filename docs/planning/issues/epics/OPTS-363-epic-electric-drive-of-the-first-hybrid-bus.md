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
relates_to: [OPTS-042, OPTS-066, OPTS-252]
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

Design, equations, tests and owner questions: [decision 0102](../../../decisions/0102-electric-drive-first-hybrid-bus.md), **proposed**.

## Issues

- None yet. One ticket for each slice is opened once the owner has decided on 0102.

## Done when

- [ ] The owner has decided on 0102, and its seven questions are answered
- [ ] Slice 1: the pure model (battery, inverter, motor) exists with unit tests, and both energy balances hold at every step
- [ ] Slice 1b: temperatures of battery, inverter and motor limit the drive, with unit tests
- [ ] Slice 2: `VehicleSimulation` drives and brakes with it; headless tests pass and vehicles without it are unchanged
- [ ] Slice 3: the values and demands are available to scripts as a typed table; the Anima binding waits for OPTS-252
- [ ] Slice 4: the HUD and the control protocol show charge and power
- [ ] Slice 5: the diesel generator and the energy management work, and the charge stays in its window over a city cycle
- [ ] Game runs for slices 2 to 5 are done, or each is a blocked ticket of its own

## Resolution

Open.
