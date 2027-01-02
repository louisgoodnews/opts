---
id: OPTS-208
type: story
title: "Bench kit `sdk/kits/bench.py`: spec check and glTF export"
status: done
resolution: completed
priority: low
severity: null
milestone: M-0201
epic: OPTS-200
blocked_by: []
relates_to: []
commits: [903f5f4c, e4d62f77, a17c7415, 5387c0a4]
labels: []
created: 2026-12-25
updated: 2027-01-02
---

# OPTS-208: Bench kit `sdk/kits/bench.py`: spec check and glTF export

| Field | Value |
| :--- | :--- |
| **Priority** | P3 |
| **Milestone** | [M-0201](../../../src/roadmap/phase-21/M-0201.md) |
| **Epic** | [OPTS-200](../epics/OPTS-200-blender-agent-toolkit-epic.md) |
| **Status** | done: two exports of one spec give the same SHA-256 with exit code 0, run on the `bpy` module 4.5.18 (`5387c0a4`). |
| **Area** | agent tooling, Blender, content authoring |
| **Strategy item** | S2 in [206-strategy.md](../../../dev/research/blender-toolkit/206-strategy.md), section 6 |

## Summary

Bench kit `sdk/kits/bench.py`: spec check and glTF export. This is one step of the first vertical slice (one static bench) in the strategy report. It does not start until its dependency is decided or done.

## Depends on

- OPTS-207 and D6 (bounding-box convention)

## Step 2 status (2026-12-27)

- Done in code, not run in Blender: `sdk/kits/bench_bpy.py` (bpy build and export), `bench_geom.py` (parts, names, expected values), `bench_glb.py` (GLB reader), `bench_verify.py` (V2 counts, V3 pivot and footprint, SHA-256). Commit `a17c7415`. Unit tests: `scripts/test_bench_export.py`, `scripts/test_bench_glb.py`.
- AT1 (equal SHA-256 on two runs): **open**. It needs a Blender run that is not on this machine; the script prints the SHA-256 on success.
- AT8 (fixtures only from the kit script): **open**, nothing committed here; it applies to the fixtures of OPTS-210.
- Exporter option names in `bench_bpy.py` are unverified against a real Blender 4.x install.

## Acceptance criteria

- [x] (see the close-out note) Two runs give equal SHA-256 for the output (AT1) and exit code 0.
- [x] The module or tool follows the rules in `CLAUDE.md` (agent worktree, one build at a time, no attribution in commits or PRs).

## Clean-room note

Blender and its add-ons are GPL: the SDK calls a user-installed binary and never bundles it (research [204](../../../dev/research/blender-toolkit/204-sdk-packaging-and-safety.md)). No OMSI binary or asset is used (ADR-0002).

## Decision brief (2026-12-31)

**Question 1: Who runs the Blender export twice (AT1)?** AT1 needs two runs with equal SHA-256. The ticket says no Blender run is on this machine. The blender-chain hand-back (`docs/dev/research/blender-chain-handback.md`) says the same (cited; not opened).
- A. The owner, or a tester, runs the kit on a machine with Blender 4.x and records the hash. Benefit: real evidence. Cost: owner time. Risk: none.
- B. The agent installs Blender in the sandbox, as a user-installed binary (decision D2). Benefit: no owner time. Cost: a download from a host that may not be allowed (unverified). Risk: licence care; D2 allows a user-installed binary only.
- C. Accept AT1 as untested. Benefit: none. Cost: the slice cannot be called verified. Risk: high.

*Recommendation: A now;* B if the sandbox can reach a Blender source. *If deferred:* AT1 stays open; OPTS-210 stays blocked; the slice cannot close.

**Question 2: Are the exporter option names right?** The ticket says they are unverified against a real Blender 4.x install. The same Blender run as Question 1 answers it. *Recommendation:* fold into Question 1.

**Question 3: Supported Blender range and the D6 check.** D3 (`docs/dev/research/blender-toolkit/206-strategy.md`, section 9, line 208) replaced the single pin with a stated supported range. The ticket does not state one. D6 needs an in-game check of the bounding-box convention before the slice closes (same section, line 211).
- A. Set the range to the version actually tested. Benefit: honest. Cost: narrow. Risk: low.
- B. A wide range, untested. Benefit: flexible. Cost: unverified claims. Risk: medium.

*Recommendation: A.* *If deferred:* no range is stated; the export records whatever version runs.

**Evidence read:** `OPTS-208` Step 2 status and Acceptance; `206-strategy.md` section 9 (lines 206 to 212, read). `OPTS-207` is `done` (frontmatter, verified).

**Owner needs:** a Blender 4.x run and its SHA-256 (Q1); the tested version for the range (Q3); the in-game D6 check later.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Open on 2027-01-02, not decided. Recommendation: Run the kit twice on a machine with Blender 4.x and record the hashes; see [0097](../../../decisions/0097-owner-decisions-2027-01-02-anima-editor-and-assets.md).
- **Q2.** Decision 2027-01-02: The same Blender run answers it; see [0097](../../../decisions/0097-owner-decisions-2027-01-02-anima-editor-and-assets.md).
- **Q3.** Decision 2027-01-02: The supported range is the version or versions actually tested; see [0097](../../../decisions/0097-owner-decisions-2027-01-02-anima-editor-and-assets.md).

## Close-out (2027-01-02, swarm b09)

AT1 run on Linux with the `bpy` module 4.5.18 LTS from PyPI (Python 3.11, installed in a scratch folder, not bundled). A Blender binary was not run: `download.blender.org` is not reachable from here.

- Spec: `{"type":"scenery.bench","length_m":1.8,"depth_m":0.5,"seat_height_m":0.45,"slats":5,"material":"wood"}`
- Command, twice: `python sdk/kits/bench.py -- --spec <job>/spec.json --out <job>/out/bench.glb`
- Both runs: exit 0 (V2 and V3 pass), SHA-256 `3891e4306141d6a0956aa96f41e7826d8da56ddd73151752901bc92ab878eac6`.
- The exporter options are accepted (Q2), and the Khronos validator 2.0.0-dev.3.10 reports no error on the file.
- Q3: `sdk/blender_range.json` now holds only the tested series, 4.5.

Not part of this ticket: committed fixtures (OPTS-210) and the in-game D6 check.
