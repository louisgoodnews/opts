# 0087: OPTS-195: the lane-keeping assistant is a hint only, measured to the centre line of the path, for the player's bus only, from 20 km/h, on key I

- **Status:** accepted
- **Date:** 2026-12-27
- **Decided by:** the decision agent, under the owner's delegation of 2026-12-27
- **Scope:** [OPTS-195](../planning/issues/tasks/OPTS-195-spurhalteassistent-lane-keeping.md); the vehicle input in `crates/opts-bevy`; the lane reference in `crates/opts-traffic/src/source/segments.rs`

## Context
The owner asked for a lane-keeping assistant. The paths exist: a `[path]` record carries a width (parsed at `crates/opts-omsi-scenery/src/formats/scenery/sli/parse/profile.rs:57`), and the lane centre is the spline centre line offset by `offset_x` (`segments.rs:40`). Traffic does not read the width, and no lane-keeping code exists. Whether the width is the full lane width is not yet checked. The memo of 2026-12-27 recommends the centre line as the lane, as a hint only, for the player's bus.

## Options
- **Reference.** A: the centre of the `[path]` spline (chosen). B: the centre with the width from `[path]`; needs a width check first. C: a hint only, no steering.
- **Effect.** A hint (no steering) is the least effect and the least risk. Steering (holding the lane) is not chosen.
- **Speed and switch.** 20 km/h, as for the tempomat; its own key, `I` (no default binding uses plain `I`).

## Decision
- The reference is the centre line of the `[path]` spline. The hint uses lateral distance from it.
- The assistant is a hint only: it does not steer. Driver steering never has to be taken over, because it never steers.
- It applies to the player's bus only.
- It works from 20 km/h and is switched on and off with `I`. Default off.
- The lateral threshold for the hint is not set. It waits for the width check.

## Consequences
- The width check comes first: whether the `[path]` width is the full lane width, in the corpus or on an OMSI install. The threshold and the acceptance criteria (lane-centre error on a straight and on a curve) are written after that check.
- Steering assist would need a new decision and a width record.
- No code is changed here.
