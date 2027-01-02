---
id: OPTS-304
type: bug
title: "MAN NLC 21: engine sound is silent inside the trailer"
status: backlog
resolution: null
priority: medium
severity: null
milestone: null
epic: null
blocked_by: []
relates_to: []
commits: []
labels: []
created: 2026-12-31
updated: 2027-01-02
---

# OPTS-304: MAN NLC 21: engine sound is silent inside the trailer
## Observed behaviour

Found on 2026-12-09 by the owner: the trailer interior mutes the engine sound layer, so the engine sound is silent inside the trailer.

## Expected behaviour

The engine sound is heard inside the trailer.

## Done when

- [ ] The interior sound zones of the trailer are checked, and the cause is recorded.
- [ ] The engine sound is audible inside the trailer in the game.

Research on the causes (2026-12-31): [iss304-305-sound-causes-2026-12-31.md](../../../dev/research/iss304-305-sound-causes-2026-12-31.md)

## Decision brief (2026-12-31)

**Number of open questions: 2.**

**Status finding.** The ticket is at `backlog`, but cause A of the research note is already fixed on `master`: commit `45d6fd37` ("fix(audio): the walking view is inside when any unit of the consist is (M-0027)"). `git merge-base --is-ancestor 45d6fd37 origin/master` succeeds. The failing-first test named in the research is `crates/opts-game/src/player_sound/tests/consist.rs:26` (`the_interior_of_a_consist_is_heard_from_its_trailer`), which I confirmed by grep. Its pass/fail result was not re-run here (unverified).

### Q1. Is an owner listening check enough to close the ticket?

- **A. Owner checks in the game, then closes.** Benefit: matches the ticket's Done-when item 2 exactly. Cost: one game session. Risk: causes B to E may still apply to the NLC 21 files and show up as a silent engine in some modes.
- **B. Also read the NLC 21 files for causes B to E first.** Benefit: rules out the remaining causes. Cost: file reading and the passenger-preset question. Risk: time spent where the check may already pass.
- **C. Reopen as a new ticket if the check fails.** Benefit: a clean record. Cost: one more ticket.

**Recommendation: A, with C as the fallback.** Read the NLC 21 files only if the check fails.

### Q2. Does the owner accept the design decision behind the fix?

The research (section 7) records the decision: a head's voice is heard when the listener is inside the trailer, because the trailer is part of the vehicle's interior. Cockpit and Passenger views keep their own rules, and a solo bus keeps its box (`tests/cabin.rs:32`).

- **A. Accept it.** Benefit: matches OMSI's documented interior rule (`docs/src/formats/text/vehicles/sound_cfg.md:240-242`, as the research reads it). Risk: a head's interior loop may now be heard in the trailer on other vehicles too.
- **B. Limit it to articulated vehicles.** Benefit: narrower effect. Cost: a special case.

**Recommendation: A**, after the game check in Q1 shows nothing else changed.

**If the owner defers:** the fix stays on `master` unverified in the game, and the ticket stays at backlog.

**Owner needs:** an OMSI install with the MAN NLC 21; the check in research section 1.7; a yes/no on Q2.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: A listening check in the game is enough; read the files only if it fails; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
- **Q2.** Decision 2027-01-02: Accept the design of the fix, after the check; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
