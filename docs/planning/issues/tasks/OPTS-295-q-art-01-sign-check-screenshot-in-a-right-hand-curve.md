---
id: OPTS-295
type: task
title: "Q-ART-01 sign check: screenshot in a right-hand curve"
status: backlog
resolution: null
priority: medium
severity: null
milestone: M-0053
epic: null
blocked_by: []
relates_to: []
commits: []
labels: []
created: 2026-12-31
updated: 2027-01-02
---

# OPTS-295: Q-ART-01 sign check: screenshot in a right-hand curve
## Description

Owner decision of 2026-11-17 (`03a9306e`): the published `articulation_<k>_alpha` is counter-clockwise positive. In a right-hand curve alpha is positive, so the bellows turn with the follower body. The simulation's joint angle stays clockwise, and the rail consists are flipped too.

Open: the comparison with OMSI needs a person with OMSI.

## Done when

- [ ] A screenshot in a right-hand curve is compared with OMSI by a person who has OMSI.
- [ ] The result is recorded in the issue: the sign is confirmed, or the decision is reopened.

## Decision brief (2026-12-31)

**Question 1. Does the published `articulation_<k>_alpha` sign match OMSI in a right-hand curve?**

**Status of the decision.** The owner decided on 2026-11-17 that the published alpha is counter-clockwise positive, so a right-hand curve gives alpha > 0 and the bellows turn with the follower body. The OPTS side is pinned by a test (`published_alpha_is_positive_in_a_right_hand_curve_and_negative_in_a_left_hand_one`, cited in `docs/src/roadmap/phase-4/M-0053.md:46`). What OMSI does is still open.

**Options**
1. *Compare one screenshot in a right-hand curve with OMSI (and the beta sign, Q-ART-02, in the same run).* Benefit: closes both questions with one session. Cost: a person with OMSI and a running game. Risk: if OMSI differs, the decision is reopened, which is the point.
2. *Accept the 2026-11-17 decision without an OMSI check.* Benefit: no work. Cost: Q-ART-01 stays formally open. Risk: the bellows may turn the wrong way in the real game.
3. *Reopen the decision now.* Benefit: none without evidence. Cost: churn. Risk: high.

**Recommendation: option 1**, run as one check covering alpha and beta. The articulated bus named in `docs/planning/BOARD.md:113` is a suitable vehicle.

**If the owner defers:** the sign stays as decided; the bellows may be wrong in OMSI's eyes; the questions stay open.

**What the owner provides:** a person with OMSI to take the screenshot in a right-hand curve (and, if possible, a left-hand one); the result is recorded in the issue.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: The sign of 2026-11-17 stays; one OMSI screenshot checks alpha and beta together; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
