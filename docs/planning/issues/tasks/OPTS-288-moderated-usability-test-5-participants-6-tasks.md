---
id: OPTS-288
type: task
title: "Moderated usability test: 5 participants, 6 tasks"
status: backlog
resolution: null
priority: high
severity: null
milestone: M-0065
epic: null
blocked_by: []
relates_to: []
commits: []
labels: []
created: 2026-12-31
updated: 2027-01-02
---

# OPTS-288: Moderated usability test: 5 participants, 6 tasks
## Description

Run the moderated usability test with 5 participants and 6 tasks (M-0065). The protocol is written: `docs/src/meta/usability-test-protocol.md`.

The test needs people. The acceptance criterion of M-0065 is unmet until it is done.

## Done when

- [ ] Five participants have done the six tasks of the protocol.
- [ ] The results are recorded, and the M-0065 acceptance criterion is checked.

## Decision brief (2026-12-31)

**Question 1.** Who recruits and moderates the five participants, and where do the sessions run?

**Options**
1. *In person, on a lab machine with a fresh configuration.* Benefit: the protocol's "empty XDG config" first start is controlled. Cost: a room, a moderator, a lab machine. Risk: small sample, lab bias.
2. *Remote, on the participant's own machine.* Benefit: real setup. Cost: the fresh-config rule is harder to enforce; recording consent must be handled remotely. Risk: environment differences.
3. *Postpone until after the Phase 9 acceptance work.* Benefit: time. Cost: M-0065's acceptance criterion stays unmet. Risk: more UI changes before the test.

**Evidence**
- `docs/src/meta/usability-test-protocol.md` (status line): "Protocol ready; no sessions have been run"; the acceptance criterion (at least 4 of 5 complete every task without help) "is not met until a human moderator runs the sessions".
- Same file, section 2: participants must include at least 2 people who have never used OPTS or OMSI, at least 1 simulator driver, and at least 1 keyboard or gamepad user; **not** project contributors; recordings only with written consent; an OMSI installation is needed for tasks 2 to 6.
- `docs/planning/BOARD.md:295` (M-0065 line): priority shown as high.

**Recommendation: option 1**, with a lab machine, if a room and a moderator are available in the next milestone. Otherwise option 2 with a written consent form.

**If the owner defers:** M-0065 stays unmet and nothing can be quoted as evidence of usability (the protocol says so explicitly).

**What the owner provides:** a moderator; five recruited participants meeting the criteria above; a consent form approved by the owner; a lab machine or a decision to use remote sessions; an OMSI installation for tasks 2 to 6 (the owner's or the lab's; no OMSI assets are recorded in the repository).

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: In person on a lab machine; remote with written consent if that is not possible; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
