---
id: OPTS-305
type: bug
title: "AI vehicle sounds are all the same and too loud, especially inside the bus"
status: backlog
resolution: null
priority: medium
severity: null
milestone: null
epic: null
blocked_by: []
relates_to: [OPTS-073]
commits: []
labels: []
created: 2026-12-31
updated: 2027-01-02
---

# OPTS-305: AI vehicle sounds are all the same and too loud, especially inside the bus
## Observed behaviour

Found on 2026-12-09 by the owner: every AI vehicle plays one sound, at a level that is too high inside the vehicle.

## Expected behaviour

AI vehicles do not all play one sound, and the level inside the bus is right.

## Done when

- [ ] AI vehicles do not all play one sound.
- [ ] The level inside the bus is checked in the game, and the result is recorded.

Research on the causes (2026-12-31): [iss304-305-sound-causes-2026-12-31.md](../../../dev/research/iss304-305-sound-causes-2026-12-31.md)

## Decision brief (2026-12-31)

**Number of open questions: 2.**

### Q1. Why do all AI vehicles sound the same: the shared `Sounds/AI_Cars` configuration, or the base-name fallback?

- **A. Add a diagnostic first.** Log each AI vehicle's configuration path and the `.wav` each voice resolved to; count distinct sets. Benefit: settles the cause on real data before any change. Cost: a small logging change. Risk: log noise (keep it behind a debug flag).
- **B. Prefer the vehicle's own `[sound_ai]` or `[sound]` before the shared file, for cars too.** Benefit: distinct cars. Cost: changes what OMSI's shared file means for cars. Risk: a car with no own file becomes silent, as buses already are.
- **C. Accept the shared sound as the intended OMSI behaviour.** Benefit: no change. Cost: the ticket's expected behaviour is not met.

**Evidence.** (from the research note `docs/dev/research/iss304-305-sound-causes-2026-12-31.md`, sections 2.1 and 2.4; I re-read the selection code once.)
- `crates/opts-game/src/vehicle_sound/select.rs:131-150`: `ai_sound_set` takes `[sound_ai]` first; `[sound]` only when it names `sounds/ai_cars` or is an AI name; otherwise `None`. A bus with only a player `[sound]` is silent as an AI vehicle (line 146).
- `crates/opts-world-load/src/job/lookup/files.rs:68-75`: the base-name fallback (`find_sound_file`) to the shared `Sounds` folder. Cited by the research; not re-read here (unverified).
- The research counts 254 `.ovh` and 107 `.bus` files naming the shared set (`docs/src/formats/text/vehicles/sound_cfg.md:359`); that count is not re-checked here.

**Recommendation: A**, then decide B or C on the result. If the owner defers, every AI car keeps one sound.

### Q2. What gain should AI exterior voices get when the listener is inside the player's bus?

- **A. Fixed factor chosen by ear.** Benefit: quick. Cost: one listening session. Risk: tuned to one bus and one map.
- **B. Factor per vehicle, from a measured level.** Benefit: fits each vehicle. Cost: a measurement path not yet built. Risk: more code for a small gain.
- **C. No damping (status quo).** Benefit: none. Cost: the bus stays too loud inside.

The research shows the AI path never checks the camera (`crates/opts-game/src/vehicle_sound/stream.rs:21-96`; `select.rs:81` is the only `viewpoint_allows` call, at load with `inside = false`). So a factor needs a new seam (a pure `ai_gain` function) before any value can be set.

**Recommendation: A**, with the seam added in the same change. Note the research's conclusion that `[viewpoint]` 2/6 AI sounds are never heard is a separate OMSI question, not the cause of the loudness.

**Owner needs:** a listening session with two AI buses and one car at 3, 10 and 30 m, with the player's bus stationary (the checklist in research section 2.6); the diagnostic log output from Q1; a choice on B or C for cars.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: Add a diagnostic first: configuration path and sound files per AI vehicle; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
- **Q2.** Decision 2027-01-02: A fixed factor, chosen by ear in the game; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
