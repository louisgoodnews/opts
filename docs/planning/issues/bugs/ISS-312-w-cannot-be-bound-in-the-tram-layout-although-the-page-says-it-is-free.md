---
id: ISS-312
type: bug
title: "W cannot be bound in the tram layout, although the page says it is free"
status: backlog
resolution: null
priority: low
severity: null
milestone: M-0141
epic: null
blocked_by: []
relates_to: []
commits: []
labels: []
created: 2026-12-31
updated: 2026-12-31
---

# ISS-312: W cannot be bound in the tram layout, although the page says it is free
## Observed behaviour

The page `docs/src/simulation/vehicle-keys.md`, section "A layout per kind of vehicle", says that W is free in a tram's layout. The function `conflict` in `crates/opts-game/src/vehicle_keys/conflict.rs` refuses every reserved key before it looks at the kind of vehicle, so W cannot be bound in a tram layout.

## Expected behaviour

The page and the code agree: W is bindable in a tram layout, and not in a bus layout where it is reserved.

## Done when

- [ ] The page and the code agree for both kinds of vehicle.
- [ ] A test covers the tram layout, and a test covers the bus layout.
