---
id: ISS-191
type: task
title: "Replay format for saved sessions and traffic runs"
status: in-progress
resolution: null
priority: high
severity: null
milestone: M-0184
epic: null
blocked_by: []
relates_to: []
commits: [63b3a65b]
labels: []
created: 2026-12-13
updated: 2026-12-25
---

# ISS-191: Replay format for saved sessions and traffic runs

| Field | Value |
| :--- | :--- |
| **Priority** | P1 |
| **Milestone** | [M-0184](../../../src/roadmap/phase-20/M-0184.md) (phase 20) |
| **Status** | in progress: owner wants a replay format (2026-12-13, ADR 0070 question 5); [ADR 0071](../../../decisions/0071-replay-format.md) drafted in `63b3a65b` (option C, input log with keyframes), status proposed, not accepted. The owner or reviewer must accept it before any feature claims replay support. |
| **Audit** | [perf-paradigms-2026-12-11](../../../dev/audits/perf-paradigms-2026-12-11.md) §8; [determinism-replays.md](../../../src/architecture/determinism-replays.md) §8 |
| **Depends on** | [ADR 0070](../../../decisions/0070-determinism-rules.md) (accepted 2026-12-13, option A) |

## Summary

[determinism-replays.md](../../../src/architecture/determinism-replays.md) §8 says the format is not decided. The rules make a replay possible only if the inputs and the seed are recorded. A format that stores state instead has to be checked against the bit-equality test in §6. Until a format exists, no feature may claim replay support.

## Owner decision (2026-12-13)

Replay format wanted now. It needs its own decision record and a check against §6 before any feature claims replay support (ADR 0070, answer 5). Rule changes that come out of this are signed off by a delegated reviewer agent (ADR 0070, answer 6).

## Questions the research must answer

1. **Input log or state snapshot?** An input log (seed, fixed step count, player and script inputs per step) replays by re-running the step. A state snapshot stores the state and must match the state hash of §6 at each stored step.
2. **What is recorded?** Which inputs cover the traffic step today, and what does the vehicle simulation need before it can be replayed (§9 gaps).
3. **How is the format checked?** Replay the recorded input and compare the state hash per step with the stored hash, on the same machine (§7).
4. **Versioning:** how a format change is handled when the step changes, given that an accepted change to output is recorded in the page and in the change that makes it.
5. **Scope of the first feature:** traffic only, or the whole simulation.

## Acceptance

- A decision record `docs/decisions/0071-replay-format.md` with options, the recommended format, and the check against §6, marked proposed. The owner or the delegated reviewer accepts it.
- The page §8 is updated to point to the decision, and no feature is allowed to claim replay support before the format is accepted and has a passing check.
- No replay code is written in this issue. Implementation is a separate milestone once the decision is accepted.

## Research (2026-12-24)

Desk research note: [replay format check against ADR 0071 and the code](../../../dev/research/iss191-2026-12-24.md). The traffic step has one random draw, and the vehicle step has no bit-equality test; the decision stays with the owner or reviewer.
