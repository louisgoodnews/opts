---
id: OPTS-199
type: task
title: "findings of the first run of the advisories, unused-dependency and secrets checks"
status: done
resolution: completed
priority: medium
severity: null
milestone: null
epic: null
blocked_by: []
relates_to: []
commits: [f0674d9d, 26264dce]
labels: []
created: 2026-12-23
updated: 2026-12-25
---

# OPTS-199: findings of the first run of the advisories, unused-dependency and secrets checks

| Field | Value |
| :--- | :--- |
| **Priority** | P2 |
| **Milestone** | none; follow-up of the modular local CI (pull request 32, `66aa8b91`) |
| **Status** | done: `f0674d9d`, merged as `26264dce` (pull request 35) on 2026-12-24. |
| **Area** | `Cargo.lock`, four crate manifests, `scripts/ci/checks/` (86-unused-deps, 88-secrets) |

## Summary

The modules `80-advisories`, `86-unused-deps` and `88-secrets` of the local CI ran for the first time on 2026-12-23, on `c0074a2e`. All three failed.

1. **Vulnerabilities.** `serde_json` 1.0.152 has three advisories: RUSTSEC-2026-0649 (`RawValue` read from a `Map`; the project does not use `RawValue`), RUSTSEC-2026-0650 (parsing a `Value` from untrusted input can overflow the stack) and RUSTSEC-2026-0659 (an error message that is not UTF-8). Version 1.0.157 fixes all three.
2. **Unused dependencies.** Ten manifest entries that no source file names: `opts-core` in `opts-mesh-dir`, `thiserror` in `opts-traffic`, `serde` in `opts-spatial-zones`, and in `opts-game` the crates `opts-fleet-number`, `opts-mesh-dir`, `opts-road-surf`, `opts-scripted-drive`, `opts-vehicle-script-texture`, `opts-world-session` and `opts-world-stats`.
3. **Secrets.** One hit in 2,610 commits, a false alarm: two benchmark case names in `crates/opts-benchmark/benches/meshes.rs` (`5fc294f1`).
4. **Install hint.** `cargo-machete` 0.10.1 does not compile with Rust 1.97.1, the pinned toolchain. Version 0.9.2 does.

The advisories check also warns about seven locked versions that were withdrawn from crates.io: `async-executor` 1.14.0, `clipboard-win` 5.4.1, `owned_ttf_parser` 0.25.1, `pin-project-lite` 0.2.17, and `serde`, `serde_core` and `serde_derive` 1.0.229. They do not fail the check and are not changed here.

## Acceptance

- [x] `serde_json` is at 1.0.157 or later, and no other package version changes.
- [x] The ten entries are removed and the crate graph is regenerated.
- [x] The false alarm is listed in `.gitleaksignore` with its reason; the check still reads the whole history.
- [x] The install hint and `scripts/ci/README.md` name a `cargo-machete` version that compiles.
- [x] `scripts/local-ci.sh --all` passes on the final commit `f0674d9d`: 20 of 20 modules, none skipped, 4,021 tests passed, 7 ignored. It builds and tests the workspace without the ten entries and checks it for Linux, macOS and Windows.

---

*Source: first run of `scripts/local-ci.sh --only advisories,unused-deps,secrets`, 2026-12-23.*
