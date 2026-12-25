# ISS-207: Detect and record the Blender version; declare the supported range

| Field | Value |
| :--- | :--- |
| **Priority** | P3 |
| **Milestone** | [M-0201](../../src/roadmap/phase-21/M-0201.md) |
| **Epic** | [ISS-200](ISS-200-blender-agent-toolkit-epic.md) |
| **Status** | open: owner decisions D1 to D7 answered 2026-12-25 (see strategy section 9); ready to start in order |
| **Area** | agent tooling, Blender, content authoring |
| **Strategy item** | S1 in [206-strategy.md](../research/blender-toolkit/206-strategy.md), section 6 |

## Summary

Pin the Blender CLI (version, SHA-256) and record the verified flags. This is one step of the first vertical slice (one static bench) in the strategy report. It does not start until its dependency is decided or done.

## Depends on

- D3 (pin and upgrades)

## Acceptance criteria

- The pinned binarys version matches the manifest on Linux; each flag the scripts use is recorded with its manual page.
- The module or tool follows the rules in `CLAUDE.md` (agent worktree, one build at a time, no attribution in commits or PRs).

## Clean-room note

Blender and its add-ons are GPL: the SDK calls a user-installed binary and never bundles it (research [204](../research/blender-toolkit/204-sdk-packaging-and-safety.md)). No OMSI binary or asset is used (ADR-0002).
