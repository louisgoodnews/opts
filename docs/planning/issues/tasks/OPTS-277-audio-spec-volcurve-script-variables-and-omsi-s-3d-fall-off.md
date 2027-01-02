---
id: OPTS-277
type: task
title: "Audio spec: [volcurve] script variables and OMSI's [3d] fall-off"
status: in-progress
resolution: null
priority: medium
severity: null
milestone: M-0027
epic: null
blocked_by: []
relates_to: []
commits: []
labels: []
created: 2026-12-31
updated: 2027-01-02
---

# OPTS-277: Audio spec: [volcurve] script variables and OMSI's [3d] fall-off
## Description

The rest of the spatial audio and curve mapping is in the audio system page since 2026-10-20 (traces F-009, F-020). On 2026-12-02 the `[volcurve]` variables were specified per reader (audio system page, section 8a).

OMSI's `[3d]` fall-off stays open as Q-AU01: maximum distance, curve shape and the fifth value. It needs the OMSI experiment in section 11 of the audio system page.

## Done when

- [ ] The OMSI experiment in section 11 of the audio system page is run.
- [ ] Q-AU01 is answered: maximum distance, curve shape and the fifth value.
- [ ] The board card is marked `[x]` only after the experiment is run.

## Decision brief (2026-12-31)

Two open questions. Source: `docs/src/architecture/audio-system.md:94` and `:116` (Q-AU01, open until the experiment runs). The ticket's done-when says the board card is marked `[x]` only after the experiment (line 30). The current stand-in is an inverse-distance law from the range to six times the range, which the page calls "a stand-in, not a finding".

### Q1. Run the OMSI experiment, or accept the stand-in?
- **a. Owner runs the experiment on their installation (recommended when time allows).** Benefit: a real fall-off curve and maximum distance. Cost: owner time and an empty map. Risk: none for the repository if no values are copied.
- **b. The agent runs it on the owner's installation.** Benefit: no owner time. Cost: needs machine access; whether this is allowed under `CLAUDE.md` section 8 is unverified.
- **c. Accept the stand-in for now (recommended to start).** Benefit: nothing to run. Cost: loudness of distant sounds stays a guess. Risk: the board card stays open, as its done-when requires.
- **Recommendation:** c now, a later.
- **Owner needs:** a or c.

### Q2. Which `[sound]` definitions are used in the experiment?
- Needed only if Q1 = a: a looping `[sound]` with a known range, with and without the fifth value. The owner chooses the definition from their installation.

## Verification note (2027-01-02, branch `agent/verify-wave7`, origin/master `9653ac3b`)

Still in-progress. Checked on master: the `[volcurve]` variables are specified per reader (`98100f35`), and the audio page `docs/src/architecture/audio-system.md` still states at line 94 that Q-AU01 is open and the fall-off is "a stand-in, not a finding". Section 11 ("## 11. Open") holds the experiment outline, but no experiment result is recorded anywhere on master. Open: done-when 1 (the OMSI experiment is run), done-when 2 (Q-AU01 answered: maximum distance, curve shape, fifth value), done-when 3 (board card `[x]` only after the experiment).

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: Accept the stand-in now; the experiment comes later; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
- **Q2.** Open on 2027-01-02, not decided. Recommendation: Choose the definitions when the experiment is planned; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).

## Decisions of 2027-01-02, round 2

Taken by the decision agent under the owner's advance authorisation, unless the line names the owner.

- **Q2.** Decision 2027-01-02: Two looping definitions written for the test, with a tone made by OPTS: the same range, once without and once with the fifth value. Nothing from the installation is copied. See [0100](../../../decisions/0100-owner-decisions-round-2-2027-01-02.md). Follow-up: this ticket.
