---
id: OPTS-235
type: task
title: "Gate: commit tier without tests, run before each commit"
status: done
resolution: completed
priority: high
severity: null
milestone: null
epic: null
blocked_by: []
relates_to: []
commits: [ce3bcc24]
labels: []
created: 2026-12-27
updated: 2027-01-02
---

# OPTS-235: Gate: commit tier without tests, run before each commit

| Field | Value |
| :--- | :--- |
| **Priority** | P1 |
| **Milestone** | none |
| **Status** | done: `advance` runs the commit tier (`ce3bcc24`, `scripts/prflow/gate.py`), the merge gate is unchanged, warm timing measured. |
| **Area** | CI tooling (`scripts/local_ci.py`, `scripts/pre-commit`, `scripts/prflow/`) |
| **Source** | [gate optimisation research](../../../dev/research/gate-optimisation-2026-12-27.md), option D |

## Summary

A commit tier with the modules that do not run tests (10 to 50 and 70, as the pre-commit hook does) plus the test binaries of the changed crates (OPTS-232). `advance` uses it instead of `--fast`, which compiles nothing. The merge gate stays full on the exact commit.

## Acceptance criteria

- [x] (`scripts/prflow/gate.py`, `MODES["commit"]`) `advance` runs the commit tier; `--fast` is no longer used as a gate.
- [x] (`MODES["merge"]` is `--changed --strict`) The merge gate (`merge`) is unchanged in what it requires; the commit tier never decides a merge alone.
- [x] (close-out note) Measured per commit before and after, same change, in the hand-back.

## Decision brief (2026-12-31)

Two open questions.

### Q1. Does the owner accept the commit tier (option D) as the gate for `advance`?
- **a. Accept (recommended).** Benefit: commits run the pre-commit modules (10 to 50 and 70) in minutes, not the full run. Cost: a second tier to keep in step with the merge check. Risk: a commit can pass the commit tier and still fail the merge check; the merge check, which decides, still runs on the merged commit (`CLAUDE.md` section 4).
- **b. Keep `--fast` as the commit gate.** Benefit: no change. Cost: `--fast` compiles nothing, so commits pass unchecked. Risk: broken code reaches agent branches.
- **c. Accept the commit tier only for commits that touch no code.** Benefit: lowest risk. Cost: narrow. Risk: code commits stay unchecked before merge.
- **Evidence:** `scripts/local_ci.py:9-10` and `:50-51` (the `--tier commit` option exists); `scripts/prflow/README.md:48` says `advance` runs the commit tier. Unverified: I did not read the `advance` code itself, so I cannot confirm the wiring. The gate note asks this question at `docs/dev/research/gate-optimisation-2026-12-27.md:82`.
- **Defer:** the ticket stays in-progress. The README's stated behaviour applies in the meantime.
- **Owner needs:** a, b or c.

### Q2. What is the warm commit-tier timing? (acceptance, line 37)
- **Options:** the agent measures it under the build lock, before and after, and records the result in the hand-back (recommended). No owner decision is needed.
- **Risk:** machine load varies; the run must record the load (as OPTS-238 and OPTS-239 did).
- **Owner needs:** nothing, unless the owner wants the measurement on a quiet machine.

## Verification note (2027-01-02, branch `agent/verify-wave6`, origin/master `7865a60a`)

Still in-progress. Checked on master: `scripts/prflow/gate.py:73` makes `advance` run `--changed --tier commit`, and `scripts/local_ci.py:50` defines the `--tier` option (the decision brief's "unverified wiring" is now checked). Open: the acceptance "measured per commit before and after, same change" has no recorded timing; the warm commit-tier timing is still missing.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: Accept the commit tier as a check in worktrees; see [0098](../../../decisions/0098-owner-decisions-2027-01-02-crates-gates-and-process.md).
- **Q2.** Decision 2027-01-02: An agent measures it under the build lock; see [0098](../../../decisions/0098-owner-decisions-2027-01-02-crates-gates-and-process.md).

## Close-out (2027-01-02, swarm b09)

Same commit (one file of `opts-gltf-rules`), warm target directory, timed inside the build lock (decision 0098, Q2).

| Gate | Wall time | Load (1, 5, 15 min) |
| :--- | :--- | :--- |
| before: `--fast --strict` (compiles nothing) | 37.7 s | 3.0, 4.0, 3.4 |
| after: `--changed --tier commit` | 19.5 s | 2.9, 3.9, 3.3 |

The commit tier is faster here because `--fast` also runs the script tests. A change to a crate with many dependents takes far longer in the commit tier. Both runs passed with 0 skipped modules.
