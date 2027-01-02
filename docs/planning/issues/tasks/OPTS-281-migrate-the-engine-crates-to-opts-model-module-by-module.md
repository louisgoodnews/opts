---
id: OPTS-281
type: task
title: "Migrate the engine crates to opts-model, module by module"
status: backlog
resolution: null
priority: high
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

# OPTS-281: Migrate the engine crates to opts-model, module by module
## Description

Follow-up of Phase 13 (a refactor). The Phase 13 crates exist since 2026-10-19; see the Phase 13 roadmap page. Not started, and no milestone yet.

## Done when

- [ ] The engine crates that still have to move are listed, module by module.
- [ ] Each moved module keeps its tests green.

## Decision brief (2026-12-31)

**Question 1.** In which order should the engine crates move from the `opts-core` facade to `opts-model`, and does the ticket need a milestone?

**Options**
1. *Module by module, smallest first* (`opts-catalogue` first, as the phase plan suggests). Benefit: a pattern is proven on a small crate. Cost: several milestones; the ratchet has to be kept green. Risk: low per step.
2. *One large migration.* Benefit: one change. Cost: large, hard to review, high merge-conflict risk. Risk: high.
3. *Keep the facade indefinitely.* Benefit: no work. Cost: the phase-13 goal (no engine crate depends on `opts-omsi`) is not met. Risk: the legacy OMSI types spread further.

**Evidence**
- `docs/src/roadmap/phase-13/README.md:5`: the consumer migration "has not started"; the engine crates still reach OMSI types through `opts-core`.
- `docs/src/roadmap/phase-13/README.md:43`: order is free; `opts-catalogue` is the smallest and a good first trial; the final facade removal has no milestone.
- `docs/src/roadmap/README.md:28`: Phase 13 is "partly delivered".
- `docs/src/roadmap/phase-13/README.md:34`: a ratchet file tracks current uses of `opts-omsi`.
- `OPTS-281` front matter: `milestone: null`.

**Recommendation: option 1.** Assign a milestone (for example, the phase-13 "consumer migration" item) and start with `opts-catalogue`.

**If the owner defers:** the facade stays. `opts-core` keeps re-exporting; the ratchet keeps the count from growing. No functional risk.

**What the owner provides:** approval of the order and a milestone number; a decision on whether GitHub issue #6 (linked in the phase page) is the tracker.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: Module by module, `opts-catalogue` first. The milestone stays with the owner; see [0098](../../../decisions/0098-owner-decisions-2027-01-02-crates-gates-and-process.md).
