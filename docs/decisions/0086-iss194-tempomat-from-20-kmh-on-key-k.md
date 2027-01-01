# 0086: OPTS-194: the tempomat holds speed from 20 km/h, is cancelled by brake, throttle, second press or neutral, and uses key K

- **Status:** accepted
- **Date:** 2026-12-27
- **Decided by:** the decision agent, under the owner's delegation of 2026-12-27
- **Scope:** [OPTS-194](../planning/issues/tasks/OPTS-194-tempomat-hold-speed.md); the key registry in `crates/opts-game/src/vehicle_keys/table.rs` and `crates/opts-bevy/src/action_keys/catalog.rs`

## Context
The owner asked that `t` hold the current speed. `t` is not free: it is the default of the `ticket` action (`crates/opts-game/src/vehicle_keys/table.rs:118`, `"T"`). The key list in `control/keys/tables.rs` is a table of key names and is not a binding. The default bindings of the registry use no plain `K`, `I`, `O`, `U`, `V` or `Y`. The memo of 2026-12-27 recommends engaging from 20 km/h, without downhill braking.

## Options
- **Speed.** A: from 20 km/h (chosen). B: from 5 km/h; risky in city traffic. C: with downhill braking; higher cost.
- **Cancel.** The memo lists the service brake, a second `t` and neutral. The owner's draft acceptance also lists the throttle.
- **Key.** A free key from the registry.

## Decision
- **Speed:** the hold engages at 20 km/h or more. Below it, the press does nothing. No braking on a downhill grade; the hold adds throttle only.
- **Cancel:** the service brake, the throttle, a second press of the hold key, or neutral gear cancel the hold. The throttle is added to the memo's list, because the owner's draft acceptance has it. This is a deviation from the memo.
- **Key:** `K` is the hold key. It is not used by any default binding in the registry. `t` stays with the `ticket` action; no conflict is created.

## Consequences
- No binding is added in this change. The key goes into the registry as a new action, with its default `K`, in the next code step. The Help and Settings pages then show it.
- Checked in the code: `Ctrl+K` is used (three places), but it is a different chord from plain `K`.
- OMSI's own `keyboard.cfg` may bind `K` in a vehicle script. That check needs the OMSI install and is open.
- The HUD indication and whether the state is saved are not decided here; they are open for the milestone.
- Test: engage, hold, brake cancel, throttle cancel, `K` cancel, and neutral cancel, in the headless simulation (the draft acceptance).
