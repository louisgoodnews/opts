---
id: OPTS-323
type: task
title: "Anima performance: owner decisions D1 to D5"
status: backlog
resolution: null
priority: medium
severity: null
milestone: null
epic: null
blocked_by: []
relates_to: [OPTS-320, OPTS-321, OPTS-322]
commits: []
labels: [docs, decision]
created: 2026-12-31
updated: 2027-01-02
---

# OPTS-323: Anima performance: owner decisions D1 to D5

## Description

Spec decisions that the performance proposals need. The owner decides; the agent does not.
Report: [anima-runtime-proposals-2026-12-31.md](../../../dev/research/anima-runtime-proposals-2026-12-31.md).

- **D1.** Must errors in types that no instance uses fail the pack load? (P3)
- **D2.** Where is the budget fault reported: at the block, or at the instruction? (P4)
- **D3.** Is a `wake on` rule allowed, or do wakes follow only from declared reads? (P8)
- **D4.** Does `pack.toml` carry a pinned budget per type? (P9)
- **D5.** What VM time per bus tick is "too slow" for native code? (P12)

## Done when

- [ ] D1 to D5 are answered by the owner, and each answer is written into the part of the specification it touches.

## Agent brief

Proposal, not a decision: [owner briefs for OPTS-240, OPTS-323 and OPTS-331](../../../dev/research/opts-240-323-331-owner-briefs-2027-01-01.md) (2027-01-01).

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **D1.** Decision 2027-01-02: Yes. Checking stays complete; generating code only when it is needed is allowed; see [0097](../../../decisions/0097-owner-decisions-2027-01-02-anima-editor-and-assets.md).
- **D2.** Decision 2027-01-02: At the exact instruction. Charging per block is allowed if the runtime can recover that position; see [0097](../../../decisions/0097-owner-decisions-2027-01-02-anima-editor-and-assets.md).
- **D3.** Decision 2027-01-02: Only declared reads. Measure the share of idle ticks first; see [0097](../../../decisions/0097-owner-decisions-2027-01-02-anima-editor-and-assets.md).
- **D4.** Decision 2027-01-02: No, for now; see [0097](../../../decisions/0097-owner-decisions-2027-01-02-anima-editor-and-assets.md).
- **D5.** Decision 2027-01-02: No number until it is measured; see [0097](../../../decisions/0097-owner-decisions-2027-01-02-anima-editor-and-assets.md).
