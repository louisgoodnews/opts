---
id: OPTS-083
type: task
title: "Audit the codebase against the coding rules"
status: blocked
resolution: null
priority: high
severity: major
milestone: null
epic: null
blocked_by: []
relates_to: []
commits: [cbaa47ba]
labels: []
created: 2026-11-26
updated: 2027-01-02
---

# OPTS-083: Audit the codebase against the coding rules

| Field | Value |
| :--- | :--- |
| **Issue** | OPTS-083 (owner request, 2026-11-26) |
| **Severity** | major (architecture and maintainability) |
| **Milestone** | none yet; to be assigned by the owner |
| **Status** | blocked: the CLAUDE.md section 9 rewording of decision 0098 needs the owner, and the full rule-by-rule check needs a workspace clippy and test run |

## Problem

The coding rules are written down ([standards](../../../src/contributing/standards.md), [documentation standards](../../../src/contributing/documentation-standards.md), and the structure rules enforced by the pre-commit gates: file and function line limits, crate budgets, the crate graph, and clippy with warnings as errors). The codebase has not been checked against all of them since the recent splits and the batches of agent work. Several branches were merged without the gates running, so the rules may be broken in places nobody has looked at.

## Work

1. Read the coding rules in full. List every rule as a checkable item (for example: line limits per file and per function, crate budget and crate graph rules, naming, error handling, logging, test placement, documentation rules).
2. For each rule, check the codebase against it: by the project's structure audit and crate graph checks, and by grep and reading where no tool covers the rule. Record each violation with its location.
3. Group the violations by rule and by crate. Mark each as a violation to fix, or as a rule that is wrong or out of date (for the owner to decide).
4. Propose the fixes in order, smallest first. Do not fix anything in this issue's first pass.

## Done when

- Every rule in the coding standards has a recorded check result (pass, fail with locations, or not checkable with the reason).
- Each violation is either fixed or has its own issue.
- The owner has decided on every rule that is wrong or out of date.

## Research (2026-12-24)

Desk research: [audit against the coding rules](../../../dev/research/iss083-2026-12-24.md). Approximate counts show about 10 files over 150 code lines with an empty ratchet, 8 dead-code allows, and four Bevy-dependent crates, one of which conflicts with an owner note; the audit script, clippy and tests were not run.

## Decision brief (2026-12-31)

### Q1. Fix the violations first, or change the rules first?

The ticket asks the owner to decide for each rule that is wrong or out of date (Done when, line 43). The research gives approximate counts only: about 10 files over 150 code lines with an empty ratchet, 8 dead-code allows, and four Bevy-dependent crates (`docs/dev/research/iss083-2026-12-24.md`). The audit script, clippy and the tests were not run in the research, and not in this brief.

Options:
- (a) Fix clear violations first, in small batches, and bring the rule questions to the owner after. Benefit: progress without waiting. Cost: some fixes may be undone if a rule changes. Risk: low.
- (b) Decide every rule first. Benefit: no rework. Cost: the audit stalls until the owner answers. Risk: slow.

Recommendation: (a), for violations nobody disputes (for example the file-length violations, which `scripts/structure_audit.py` checks, CLAUDE.md §9). The Bevy question waits for OPTS-063.

Owner provides: the choice, and the list of rules the owner thinks are out of date.

### Q2. Dead-code allows (8): remove or justify?

Options: (a) remove (benefit: less code; cost: a review per allow); (b) keep and record the reason (cost: a reason per allow). Recommendation: (a) for any allow without a reason; the research gave only the count, not the list.

### Q3. Bevy in four crates.

The owner decision of 2026-12-21 says Bevy is out of four crates (ticket line 26). OPTS-063 approved option 1 (exempt crates). Owner confirms which of the two decisions governs, because they may conflict for one crate. Recommendation: OPTS-063's option 1 governs, and the four-crate decision is reworded to name the exempt list.

### Q4. Test temp files.

The owner decision of 2026-12-21 says tests use the project's temp folder rule (CLAUDE.md §3). Status not checked in this brief (unverified). Owner provides: confirmation that it is still wanted.

If the owner defers: the audit stays partly done and the ticket stays in progress.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: Fix undisputed violations first, in small batches; see [0098](../../../decisions/0098-owner-decisions-2027-01-02-crates-gates-and-process.md).
- **Q2.** Decision 2027-01-02: Remove each dead-code allow that has no stated reason; see [0098](../../../decisions/0098-owner-decisions-2027-01-02-crates-gates-and-process.md).
- **Q3.** Decision 2027-01-02: OPTS-063 option 1 governs; the four-crate decision is reworded to name the list; see [0098](../../../decisions/0098-owner-decisions-2027-01-02-crates-gates-and-process.md).
- **Q4.** Decision 2027-01-02: Yes, the temp-file rule still applies to tests; see [0098](../../../decisions/0098-owner-decisions-2027-01-02-crates-gates-and-process.md).

## Swarm b03 (2027-01-02)

2027-01-02 swarm b03: blocked, the CLAUDE.md section 9 rewording of decision 0098 needs the owner, and the full rule-by-rule check needs a workspace clippy and test run. Checked on master: `scripts/structure_audit.py check` and `scripts/crate_graph.py --check` pass (0 files over 150 lines, 0 functions over 80, 135 crates, 0 differences). The desk research of 2026-12-24 is approximate and records no result per rule, so Done-when 1 and 2 are not met. Decision 0098 Q3 proposes new Bevy rule text for CLAUDE.md section 9, which only the owner changes.
