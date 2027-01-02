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

## Anima event contract review (2027-01-02)

Master tree endpoint ref `0340e24d62262406f695afaf2c5dada10fea0e61`; PR #65 verified merged. Evidence: [ADR-0061](../../../src/adr/0061-anima-language.md), [Anima part 4](../../../src/anima/04-time-and-rules.md), `crates/opts-script-lang/src/vm/runtime.rs`, `check/host.rs`, `vm/compile/host.rs`.

- Anima deliberately has no await keyword. Sequences, wait, wait until, Async.request and within are the existing language constructs. Do not introduce await syntax from the platform discussion examples. Direct event waiting needs a reviewed specification compatible with these constructs; condition polling is not necessarily equivalent to observing an event occurrence.
- Part 4 sections 4.1–4.5 specify atomic turns, simulation-time waits, deterministic sequence order, cancellation, save continuation, typed emit/on, next-tick delivery, and rollback of emitted events on faults. Ordinary reactions cannot wait (A431). Preserve these semantics; canonical event publication must occur only after a successful authoritative commit, with Anima delivery in the next tick. Questions remain distinct from facts.
- Runtime currently exposes spawn/tick, copies state before execution, commits buffered SetLit/Print commands on success, counts instructions and disables repeated faulty handlers. It does not expose a general event subscription or resumable sequence API in this file. Reuse this VM rather than introduce a second runtime (ADR-0061).
- Static checker host Item/Sig catalogue is explicitly a stand-in for OPTS-223 per-object manifest; VM compiler host supports context step/dt and object name/lit only, with vehicle/person host support deferred to OPTS-246. A public type registry should build on the existing manifest contract, not duplicate it.
- Proposed first slice: existing traffic arrival fact, immutable typed envelope, successful commit boundary, next-tick adapter, deterministic ordering test, no direct script await syntax in first slice. Follow with Anima host integration after OPTS-255/258 and host contract reconciliation. Specify event registration versus delivery races, timeout precedence, unload cleanup and checkpointed pending waits before implementing event waits.

No source changes or tests; this is a targeted evidence pass, not a complete architecture audit. Existing ticket status unchanged; generated views not edited.
