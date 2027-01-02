---
id: OPTS-294
type: task
title: "Physical light calibration with cited reference values"
status: backlog
resolution: null
priority: high
severity: null
milestone: M-0060
epic: null
blocked_by: []
relates_to: []
commits: []
labels: []
created: 2026-12-31
updated: 2027-01-02
---

# OPTS-294: Physical light calibration with cited reference values
## Description

Step 2 of M-0060: physical light calibration with cited reference values, a reference-surface test, a stronger *Vivid* grade and a calibrated *Natural* look. The step 1 review of 2026-10-25 found the colour effect too weak.

## Done when

- [ ] The reference values are cited with their source.
- [ ] A reference-surface test exists.
- [ ] The *Vivid* grade is stronger, and the *Natural* look is calibrated.

## Decision brief (2026-12-31)

**Question 1. What is the source of the physical light and colour reference values?**
- *(a) Published, cited reference values (photometric or colorimetric sources, each with a citation).* Benefit: meets the done-when ("cited with their source"); defensible. Cost: someone must find and check the sources; **not verified here** — no source was looked up. Risk: a wrong citation would be worse than none.
- *(b) Keep the Bevy defaults and the current look.* Benefit: no work. Cost: the step-1 finding (colour effect too weak, 2026-10-25) stays. Risk: the Vivid default stays weak.
- *(c) Calibrate by eye against the project lead's judgement, with no citation.* Benefit: fast. Cost: fails the done-when. Risk: subjective.
- **Recommendation: (a)**, limited to a short list of values that the reference-surface test needs. Record each citation in the spec page next to the value.

**Question 2. How strong is the *Vivid* grade and how is *Natural* calibrated?** The look is a preset of tonemapper, post-saturation, contrast and ambient scale (`docs/src/roadmap/phase-8/M-0060.md:24`). **Recommendation:** raise the *Vivid* values in small steps, and judge each step on the shared reference views (OPTS-292). *Natural* is calibrated against the cited values from Q1. Owner preference is needed for the final strength; this is a taste call.

**Evidence:** `docs/src/roadmap/phase-8/M-0060.md:11,17,24` (tracing, the principle "reality as reference, Vivid default", the step-1 look setting).

**If the owner defers:** the current Vivid default stays (the step-1 review judged it too weak); the reference-surface test is not written.

**What the owner provides:** approval of the source list in Q1 (or a list of sources to use); the final *Vivid* strength by eye, on the reference views.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: Published values with a citation each, only those the test needs; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
- **Q2.** Decision 2027-01-02: Calibrate *Natural* to the cited values and raise *Vivid* in small steps on the shared views. The final strength stays the owner's taste; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
