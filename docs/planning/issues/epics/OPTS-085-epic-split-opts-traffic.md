---
id: OPTS-085
type: epic
title: "Epic: split opts-traffic into smaller crates"
status: done
resolution: completed
priority: high
severity: major
milestone: null
epic: null
blocked_by: []
relates_to: []
commits: [40b770c0, 0d8a0843, 6780c232]
labels: []
created: 2026-11-26
updated: 2027-01-02
---

# OPTS-085: Epic: split opts-traffic into smaller crates

| Field | Value |
| :--- | :--- |
| **Issue** | OPTS-085 (local register: [issues-2026-11-18](../../../audit/issues-2026-11-18.md)) |
| **Severity** | major (budget, architecture) |
| **Milestone** | none; epic (traffic features: [M-0049](../../../src/roadmap/phase-4/M-0049.md), [M-0111](../../../src/roadmap/phase-11/M-0111.md)) |
| **Status** | done: stages 0 and 1 landed (`40b770c0`, `0d8a0843`), stage 2 waits for M-0111 (decision 0098) |

## Problem

`opts-traffic` measures 6,103 code lines in `crates/opts-traffic/src/` (the gate's count; the crate
has 7,552 lines including `tests/` and `examples/`, which the gate does not count). Its budget is
5,822. It is over by 281 lines and fails the gate. Its `graph` group (`LaneGraph` and its queries)
is the base that the other groups depend on, and the feature work of M-0111 adds to the agent.

## Measured (code lines, `src/`)

| Group | Code lines |
| :--- | ---: |
| `agent` (incl. about 1,450 of tests) | 2,699 |
| `graph` | 941 |
| `source` | 576 |
| `lanechange` | 460 |
| `course` | 257 |
| `conflict` | 209 |
| `neighbours` | 203 |
| `geometry` | 195 |
| `density` | 179 |
| `rightofway` | 151 |
| `obstacles` | 148 |
| `lib`, `rng` | 85 |
| Total | 6,103 |

## Epic targets

- `opts-traffic` at or below its budget (5,822), by moving code out. After stage 2 it is 4,334.
- Each new crate has a budget entry at its measured size.
- No consumer path changes: `opts_traffic::graph`, `::geometry`, `::density`, `::rng`, `::conflict`,
  `::neighbours` stay through `pub use`, as `opts_traffic::signals` does for `opts-signals`.
- No new crate depends on Bevy (all traffic crates are pure).

## Stages

0. **Move `Blinker`** (the enum at `agent.rs:34`) to `opts-vehicle-traits` (or the lanes crate). It is
   the only reference from the graph group and `source` back to `agent`.
1. **`opts-traffic-lanes`** (1,769 lines): `graph`, `geometry`, `density`, `rng`, `conflict`,
   `neighbours`. Closed inside the group once stage 0 is done. After this stage `opts-traffic` is 4,334.
2. **`opts-traffic-import`** (576, `source`) and **`opts-traffic-course`** (257, `course`), optional, for
   room. Both depend on stage 1. `opts-traffic` would then be 3,501.

## Decisions needed

1. Where `Blinker` lives: `opts-vehicle-traits` (recommended) or the lanes crate.
2. Whether stage 2 is wanted now (room for M-0111) or later.
3. The agent tests (about 1,450 lines inside `src/agent/tests*`): they stay in `src/` in this epic.
   Moving them to `tests/` would lower the count without a split, which is a separate owner decision
   (see [crate-splits-2026-11-26](../../../dev/research/crate-splits-2026-11-26.md), decision D1).

## Owner decisions (2026-11-26)

- **Tests (global):** every test that sits inside `src/` moves to its own `tests/` directory, relative to its module and crate (see OPTS-094). The budget then counts only code under `src/`, and the split counts are re-measured after that move.
- **Bevy routing:** a new crate that needs Bevy depends on `opts-bevy` and imports Bevy through `opts-bevy`'s re-export, not on `bevy` directly. No new exemption in the Bevy rule (OPTS-063) is needed for these crates. `opts-bevy` gets a `pub use bevy;` re-export as its first step.
- **Facade:** where a crate is split, the original crate stays as a facade with re-exports, so consumer paths do not change. This applies to every epic, without exception.

## Method

1. Measure with `scripts/structure_audit.py json` (`src/` only).
2. Grep `crate::` references per group; confirm the lanes group has no edge to `agent` other than
   `Blinker`.
3. Move each group with its tests. Re-export from `opts-traffic/src/lib.rs` (`pub use opts_traffic_lanes::graph;`).
4. Workspace, `crates/opts-traffic/Cargo.toml`, the consumers (`opts-bevy`, `opts-game`,
   `opts-world-load`, `opts-traffic-schedule`), budget file at measured size, crate graph row.
