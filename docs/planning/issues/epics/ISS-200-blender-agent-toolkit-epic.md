---
id: ISS-200
type: epic
title: "Epic: Blender agent toolkit for OPTS content"
status: in-progress
resolution: null
priority: medium
severity: null
milestone: M-0201
epic: null
blocked_by: []
relates_to: [ISS-207, ISS-214]
commits: []
labels: []
created: 2026-12-25
updated: 2026-12-25
---

# ISS-200: Epic: Blender agent toolkit for OPTS content

| Field | Value |
| :--- | :--- |
| **Priority** | P2 |
| **Milestone** | [M-0201](../../../src/roadmap/phase-21/M-0201.md) |
| **Status** | in progress: strategy accepted (D1 to D7 answered 2026-12-25); of the implementation issues ISS-207 to ISS-214, ISS-207 has commits on `agent/bl-s1` (not merged). |
| **Area** | agent tooling, Blender, content authoring (no code yet) |
| **Kind** | epic |

## Summary

An AI agent creates OPTS content (scenery objects, vehicles, interiors) in Blender. The toolkit gives the agent an SDK: the documentation for each content type, a Blender-side API, export and validation steps, and checks in the local CI. This epic owns the research stories ISS-201 to ISS-205, the strategy ISS-206 and the implementation issues the strategy creates.

## Children

- ISS-201 to ISS-206 (research and strategy)
- [ISS-207](../stories/ISS-207-pin-the-blender-cli-version-sha-256-and-record-the-verified-flags.md) — Pin the Blender CLI (version, SHA-256) and record the verified flags
- [ISS-208](../stories/ISS-208-bench-kit-sdk-kits-bench.py-spec-check-and-gltf-export.md) — Bench kit `sdk/kits/bench.py`: spec check and glTF export
- [ISS-209](../stories/ISS-209-module-28-assets-fast-khronos-validator-and-stdlib-counts-and-bounds.md) — Module `28-assets` (fast): Khronos validator and stdlib counts and bounds
- [ISS-210](../stories/ISS-210-committed-fixtures-assets-test-bench-and-expected.json.md) — Committed fixtures `assets/test/bench/` and `expected.json`
- [ISS-211](../stories/ISS-211-tool-wrappers-blender_run-and-asset_validate-job-folder-timeout-hash-l.md) — Tool wrappers `blender_run` and `asset_validate`: job folder, timeout, hash log
- [ISS-212](../stories/ISS-212-sdk-primer-topic-index-and-size-guard.md) — SDK primer, topic index and size guard
- [ISS-213](../stories/ISS-213-opts-gltf-importer-rules-in-rust-fixture-test-in-cargo_target_tmpdir.md) — OPTS glTF importer rules in Rust (fixture test in `CARGO_TARGET_TMPDIR`)
- [ISS-214](../stories/ISS-214-module-29-blender-export-extra-re-export-and-compare.md) — Module `29-blender-export` (extra): re-export and compare

## Acceptance criteria

- Stories ISS-201 to ISS-206 are closed with their reports in `docs/dev/research/blender-toolkit/`.
- An accepted strategy exists and names the owner decisions.
- Implementation issues for the first slice exist and reference this epic.
- No format, game code or asset changes under this epic until the owner accepts the strategy.
