# ISS-208: Bench kit `sdk/kits/bench.py`: spec check and glTF export

| Field | Value |
| :--- | :--- |
| **Priority** | P3 |
| **Milestone** | [M-0201](../../src/roadmap/phase-21/M-0201.md) |
| **Epic** | [ISS-200](ISS-200-blender-agent-toolkit-epic.md) |
| **Status** | in progress: step 1 (spec check) merged in PR #50 (`903f5f4c`), gate on `e4d62f77` green; step 2 (glTF export, AT1) started 2026-12-27 on `agent/iss208-step2`, Blender run open (see [hand-back](../research/iss208-step2-handback.md)); owner decisions D1 to D7 answered 2026-12-25 (strategy section 9); start in order. |
| **Area** | agent tooling, Blender, content authoring |
| **Strategy item** | S2 in [206-strategy.md](../research/blender-toolkit/206-strategy.md), section 6 |

## Summary

Bench kit `sdk/kits/bench.py`: spec check and glTF export. This is one step of the first vertical slice (one static bench) in the strategy report. It does not start until its dependency is decided or done.

## Depends on

- ISS-207 and D6 (bounding-box convention)

## Acceptance criteria

- Two runs give equal SHA-256 for the output (AT1) and exit code 0.
- The module or tool follows the rules in `CLAUDE.md` (agent worktree, one build at a time, no attribution in commits or PRs).

## Clean-room note

Blender and its add-ons are GPL: the SDK calls a user-installed binary and never bundles it (research [204](../research/blender-toolkit/204-sdk-packaging-and-safety.md)). No OMSI binary or asset is used (ADR-0002).
