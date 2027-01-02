---
id: OPTS-286
type: task
title: "M-0061 leftovers: UI scale suggestion, light high-contrast, loading capture"
status: backlog
resolution: null
priority: low
severity: null
milestone: M-0061
epic: null
blocked_by: []
relates_to: []
commits: []
labels: []
created: 2026-12-31
updated: 2027-01-02
---

# OPTS-286: M-0061 leftovers: UI scale suggestion, light high-contrast, loading capture
## Description

Open from M-0061 part A:

- a first-run UI scale suggestion from the display;
- a light high-contrast variant;
- remove the interim `MinTextSize` clamp when the screens migrate;
- loading-screen capture through the control protocol (black on the baseline too).

Colour-blind simulation in the contrast test is done in M-0065.

## Done when

- [ ] The first-run UI scale suggestion from the display exists, or is dropped with a reason.
- [ ] The light high-contrast variant exists, or is dropped with a reason.
- [ ] The interim `MinTextSize` clamp is removed when the screens have migrated.
- [ ] Loading-screen capture works through the control protocol.

## Decision brief (2026-12-31)

Four open items from M-0061 part A. Each needs a build-or-drop decision.

**Q1. First-run UI scale suggestion from the display.**
- *Build it:* benefit, a better first start on high-DPI screens; cost, per-OS display-scale reads (not checked here, **unverified** which platform APIs the crates already use); risk, wrong suggestion on multi-monitor setups.
- *Drop with a written reason:* benefit, no new platform code; cost, one first-run weakness stays; risk, low.
- **Recommendation:** drop with a reason unless the display scale is already readable on all three systems. The item lets the ticket close either way (its done-when accepts "dropped with a reason").

**Q2. Light high-contrast variant.**
- *Build it:* the accessibility audit finds 72 of 4,050 colour pairs below the text threshold, mostly on the Light surfaces (`docs/src/roadmap/phase-9/accessibility-audit.md:83`, finding A9, "accepted for now"). A light high-contrast variant is the direct remedy.
- *Drop:* accepts the A9 gaps; the reason would have to be recorded.
- **Recommendation:** build it; it addresses an open finding, not a wish.

**Q3. Remove the interim `MinTextSize` clamp.** Not a choice now: the clamp (`clamp_text_size`) is removed when the screens migrate (`docs/src/architecture/gui-design-system.md:187`). **Recommendation:** leave it until the screen migration milestones are done; record that in the ticket.

**Q4. Loading-screen capture through the control protocol.** **Recommendation:** build it. The visual A/B harness `scripts/visual-ab.sh` (OPTS-292) already drives screenshots through the protocol; a loading-screen capture needs the same route. Black output on the baseline (noted in the ticket) is a known issue that the capture would help to diagnose.

**If the owner defers:** the clamp stays (harmless, 12 px floor); A9 stays accepted; no loading-screen capture for visual review.

**What the owner provides:** a build/drop choice for Q1 and Q2; confirmation that A9 remains accepted if Q2 is dropped.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: Drop it, unless the display scale is readable on all three systems; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
- **Q2.** Decision 2027-01-02: Build the light high-contrast variant; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
- **Q3.** Decision 2027-01-02: The clamp stays until the screens have migrated; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
- **Q4.** Decision 2027-01-02: Build it on the route that `visual-ab.sh` uses; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
