---
id: OPTS-310
type: story
title: "Ego view linked to the player character is missing"
status: backlog
resolution: null
priority: low
severity: null
milestone: null
epic: null
blocked_by: []
relates_to: []
commits: []
labels: []
created: 2026-12-31
updated: 2026-12-31
---

# OPTS-310: Ego view linked to the player character is missing
## Description

Requested on 2026-12-09 by the owner: a first-person view of the player character, which is not yet in the game.

## Done when

- [ ] A first-person view of the player character is available in the game.
- [ ] The view is linked to the player character.

## Decision brief (2026-12-31)

No open question found in the ticket body. The ticket asks for a first-person view of the player character and does not say where it sits among existing views.

Decisions the owner should take before work starts:

1. **Milestone and priority.** `milestone: null`, `epic: null`, `priority: low`. Owner decides which plan holds it. This is the blocking gap: nobody can estimate the work without a home.
2. **New camera mode or a change of the cockpit view.** Options: (a) a new camera mode beside the existing vehicle views (benefit: no change to cockpit; cost: a new mode in the cycle); (b) replace the cockpit view with an ego view (benefit: one view fewer; cost: breaks cockpit users). Recommendation: (a), because the ticket asks for an addition.
3. **Which body the view is linked to.** The ticket says "linked to the player character" but the player character is not defined in the ticket. Owner confirms the reference (the player's ped/seat entity).

Evidence: grep for first-person and ego terms under `crates/opts-bevy/src/camera` gives `input.rs`, `state.rs`, `plugin.rs`; these were not opened in this brief (unverified whether they are related).

If the owner defers: no first-person view exists. The ticket stays backlog.
