---
id: OPTS-298
type: task
title: "Script-effect checks S0 to S5; audio recorded only"
status: in-progress
resolution: null
priority: medium
severity: null
milestone: M-0054
epic: null
blocked_by: []
relates_to: []
commits: []
labels: []
created: 2026-12-31
updated: 2027-01-02
---

# OPTS-298: Script-effect checks S0 to S5; audio recorded only
## Description

Phase C of M-0054. The script-effect checks S0 to S5 are open; so far the audio is recorded only. The card gives no further detail.

## Done when

- [ ] Checks S0 to S5 are run.
- [ ] The result of each check is recorded in the issue.

## Decision brief (2026-12-31)

**Question 1. Which of the script-effect checks S0 to S5 should run now?**

Phase C of M-0054: scenarios S0 to S5 and their verdicts in `opts-benchmark` are open. The engine (`script_run.rs`, `script_judge.rs`, `script_stimuli.rs`, `tests/script_effects.rs`) is merged; S5 (`[mouseevent]`) reports "unknown" (`docs/src/roadmap/phase-5/M-0054.md:45`). The remaining steps are a corpus run with calibrated thresholds (C4) and close-out (C5).

**Options**
1. *Run S0 to S4 now; record S5 as "unknown" with its reason.* Benefit: real results soon. Cost: S5 stays open. Risk: low.
2. *Fix S5 first, then run all six.* Benefit: complete set. Cost: the `[mouseevent]` handling is not analysed here (**unverified** scope). Risk: delay.
3. *Calibrate thresholds first (C4), then run.* Benefit: verdicts that mean something. Cost: needs the corpus and the owner's threshold sign-off. Risk: thresholds chosen after seeing results.

**Recommendation: option 1**, with thresholds fixed before the run (option 3's discipline) and C4 signed off by the owner.

**Evidence:** `docs/src/roadmap/phase-5/M-0054.md:44-45`.

**The audio part** is recorded only, status `recorded`. **Question 2 (for the owner):** is "recorded only" acceptable as the audio outcome for this milestone? **Recommendation:** yes, for now; state it in the ticket.

**If the owner defers:** the script-effect verdicts for S0 to S5 stay unknown; the scripted scenery checks have no result to cite.

**What the owner provides:** approval of the thresholds for C4; a yes or no on "audio recorded only".

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: Run S0 to S4 with thresholds fixed beforehand; S5 is "unknown" with its reason. The C4 sign-off stays open; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
- **Q2.** Decision 2027-01-02: Yes, "recorded only" is enough for the audio part now; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
