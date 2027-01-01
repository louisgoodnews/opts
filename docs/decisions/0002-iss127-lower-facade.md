# 0002: OPTS-127 uses a lower facade crate, decision 1 amended once

| Field | Value |
| :--- | :--- |
| **Status** | decided |
| **Date** | 2026-11-30 |
| **Decided by** | owner (chose option a in the question on the facade cycle) |
| **Scope** | OPTS-127, rule 4 of the crate graph |

## Context
Decision 1 says the rule-4 list of crates that declare `bevy` directly does not grow. The facade rule (decision 2) says only `opts-bevy` imports Bevy. The ten leaf crates that `opts-bevy` depends on cannot import through it without a cycle.

## Options
a. A lower facade crate `opts-bevy-core` that declares `bevy` directly. Adds one crate to the list.
b. Leaves keep `bevy` directly until the split. Grows nothing, leaves the list longer.

## Decision
Option a. Decision 1 is amended once to name `opts-bevy-core` as the only addition. Stage 1 (the ten leaves) and stages 2 and 3 (the other 15 crates) were done through `opts-bevy`, which the owner allowed.

## Consequences
The rule-4 list is four exempt crates plus `opts-bevy-core`. The rule text in `docs/src/architecture/crate-graph.md` is not changed until the exempt crates stop declaring `bevy`.
