---
id: OPTS-312
type: bug
title: "W cannot be bound in the tram layout, although the page says it is free"
status: done
resolution: completed
priority: low
severity: null
milestone: M-0141
epic: null
blocked_by: []
relates_to: []
commits: [ffd12720]
labels: []
created: 2026-12-31
updated: 2027-01-02
---

# OPTS-312: W cannot be bound in the tram layout, although the page says it is free
## Observed behaviour

The page `docs/src/simulation/vehicle-keys.md`, section "A layout per kind of vehicle", says that W is free in a tram's layout. The function `conflict` in `crates/opts-game/src/vehicle_keys/conflict.rs` refuses every reserved key before it looks at the kind of vehicle, so W cannot be bound in a tram layout.

## Expected behaviour

The page and the code agree: W is bindable in a tram layout, and not in a bus layout where it is reserved.

## Done when

- [x] The page and the code agree for both kinds of vehicle.
- [x] A test covers the tram layout, and a test covers the bus layout.

## Decision brief (2026-12-31)

**Number of open questions: 1. The premise of the ticket does not match the repository.**

**Finding.** The ticket says `docs/src/simulation/vehicle-keys.md` states that W is free in a tram's layout. The page does not say that. Its section "A layout per kind of vehicle" (lines 69-82) says the opposite: W is the throttle of a bus and the direction selector of a tram, and a key that drives the vehicle "stays refused in both layouts". The page says only that D, N and R are free in a tram layout. The code agrees with the page:

- `crates/opts-game/src/vehicle_keys/conflict.rs:18-23`: `conflict` refuses a reserved chord before it looks at the kind of vehicle. This is the refusal the ticket describes.
- `crates/opts-bevy/src/vehicle_triggers/bindings.rs:13`: `KeyW` is in `OPTS_RESERVED_KEYS`.
- `crates/opts-game/src/vehicle_keys/tests/layouts.rs:20-27`: a test already asserts that W is refused in the bus layout (`controls.vehicle.hazard`) and in the tram layout (`controls.rail.hazard`), for the `rail_forward` holder.

So the "Done when" tests for both kinds already exist, and both pass the page as written (not run here; unverified).

### Q1. Should W be bindable in a tram layout?

- **A. Keep the code and the page; close the ticket with this finding.** Benefit: no change; matches the page, the test and the code. Cost: none. Risk: none.
- **B. Make the reserved check depend on the kind of vehicle, so W is bindable in a tram layout.** Benefit: a tram player could bind W to another action. Cost: a change to `is_reserved` and the conflict rule. Risk: the tram's own direction selector is W, so freeing it needs a separate decision about that action.

**Recommendation: A.** The ticket's bug is not reproduced. If the owner remembers a version of the page that said W is free in a tram, that page is not in the repository now.

**If the owner defers:** nothing breaks; the ticket stays open on a wrong premise.

**Owner needs:** confirm A, or point to where the "W is free" statement was written.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: Keep code and page: W is refused in both layouts; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
