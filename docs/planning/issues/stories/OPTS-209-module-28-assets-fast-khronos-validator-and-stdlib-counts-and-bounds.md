---
id: OPTS-209
type: story
title: "Module `28-assets` (fast): Khronos validator and stdlib counts and bounds"
status: done
resolution: completed
priority: low
severity: null
milestone: M-0201
epic: OPTS-200
blocked_by: []
relates_to: [OPTS-210]
commits: [347017da, 06c8e72a, bb39ab00]
labels: []
created: 2026-12-25
updated: 2027-01-02
---

# OPTS-209: Module `28-assets` (fast): Khronos validator and stdlib counts and bounds

| Field | Value |
| :--- | :--- |
| **Priority** | P3 |
| **Milestone** | [M-0201](../../../src/roadmap/phase-21/M-0201.md) |
| **Epic** | [OPTS-200](../epics/OPTS-200-blender-agent-toolkit-epic.md) |
| **Status** | done: AT2, AT4, AT6 and AT7 pass; Node 22 floor and SHA-256 pin of the validator files (`bb39ab00`). |
| **Area** | agent tooling, Blender, content authoring |
| **Strategy item** | S3 in [206-strategy.md](../../../dev/research/blender-toolkit/206-strategy.md), section 6 |

## Summary

Module `28-assets` (fast): Khronos validator and stdlib counts and bounds. This is one step of the first vertical slice (one static bench) in the strategy report. It does not start until its dependency is decided or done.

## Depends on

- D4 (Node.js in local CI)

## Acceptance criteria

- [x] AT2, AT4, AT6 and AT7 from the strategy pass.
- [x] The module or tool follows the rules in `CLAUDE.md` (agent worktree, one build at a time, no attribution in commits or PRs).

## Clean-room note

Blender and its add-ons are GPL: the SDK calls a user-installed binary and never bundles it (research [204](../../../dev/research/blender-toolkit/204-sdk-packaging-and-safety.md)). No OMSI binary or asset is used (ADR-0002).

## Decision brief (2026-12-31)

**Question 1: What is the minimum Node.js version?** D4 (`206-strategy.md`, section 9, line 209) accepts Node at or above a stated minimum, with the value to be stated. The ticket's first guess is 18. No floor value found in `scripts/ci/checks/28-assets.py` (only its header mentions Node; verified by grep).
- A. 18, the ticket's guess. Benefit: no change. Cost: Node 18 is, to my knowledge, past end of life (unverified; check the Node release page). Risk: an unsupported runtime in CI.
- B. The current LTS at the time of the decision. Benefit: supported. Cost: a newer floor may exclude old machines. Risk: low.

*Recommendation: B;* the owner states the number. *If deferred:* the floor stays a guess; the module checks are not reliable.

**Question 2: Pin the validator package.** The validator is an npm package (`gltf-validator`), downloaded at run time and not pinned (ticket, status).
- A. An exact version plus an integrity hash. Benefit: reproducible. Cost: an update step. Risk: low.
- B. A floating latest version. Benefit: no upkeep. Cost: results change without notice. Risk: medium.

*Recommendation: A.* *If deferred:* AT2 and the validator half of AT4 stay open.

**Question 3: Does a missing Node skip or fail?** D4 and the plan (AT6, `206-strategy.md` line 101) say: skip with a named reason, and `--strict` fails. *Recommendation:* keep it as the plan says; the owner confirms. *If deferred:* the plan's rule applies.

**Evidence read:** `OPTS-209` Status and Depends on; `206-strategy.md` section 9 (lines 206 to 212) and the plan's AT6 line (line 101); `scripts/ci/checks/28-assets.py:2` (verified).

**Owner needs:** the Node floor (Q1), approval of a pinned package (Q2).

## Verification note (2027-01-02, branch `agent/verify-wave6`, origin/master `7865a60a`)

Still in-progress. Checked on master: module `scripts/ci/checks/28-assets.py` (on master via `347017da`). `python3 -I scripts/test_asset_check.py` and `scripts/test_asset_validate.py` both exit 0 with `NODE_PATH` set to the scratch node modules (`gltf-validator` 2.0.0-dev.3.10). The validator version is pinned in `scripts/asset_check.py:35`, so the "not pinned" wording above is stale; no integrity hash is pinned (decision brief Q2 open). Open:
- Node floor: `scripts/asset_check.py:32` still says "a first guess: no floor is stated yet" (MIN_NODE = 18). Owner decision Q1 open, so AT6 rests on a guess.
- Acceptance AT2, AT4, AT6, AT7 are covered by the tests above, but the owner's floor and pin decisions are still open.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: The minimum is Node 22; see [0097](../../../decisions/0097-owner-decisions-2027-01-02-anima-editor-and-assets.md).
- **Q2.** Decision 2027-01-02: Exact version plus an integrity hash; see [0097](../../../decisions/0097-owner-decisions-2027-01-02-anima-editor-and-assets.md).
- **Q3.** Decision 2027-01-02: Skip with a named reason; `--strict` fails; see [0097](../../../decisions/0097-owner-decisions-2027-01-02-anima-editor-and-assets.md).

## Close-out (2027-01-02, swarm b09)

- AT2: `28-assets` passes V1 with the real validator on `assets/test/sample-triangle` (`06c8e72a`).
- AT4: `test_broken_file_fails_v1`, `test_broken_gltf_is_rejected_by_the_validator`, `test_hundred_times_scale_fails_v3`.
- AT6: `test_module_without_node_skips_and_names_the_reason`; `--strict` fails a skipped module.
- AT7: `scripts/test_asset_check.py` (16 tests pass with `NODE_PATH` set).
- Decision 0097: floor Node 22 (Q1); exact version and SHA-256 of the loaded files, checked before `require` (Q2).

The kit fixtures belong to OPTS-210.
