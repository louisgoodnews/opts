# ISS-221: Checker: static types with inference, object-kind ownership, declared outputs

| Field | Value |
| :--- | :--- |
| **Priority** | P2 |
| **Milestone** | [M-0202](../../src/roadmap/phase-22/M-0202.md) |
| **Status** | done: 11d04e13 (checker, branch `agent/iss221-checker`); not merged, hand-back in [iss221-checker-handback.md](../research/iss221-checker-handback.md). |
| **Area** | scripting language, runtime, editor |
| **Strategy item** | T2 in [219-strategy.md](../research/opts-scripting/219-strategy.md), section 5 |

## Summary

Checker: static types with inference, object-kind ownership, declared outputs. Decisions D1 to D8 of the strategy are accepted (2026-12-25).

## Depends on

- ISS-220

## Acceptance criteria

- Acceptance A1 of the strategy passes.
- Follows `CLAUDE.md`: agent worktree, every cargo call under `flock /home/user/opts-build.lock`, no attribution in commits.

## Clean-room note

The language is OPTS's own. No OMSI script syntax or text is used (ADR-0002).