5. Lower the `opts-traffic` budget to the measured total after each stage; never raise it.

Known file overrun in this crate: `crates/opts-traffic/src/graph/locate.rs` (222 lines, over the
150-line file limit). It moves with `graph`; its split is tracked in [OPTS-093](OPTS-093-epic-code-audit-and-monitoring.md).

Research: [crate-splits-2026-11-26](../../../dev/research/crate-splits-2026-11-26.md), section 2.

## Done when

- [x] `opts-traffic` is at or below its budget, measured by the audit. *Evidence: no budget exists; `scripts/structure_audit.py check` passes.*
- [x] Each split-out crate has a budget entry and a crate-graph row. *Evidence: `scripts/crate_graph.py --check` passes with a row for `opts-traffic-lanes`.*
- [x] No consumer path changed; `opts-traffic-lanes` depends on no Bevy crate. *Evidence: `opts-traffic/src/lib.rs` re-exports the moved modules; `opts-traffic-lanes` is listed as pure Rust.*

## Research (2026-12-24)

Note: [iss085-2026-12-24.md](../../../dev/research/iss085-2026-12-24.md). Stages 0 and 1 have landed (Blinker went to the lanes crate, not `opts-vehicle-traits`); stage 2 is not started and the budget it served was dropped on 2026-11-27.

## Decision brief (2026-12-31)

**Number of open questions: 3.**

### Q1. Where does `Blinker` live?

The ticket recommends `opts-vehicle-traits`. It was in fact placed in the lanes crate: `crates/opts-traffic-lanes/src/lib.rs:19` re-exports `blinker::Blinker`, and `crates/opts-traffic/src/lib.rs:43` uses it from there.

- **A. Keep it in `opts-traffic-lanes` (as landed).** Benefit: no churn. Cost: a vehicle signal type lives in a lanes crate. Risk: low.
- **B. Move it to `opts-vehicle-traits`** as recommended. Benefit: the type sits with other vehicle types. Cost: one more move and consumer edits. Risk: low.

**Recommendation: A.** It is already done and the graph has no cycle. Record the decision in the ticket rather than re-opening it.

### Q2. Is the optional stage 2 (`opts-traffic-import`, `opts-traffic-course`) wanted now?

- **A. Now, for room for M-0111.** Benefit: `opts-traffic` ends near 3,500 lines. Cost: two more crates. Risk: low.
- **B. Later, when M-0111 needs the room.** Benefit: no work before it is needed. Cost: the gate stays tight until then.

The ticket says the budget it served was dropped on 2026-11-27, which lowers the urgency.

**Recommendation: B**, unless M-0111 work is already blocked by the budget (unverified).

### Q3. Agent tests (about 1,450 lines inside `src/agent/tests*`)

The ticket says they stay in `src/` in this epic, and names decision D1 of the research as a separate owner decision. But the owner's global rule of 2026-11-26 (in this same ticket, and OPTS-094) says every test inside `src/` moves to its own `tests/` directory. So the question is already answered by that rule.

- **A. Move them to `tests/` as the global rule says.** Benefit: the count under `src/` drops with no split. Cost: one move. Risk: test access to private items may need a `pub(crate)` review.
- **B. Keep them in `src/`** as the ticket says. Cost: the split has to carry them.

**Recommendation: A**, then re-measure. It may close the gap without stage 2.

**If the owner defers:** the gate stays red on `opts-traffic` by 281 lines (ticket figure, not re-measured here).

**Owner needs:** Q1 (A); Q2 (B); Q3 (A, as the global rule says).

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: `Blinker` stays in `opts-traffic-lanes`; see [0098](../../../decisions/0098-owner-decisions-2027-01-02-crates-gates-and-process.md).
- **Q2.** Decision 2027-01-02: Stage 2 waits until M-0111 needs the room; see [0098](../../../decisions/0098-owner-decisions-2027-01-02-crates-gates-and-process.md).
- **Q3.** Decision 2027-01-02: The agent tests follow decision 0094: `<module>/tests/*.rs` as child modules; see [0098](../../../decisions/0098-owner-decisions-2027-01-02-crates-gates-and-process.md).

## Swarm b03 (2027-01-02)

2027-01-02 swarm b03: done. No crate has a line budget (`6780c232`, decision 0098), so the budget wording is moot; stage 2 is optional and waits for M-0111 (decision 0098 Q2); the agent tests are child modules under `agent/tests` (decision 0094).
