# 0062: Editor S1 starts now; the world loader stays in `opts-world-load`

| Field | Value |
| :--- | :--- |
| **Status** | decided (decisions 1 and 2); decision 3 pending |
| **Date** | 2026-12-09 |
| **Decided by** | owner, relayed by the coordinator |
| **Scope** | [M-0051](../src/roadmap/phase-6/M-0051.md) (editor S1), [M-0046](../src/roadmap/phase-4/M-0046.md) and [OPTS-069](../planning/issues/tasks/OPTS-069-world-loader-home-in-opts-bevy.md) |

## Context

[ADR-0060](../src/adr/0060-editor-implementation-decisions.md) §4 starts the first editor slice (S1)
after the current Phase 12 work. The M-0046 Phase A inventory
([`m0046-phase-a-inventory.md`](../dev/m0046-phase-a-inventory.md)) found that the world loader was
already moved by OPTS-064 into the crate `opts-world-load`, not into `opts-bevy` as M-0046 says. Its
target crate, and where the reporting modal goes, were open owner decisions (OPTS-069, items 1 and 2).

## Decision

1. **S1 starts now.** The owner lifts the wait for Phase 12 in ADR-0060 §4. Sprint 1 build work (the
   native tile types, the one-tile importer, the `opts-edit` skeleton) proceeds on `agent/editor-sprint1`.
2. **The loader's home is `opts-world-load`** (OPTS-069, item 1). M-0046's target text ("into
   `opts-bevy`") is replaced by this decision. A later move into `opts-bevy` is not planned.
3. **Open: the target of the reporting modal** (OPTS-069, item 2). The owner suggested a crate named
   `opts-helpers`. No such crate exists, and this record does not create one. It needs a layer
   decision first (which layer, which dependencies, and whether `opts-gui` is the right home).
   `opts-bevy` keeps its `opts-gui` dependency until that decision is made.

## Options considered

* Decision 2: keep the loader in `opts-world-load` (chosen; it exists, it is tested, and the consumers
  already import it), or move it into `opts-bevy` (more work, and it would pull the loader's Bevy
  surface into a crate that is being split).
* Decision 3: create `opts-helpers` now (rejected: a crate without a layer decision repeats the
  problem of an unplaced crate), or defer to a layer decision (chosen).

## Consequences

* M-0046's Phase B move target is `opts-world-load`; its objective text needs the same change when
  M-0046 is next edited.
* ADR-0060 §4 is amended by decision 1 above; its text now carries a pointer here.
* The reporting modal stays where it is, and `opts-bevy` keeps `opts-gui`, until decision 3 is taken.
