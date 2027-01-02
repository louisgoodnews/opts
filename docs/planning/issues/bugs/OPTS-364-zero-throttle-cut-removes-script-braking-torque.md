---
id: OPTS-364
type: bug
title: "The zero-throttle cut also removes a braking wheel torque of the scripts"
status: backlog
resolution: null
priority: medium
severity: null
milestone: null
epic: null
blocked_by: []
relates_to: [OPTS-151, OPTS-363]
commits: []
labels: []
created: 2027-01-02
updated: 2027-01-02
---

# OPTS-364: The zero-throttle cut also removes a braking wheel torque of the scripts

## Problem

The fix of [OPTS-151](OPTS-151-bus-creeps-in-neutral-and-on-flat-ground.md) multiplies the scripts' wheel torque by 0 at
zero throttle, whatever its sign. A script that brakes through a negative wheel torque (engine drag, a retarder or an
electric motor) has no effect with the pedal released. With -6000 Nm the standard bus is at 9.722649 m/s after 2 s from
10 m/s, the same as with 0 Nm (test written on `5dccc687`).

Not checked: which vehicle scripts brake this way instead of through their brake force.

The [electric drive](../../../src/simulation/electric-drive.md) has its own path and is not affected. Decision 0102,
answer 7, keeps the scripts' drive as it is, so slice 2 of OPTS-363 did not change it.
`the_zero_throttle_cut_also_removes_negative_script_torque` in `crates/opts-sim/src/vehicle/tests/creep.rs` pins it.

## Done when

- [ ] It is known whether vehicle scripts give a negative wheel torque at zero throttle while moving (needs an OMSI installation)
- [ ] The cut removes only the torque that makes the bus creep, or the present rule is recorded as intended; the pinning test follows
- [ ] The creep tests of OPTS-151 still pass
