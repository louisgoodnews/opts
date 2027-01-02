---
id: OPTS-289
type: task
title: "Accessibility audit leftovers: screen reader, gamepad and wheel checks"
status: backlog
resolution: null
priority: medium
severity: null
milestone: M-0071
epic: null
blocked_by: []
relates_to: []
commits: []
labels: []
created: 2026-12-31
updated: 2027-01-02
---

# OPTS-289: Accessibility audit leftovers: screen reader, gamepad and wheel checks
## Description

Open from the accessibility audit (M-0071; M-0083 also named). Done since: the HUD is in a layout matrix (M-0071), and language packs load from the user directory (M-0083).

Open:

- screen reader checks;
- hardware gamepad and wheel checks;
- the `Help` and `Menu` gamepad actions;
- text over pictures;
- the loading screen and the report dialog in the rule matrix (A9 to A12, section 5).

## Done when

- [ ] The screen reader checks are done and recorded.
- [ ] The hardware gamepad and wheel checks are done and recorded.
- [ ] The `Help` and `Menu` gamepad actions work.
- [ ] Rules A9 to A12 are checked: text over pictures, the loading screen and the report dialog.

## Decision brief (2026-12-31)

**Question 1.** Who performs the screen reader and the hardware gamepad and wheel checks, and with which equipment?
**Options:** (a) the owner or a tester with the hardware, using a written checklist; (b) an external accessibility review; (c) drop the hardware checks and rely on keyboard checks only.
**Recommendation: (a)**, on the same machine as OPTS-288, so one session covers both. Option (c) leaves the gamepad path unverified although a gamepad is used in task 4 of the usability protocol.
**If deferred:** the checks stay open; keyboard-only behaviour is the only verified path.
**Owner provides:** a screen reader installation and a gamepad and a wheel; a tester.

**Question 2.** The `Help` and `Menu` gamepad actions do not yet work.
**Recommendation:** implement them through the existing action registry (the same path as keyboard bindings, `crates/opts-game/src/vehicle_keys.rs`, per OPTS-049's evidence). **Risk:** the gamepad mapping is tied to Q1 of OPTS-285 (where gamepad rebinding belongs). Do Q2 after that decision.

**Question 3.** Rules A9 to A12 (text over pictures, loading screen, report dialog).
- A9 (colour pairs below the text threshold) is already "accepted for now" in `docs/src/roadmap/phase-9/accessibility-audit.md:83`.
- **Recommendation:** keep A9 accepted, with its recorded reason, unless OPTS-286 Q2 (light high-contrast variant) is built. A10 to A12 need a screenshot check, which needs a running game.

**Evidence:** `docs/planning/BOARD.md:296` (status and the two "done since" items, verified in the board text only); `docs/src/roadmap/phase-9/accessibility-audit.md:83`.

**If the owner defers:** the gamepad Help and Menu actions stay broken for gamepad-only users; A10 to A12 stay unchecked.

**Owner provides:** equipment and a tester (Q1); a decision on the OPTS-285 question (Q2); acceptance of A9 (Q3).

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: A tester with the hardware uses a written checklist, on the machine of OPTS-288; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
- **Q2.** Decision 2027-01-02: Through the action registry, in the M-0035 work; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
- **Q3.** Decision 2027-01-02: A9 stays accepted until OPTS-286 Q2 is built; A10 to A12 need screenshots; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
