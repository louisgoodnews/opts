---
id: OPTS-200
type: epic
title: "Epic: Blender agent toolkit for OPTS content"
status: done
resolution: completed
priority: medium
severity: null
milestone: M-0201
epic: null
blocked_by: []
relates_to: [OPTS-207, OPTS-214]
commits: [f686b275, c648b064]
labels: []
created: 2026-12-25
updated: 2027-01-02
---

# OPTS-200: Epic: Blender agent toolkit for OPTS content

| Field | Value |
| :--- | :--- |
| **Priority** | P2 |
| **Milestone** | [M-0201](../../../src/roadmap/phase-21/M-0201.md) |
| **Status** | done: the four acceptance criteria are met: reports of OPTS-201 to OPTS-206, accepted strategy (`c648b064`) and implementation issues OPTS-207 to OPTS-214. The open children stay in their own tickets. |
| **Area** | agent tooling, Blender, content authoring (no code yet) |
| **Kind** | epic |

## Summary

An AI agent creates OPTS content (scenery objects, vehicles, interiors) in Blender. The toolkit gives the agent an SDK: the documentation for each content type, a Blender-side API, export and validation steps, and checks in the local CI. This epic owns the research stories OPTS-201 to OPTS-205, the strategy OPTS-206 and the implementation issues the strategy creates.

## Children

- OPTS-201 to OPTS-206 (research and strategy)
- [OPTS-207](../stories/OPTS-207-pin-the-blender-cli-version-sha-256-and-record-the-verified-flags.md) — Pin the Blender CLI (version, SHA-256) and record the verified flags
- [OPTS-208](../stories/OPTS-208-bench-kit-sdk-kits-bench.py-spec-check-and-gltf-export.md) — Bench kit `sdk/kits/bench.py`: spec check and glTF export
- [OPTS-209](../stories/OPTS-209-module-28-assets-fast-khronos-validator-and-stdlib-counts-and-bounds.md) — Module `28-assets` (fast): Khronos validator and stdlib counts and bounds
- [OPTS-210](../stories/OPTS-210-committed-fixtures-assets-test-bench-and-expected.json.md) — Committed fixtures `assets/test/bench/` and `expected.json`
- [OPTS-211](../stories/OPTS-211-tool-wrappers-blender_run-and-asset_validate-job-folder-timeout-hash-l.md) — Tool wrappers `blender_run` and `asset_validate`: job folder, timeout, hash log
- [OPTS-212](../stories/OPTS-212-sdk-primer-topic-index-and-size-guard.md) — SDK primer, topic index and size guard
- [OPTS-213](../stories/OPTS-213-opts-gltf-importer-rules-in-rust-fixture-test-in-cargo_target_tmpdir.md) — OPTS glTF importer rules in Rust (fixture test in `CARGO_TARGET_TMPDIR`)
- [OPTS-214](../stories/OPTS-214-module-29-blender-export-extra-re-export-and-compare.md) — Module `29-blender-export` (extra): re-export and compare

## Acceptance criteria

- [x] (OPTS-201 to OPTS-206 are `done`; reports in `docs/dev/research/blender-toolkit/`) Stories OPTS-201 to OPTS-206 are closed with their reports in `docs/dev/research/blender-toolkit/`.
- [x] (evidence: `206-strategy.md` section 9, `c648b064`) An accepted strategy exists and names the owner decisions.
- [x] (OPTS-207 to OPTS-214 name `epic: OPTS-200`) Implementation issues for the first slice exist and reference this epic.
- [x] (the strategy was accepted on 2026-12-25, before the first implementation commit `66f8554c`) No format, game code or asset changes under this epic until the owner accepts the strategy.

## Decision brief (2026-12-31)

**Number of open questions: 2.** The epic itself asks no new question. Its open decisions are D1 to D7 in the strategy `docs/dev/research/blender-toolkit/206-strategy.md` §5.

**Inconsistency to fix first.** The status line says the owner answered D1 to D7 on 2026-12-25. The strategy file still says "Blocked until owner decisions (§5)" and lists D1 to D7 as open, with no answers recorded. Nothing in the file shows the answers. **Owner needs to confirm the answers in writing**, and the answers should be copied into §5 so the file and the status agree.

### Q1. Confirm the answers to D1 to D7 and copy them into the strategy

Recommendations in the strategy (for reference):
- D1 slice output: glTF `.glb` only. The native format is undecided.
- D2 Blender licence: call a user-installed binary and `bpy` only, never bundle; get a legal read before any SDK ships.
- D3 Blender pin: one pin per release, SHA-256 in the repository, a maintainer signs off each upgrade.
- D4 Node in local CI: pinned Node with the npm `gltf-validator`; skip with a named reason; `--strict` fails.
- D5 platform: Linux first for Blender and the sandbox.
- D6 bounding-box convention: half-extents (as the scenery page states), with an in-game check before S2 closes.
- D7 kit language: Blender Python in the pinned binary; build123d is the fallback.

**If the owner defers:** S1 is blocked by D3, S2 by D6, S6 by D1. Nothing else moves.

### Q2. Legal read on the GPL exposure (D2)

Options: (a) call-only and no bundling, with a legal read before shipping; (b) bundle; (c) build123d (Apache-2.0 per the docs, not checked here) if the legal read goes against GPL-bound scripts. **Recommendation: (a)**, then (c) only if the read says so. **Owner needs:** a legal read (outside this repository); the answer on (a).

**Evidence.** `docs/dev/research/blender-toolkit/206-strategy.md` lines 13, 43-55, 118-126 (read). The OPTS-207 to OPTS-214 children were not opened (unverified).

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: D1 to D7 are answered already; see [0097](../../../decisions/0097-owner-decisions-2027-01-02-anima-editor-and-assets.md).
- **Q2.** Open on 2027-01-02, not decided. Recommendation: Call Blender only and bundle nothing; get a legal read before shipping; see [0097](../../../decisions/0097-owner-decisions-2027-01-02-anima-editor-and-assets.md).

## Close-out (2027-01-02, swarm b09)

The legal read on the GPL exposure (Q2) stays open; it is due before any SDK ships and is not an acceptance item of this epic.
