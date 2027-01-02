---
id: OPTS-366
type: task
title: "Validate canonical traffic event vertical slice"
status: blocked
resolution: null
priority: high
severity: null
milestone: M-0211
epic: null
blocked_by: [OPTS-365]
relates_to: []
commits: []
labels: []
created: 2027-01-02
updated: 2027-01-02
---

# OPTS-366: Validate canonical traffic event vertical slice

## Description

Coordinate M-0118 and existing event consumers. Evaluate TrafficEvent::ArrivedAtStop as the first slice; retain existing behavior and use a Bevy-independent public event contract.

Coordination: [GitHub #62](https://github.com/louisgoodnews/opts/issues/62), [platform reports PR #60](https://github.com/louisgoodnews/opts/pull/60). Milestone M-0211 assigned; all-branch ID check done 2027-01-02 (P-003 review: ADR GO WITH CHANGES, applied).

## Done when

- [ ] One `ArrivedAtStop` per stop occurrence; zero dwell keeps arrival before departure across substeps
- [ ] Identical inputs produce identical ordered records; `dt <= 0` produces none
- [ ] Two independent readers see the same records; a lagging reader gets `Gap`; late readers start at the tail
- [ ] A reset or `replace_graph` starts a new epoch; identities never repeat
- [ ] No reentrant publication; a no-op transition publishes nothing
- [ ] Headless producer and Bevy adapter observe the same records
- [ ] Scheduled, incident (sentinel), foreign-agent and early-return behaviour unchanged
- [ ] Regression test fails on the parent commit; local CI and planning checks pass
- [ ] Starts only after ADR-0062 is accepted by the owner and OPTS-365 is done (GO/NO-GO: NO-GO until then)

## Resolution

Pending.

## Proposed implementation contract (2027-01-02)

Based on OPTS-365 evidence at master `badde6d11a747cca9d47f901e21775a40adca080`. M-0118 is research/design only; do not assign implementation to it. Coordinate M-0102/M-0098/M-0115 and obtain implementation milestone before Ready. Existing event-system.md is an unapproved proposal: retain fan-out and diagnostics, reconcile frame-based Bevy ownership with headless tick-based contract through reviewed design/ADR if boundary changes.

### Scope

Reuse TrafficWorld arrival detection and existing TrafficEvent. Introduce the smallest typed immutable arrival record and single-owner publication/fan-out boundary; preserve scheduled traffic and incident consumers and their batch timing. Capture substep provenance at emission or completed substep, never reconstruct from presentation or time-of-day. Specify stable identity scope and deterministic ordering for identical input/substep streams; do not claim render-cadence independence before scheduler migration. No new crate without boundary approval. No full scheduler, persistence, Anima syntax, OMSI trigger migration or global identity overhaul in this slice.

### Additional acceptance criteria (proposed)

- [ ] Synthetic fixture proves one arrival per stop occurrence and arrival before departure at zero dwell, including multiple substeps.
- [ ] Identical initial state and inputs/substep sequence produce identical ordered records; distinguish local substep order from future global tick.
- [ ] Two independent readers receive the same immutable record; neither drains the other's view. Explicit bounded retention/overflow behavior; no silent loss.
- [ ] Existing scheduled and incident consumers retain behavior, including sentinel destinations and foreign agents; early return preserves buffered events.
- [ ] Headless test uses same producer/record contract as Bevy adapter; no graphics dependency in public contract.
- [ ] Rejected or uncommitted changes do not publish success facts; if command handling is outside slice, test relevant arrival transition and document deferred command test rather than claim coverage.
- [ ] Regression test fails on parent for newly introduced behavior, passes on implementation; local CI and planning checks pass.

Keep blocked until OPTS-365 review, milestone intake and ID uniqueness checks. No implementation or test execution in this documentation change.
