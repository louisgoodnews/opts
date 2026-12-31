---
id: ISS-083
type: task
title: "Audit the codebase against the coding rules"
status: in-progress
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
updated: 2026-12-25
---

# ISS-083: Audit the codebase against the coding rules

| Field | Value |
| :--- | :--- |
| **Issue** | ISS-083 (owner request, 2026-11-26) |
| **Severity** | major (architecture and maintainability) |
| **Milestone** | none yet; to be assigned by the owner |
| **Status** | in progress: parts of the audit are fixed (e.g. `cbaa47ba`); owner decisions of 2026-12-21 (Bevy out of four crates, test temp files) and the per-rule checklist are not all done |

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
