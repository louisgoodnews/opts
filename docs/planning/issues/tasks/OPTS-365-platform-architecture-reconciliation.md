---
id: OPTS-365
type: task
title: "Reconcile platform architecture contracts with existing decisions"
status: backlog
resolution: null
priority: critical
severity: null
milestone: null
epic: null
blocked_by: []
relates_to: [OPTS-191]
commits: []
labels: []
created: 2027-01-02
updated: 2027-01-02
---

# OPTS-365: Reconcile platform architecture contracts with existing decisions

## Description

Inventory all eleven contracts against a pinned master commit, current ADRs, source ownership, dependencies and tests. Reconcile M-0118, ADR-0005 and later boundary decisions, 0070/0071/0096 and existing OPTS tasks. Do not introduce new crates or change code.

Coordination: [GitHub #61](https://github.com/louisgoodnews/opts/issues/61), [platform reports PR #60](https://github.com/louisgoodnews/opts/pull/60). Milestone assignment and all-branch ID collision check pending before Ready.

## Done when

- [ ] Evidence matrix covers all eleven contracts and distinguishes verified code from design
- [ ] Existing task overlaps and milestone assignments are resolved; proposed ADR changes are reviewed

## Resolution

Pending.

## Evidence pass 2027-01-02

Master ref reported by tree endpoint: `8b971408931ba3d82f96701e1a5d0e184ce72e9a` (reports PR #60 merged). Inspected existing ticket bodies:

- OPTS-191 is done for the accepted replay format decision only; implementation belongs to M-0184. OPTS-368 must coordinate that milestone, not reopen the completed decision task.
- OPTS-217 is completed research under M-0202; reuse its runtime integration research.
- OPTS-255 and OPTS-258 are blocked specification tasks under M-0208, with deferred grammar/error-code review findings under decision 0097. Existing Anima types, events, sequences, rules and connections must be reconciled before public event await syntax or host bindings are changed. OPTS-367 must not bypass these blockers.
- OPTS-269 is backlog under M-0210; modular parts already carry Anima types, and decision 0097 chooses joint/part names for addressing. Reuse this contract for technical components.
- OPTS-285 is in progress under M-0063; decision 0099 specifies time scale 0–60 with a stability test. Scheduler work must preserve the existing control interface and not duplicate the settings task.

Candidate milestone alignment: OPTS-366 with M-0118 subject to research/implementation boundary review; OPTS-367 with M-0208; OPTS-368 with M-0184. Not yet assigned in frontmatter pending full intake review. No source changes, tests or complete inventory claimed. Ticket remains backlog pending PR #65 planning generation, all-branch ID verification and CI.
