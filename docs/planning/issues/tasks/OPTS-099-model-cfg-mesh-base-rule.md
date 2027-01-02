---
id: OPTS-099
type: task
title: "Settle the base folder of `[mesh]` in model.cfg"
status: done
resolution: completed
priority: high
severity: major
milestone: null
epic: null
blocked_by: []
relates_to: []
commits: [c0a3b88e, defb3a98, 65be9f4a]
labels: []
created: 2026-11-27
updated: 2027-01-02
---

# OPTS-099: Settle the base folder of `[mesh]` in model.cfg

| Field | Value |
| :--- | :--- |
| **Issue** | OPTS-099 (knowledge hub strategy, 2026-11-27) |
| **Severity** | major (decides which mesh files load for every vehicle) |
| **Milestone** | none yet; to be assigned by the owner |
| **Status** | done: rule counted in report 05 and stated in the spec and the doc comments (`defb3a98`, `65be9f4a`); Q-R01 stays open, needs a game run |

## Verdict (2026-11-29)

Rule: the config's own folder when it resolves every mesh; otherwise the vehicle's `model\` folder when it resolves strictly more; ties go to the config folder. The install root is never a base. This is what `opts-mesh-dir` (`mesh_base_dir`) already does, so the spec was the part that was wrong.

Evidence: [`docs/dev/research/iss099-mesh-base-2026-11-29.md`](../../../dev/research/iss099-mesh-base-2026-11-29.md). 352,723 references in 2,401 configs: the rule resolves 98.8 %, config folder alone 94.5 %, `model\` alone 98.5 %. 16 of 505 vehicle folders disagree. The two named counter-examples (Studio Polygon Lite, MB C2 BVG) resolve from `model\` (99.8 % and 99.9 %), so they are the `model\` side of the rule. `model_cfg.md` line 104 is corrected to the rule.

Still open: the in-game mutation check (Q-R01) and whether OMSI breaks ties toward the config folder. Those need a game run. The code is not changed here.

## Problem

`docs/src/formats/text/vehicles/model_cfg.md` line 104 says the `[mesh]` path is relative to the vehicle's `model\` directory, "not to the folder of the `model.cfg`". It gives two reasons: Studio Polygon Lite keeps its configs in `Model/Configuration Files/<variant>/`, and the MB C2 BVG AI variants keep theirs in `Model/` subfolders.

The reference scan (`docs/knowledge/reports/04-reference-graph.md`, relation table and Code-vs-spec row 1) finds that 742,971 of 762,455 meshes (97.4 %) resolve from the config's own folder, and 32,421 (4.3 %) from `model\`. Those two shares add up to more than 100 %, so the rule is not settled by these counts. The code in `crates/opts-mesh-dir/src/lib.rs` defaults to the config folder and tries `model\` when that resolves more meshes. Q-R01 in report 04 is open and rated 🔴 High.

## Goal

One `[mesh]` base rule, confirmed for each named family and for the rest of the install, stated the same way in the spec, the code's doc comment and the reports.

## Next

1. Count `[mesh]` resolution per config for the two named families (Studio Polygon Lite, MB C2 BVG) and for all other configs, under the config folder and under `model\`. Record the table in a new report (report 05 or the next free number). Do not edit the frozen body of report 04.
2. If the counts do not separate the rules, run the mutation test in report 04 Q-R01 (move one `.o3d` and observe). This is an in-game observation, allowed by ADR-0002 §1.
3. Update `model_cfg.md` line 104 with the confirmed rule and its tag (`[C]` or `[M]`).
4. Make the doc comment of `model_mesh_dir` in `opts-mesh-dir` say the same thing. A code change follows the project's sequential build rule.
5. Close Q-R01 in the new report, or mark it open with the counts that remain.

## Done when

- The per-family counts are recorded in a new report under `docs/knowledge/reports/`, with the scan command.
- `model_cfg.md` line 104 states one rule, tagged, and cites the report.
- The doc comment in `opts-mesh-dir` matches that rule (a reviewer compares them).
- Q-R01 is closed with its evidence, or stays open with a blocking label and its remaining count.

## Research (2026-12-24)

[Research note](../../../dev/research/iss099-2026-12-24.md). The code in `mesh_base_dir` implements the verdict rule. The doc comments of `model_mesh_dir` and `mesh_base_dir` do not state it, and Q-R01 stays open until the in-game check.

## Decision brief (2026-12-31)

### Q1. Is the count-based rule enough, or run the in-game check (Q-R01)?

The verdict (line 30) is recorded and the counts are in `docs/dev/research/iss099-mesh-base-2026-11-29.md`: the rule resolves 98.8 % of 352,723 references in 2,401 configs (ticket line 32). The in-game check asks whether OMSI prefers the config folder on a tie, and it stays open (line 34).

Options:
- (a) Accept the count-based rule as [C] and leave the in-game check open, with the remaining 1.2 % named. Benefit: the rule is settled for the loader. Cost: a tie rule stays unknown. Risk: low, since 16 of 505 folders disagree and ties are rare.
- (b) Run the in-game mutation (move one `.o3d`, observe). Benefit: settles the tie rule. Cost: a game run; ADR-0002 allows it. Risk: low.

Recommendation: (a) now; (b) only if a tie case appears in practice.

Owner provides: the choice. For (b), a game run.

### Q2. The doc comment of `model_mesh_dir` must state the rule (ticket Next 4).

The research says the doc comments of `model_mesh_dir` and `mesh_base_dir` do not state the rule (ticket research). `crates/opts-mesh-dir/src/lib.rs` holds the code (verified present). Options: (a) update the doc comment to the verdict (benefit: spec and code agree; cost: a code-comment change that needs the sequential build rule, CLAUDE.md §4); (b) leave the comment and note the spec as the source. Recommendation: (a).

Owner provides: a yes to (a).

### Q3. The 1.2 % that resolve under neither base.

Options: (a) record them as dangling for OMSI too (no rule found); (b) look for a third base. Recommendation: (a), with the count, since the counter-examples already use the two bases.

If the owner defers: the spec line 104 stays as it is (it is already correct), and the doc comment is out of date.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: Accept the count-based rule as `[C]`; the in-game tie check stays open; see [0095](../../../decisions/0095-owner-decisions-2027-01-02-formats-and-evidence.md).
- **Q2.** Decision 2027-01-02: The doc comment states the rule; see [0095](../../../decisions/0095-owner-decisions-2027-01-02-formats-and-evidence.md).
- **Q3.** Decision 2027-01-02: Record the 1.2 % as dangling, with the count; whether OMSI finds them is ❓; see [0095](../../../decisions/0095-owner-decisions-2027-01-02-formats-and-evidence.md).

## Completion (2027-01-02)

2027-01-02 swarm b04: done.

- [x] Per-family counts and the scan command: [report 05](../../../knowledge/reports/05-mesh-base.md) (`defb3a98`). The scan scripts of 2026-11-29 are not committed; the report says so.
- [x] `model_cfg.md`, row `[mesh]`, states the rule, tagged `[C]`, and cites report 05 (`defb3a98`).
- [x] The doc comments of `opts-mesh-dir` state the same rule (`65be9f4a`).
- [x] Q-R01 stays open with its label (blocked: needs a game run) and the remaining count, 4,189 references (report 05).
