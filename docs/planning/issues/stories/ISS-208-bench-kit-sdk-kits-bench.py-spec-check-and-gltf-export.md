---
id: ISS-208
type: story
title: "Bench kit `sdk/kits/bench.py`: spec check and glTF export"
status: in-progress
resolution: null
priority: low
severity: null
milestone: M-0201
epic: ISS-200
blocked_by: []
relates_to: []
commits: [903f5f4c, e4d62f77]
labels: []
created: 2026-12-25
updated: 2026-12-27
---

# ISS-208: Bench kit `sdk/kits/bench.py`: spec check and glTF export

| Field | Value |
| :--- | :--- |
| **Priority** | P3 |
| **Milestone** | [M-0201](../../../src/roadmap/phase-21/M-0201.md) |
| **Epic** | [ISS-200](../epics/ISS-200-blender-agent-toolkit-epic.md) |
| **Status** | in progress: step 1 (spec check) merged in PR #50 (`903f5f4c`), gate on `e4d62f77` green; step 2 (glTF export, AT1) started 2026-12-27 on `agent/iss208-step2`, Blender run open (see [hand-back](../../../dev/research/iss208-step2-handback.md)); owner decisions D1 to D7 answered 2026-12-25 (strategy section 9); start in order. |
| **Area** | agent tooling, Blender, content authoring |
| **Strategy item** | S2 in [206-strategy.md](../../../dev/research/blender-toolkit/206-strategy.md), section 6 |

## Summary

Bench kit `sdk/kits/bench.py`: spec check and glTF export. This is one step of the first vertical slice (one static bench) in the strategy report. It does not start until its dependency is decided or done.

## Depends on

- ISS-207 and D6 (bounding-box convention)

## Step 2 status (2026-12-27)

- Done in code, not run in Blender: `sdk/kits/bench_bpy.py` (bpy build and export), `bench_geom.py` (parts, names, expected values), `bench_glb.py` (GLB reader), `bench_verify.py` (V2 counts, V3 pivot and footprint, SHA-256). Commit `a17c7415`. Unit tests: `scripts/test_bench_export.py`, `scripts/test_bench_glb.py`.
- AT1 (equal SHA-256 on two runs): **open**. It needs a Blender run that is not on this machine; the script prints the SHA-256 on success.
- AT8 (fixtures only from the kit script): **open**, nothing committed here; it applies to the fixtures of ISS-210.
- Exporter option names in `bench_bpy.py` are unverified against a real Blender 4.x install.

## Acceptance criteria

- Two runs give equal SHA-256 for the output (AT1) and exit code 0.
- The module or tool follows the rules in `CLAUDE.md` (agent worktree, one build at a time, no attribution in commits or PRs).

## Clean-room note

Blender and its add-ons are GPL: the SDK calls a user-installed binary and never bundles it (research [204](../../../dev/research/blender-toolkit/204-sdk-packaging-and-safety.md)). No OMSI binary or asset is used (ADR-0002).
