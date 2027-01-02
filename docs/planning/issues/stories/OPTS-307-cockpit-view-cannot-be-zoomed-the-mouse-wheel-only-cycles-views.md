---
id: OPTS-307
type: story
title: "Cockpit view cannot be zoomed: the mouse wheel only cycles views"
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
updated: 2027-01-02
---

# OPTS-307: Cockpit view cannot be zoomed: the mouse wheel only cycles views
## Description

Found on 2026-12-09 by the owner. In the cockpit view the mouse wheel should zoom, not switch views.

## Done when

- [ ] In the cockpit view the mouse wheel zooms.
- [ ] In the cockpit view the mouse wheel no longer cycles the views.

## Decision brief (2026-12-31)

No open question found in the ticket body. The two checkboxes state the wanted behaviour without an alternative.

Gaps the owner may want to settle before the work starts (not questions the ticket asks):

1. **Milestone.** The ticket has `milestone: null` and `epic: null`, so no plan holds it. Owner decides which milestone takes it, or that it stays untriaged.
2. **Where the wheel goes after zoom.** The ticket does not say whether view cycling moves to another key or input. Options: (a) keep cycling on a key (benefit: nothing lost; cost: a new binding to document); (b) drop cycling from the wheel only in cockpit view (benefit: smallest change; cost: cockpit users lose the shortcut). Recommendation: (b), since the ticket asks only for the cockpit view.

Evidence read: the wheel handler is `crates/opts-bevy/src/camera/mode/vehicle_views/input.rs:28-35`, which sums wheel notches and is registered in `crates/opts-bevy/src/camera/plugin.rs:61`. Zoom code in the cockpit view was not found by grep in this brief (unverified).

If the owner defers: the cockpit view keeps its current wheel behaviour, and the ticket remains backlog.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Open on 2027-01-02, not decided. Recommendation: The owner assigns a milestone; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
- **Q2.** Decision 2027-01-02: The wheel zooms in the cockpit view; it cycles views everywhere else; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).

## Decisions of 2027-01-02, round 2

Taken by the decision agent under the owner's advance authorisation, unless the line names the owner.

- **Q1.** Decision 2027-01-02: M-0109, the milestone that the commit names. See [0100](../../../decisions/0100-owner-decisions-round-2-2027-01-02.md). Follow-up: this ticket.
