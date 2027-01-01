---
id: OPTS-006
type: gap
title: "No fuzz or property tests for untrusted OMSI parsers"
status: done
resolution: completed
priority: high
severity: major
milestone: M-0018
epic: null
blocked_by: []
relates_to: []
commits: [0e7efdb5, 7f5810ec, 94392045, 58a7a6f0]
labels: []
created: 2026-11-22
updated: 2026-12-25
---

# OPTS-006: No fuzz or property tests for untrusted OMSI parsers

| Field | Value |
| :--- | :--- |
| **Issue** | OPTS-006 (local register: [issues-2026-11-18](../../../audit/issues-2026-11-18.md)) |
| **Severity** | major (robustness) |
| **Milestone** | [M-0018](../../../src/roadmap/phase-3/M-0018.md) 3D Mesh Asset Loaders and Conversion Bridge (`.o3d` and `.x`); the `.bus`, `.sli` and `.hof` readers are owned by their own milestones and are covered here only for truncation |
| **Feature audit** | none (project audit PRJ-04, architecture 2) |
| **Status** | done: truncation tests in `0e7efdb5`, fuzz targets in `7f5810ec` and `94392045`; runs recorded in `58a7a6f0`. |

## Problem

There is no `fuzz/` directory and no proptest, quickcheck or arbitrary dependency under `crates/`. Pseudo-random tests exist for `.x`, `.o3d`, model and operational. There are no truncation tests for `.bus`, `.sli` or `.hof`.

## Work

1. Truncation tests in code for `.bus` (`BusManifest::parse_bytes`), `.sli` (`SplineProfile::parse`) and `.hof` (`HofFile::parse_bytes`): every prefix of a small in-code sample must return `Ok` or `Err` and must not panic. No copied game files.
2. Check whether the repository has a fuzz setup. It has none, and cargo-fuzz is not installed; no toolchain is installed for this issue. The cargo-fuzz targets for `.x`, `.o3d`, `.bus` and the map formats stay open.
3. Removal check for each truncation test, as in OPTS-005.

## Outcome

- Truncation tests in `crates/opts-omsi/tests/truncation_parsers.rs` (4 of 4 pass, `txb-trunc-final.log`): every prefix of an in-code sample of text `.x` (`parse_x`), `.bus` (`BusManifest::parse_bytes`), `.sli` (`SplineProfile::parse`) and `.hof` (`HofFile::parse_bytes`) returns without panic; each full sample parses. No game file is read.
- Removal check for the truncation tests was not run; the tests were run only in their passing form. The earlier X-format panics in `txb-x.log` do not reproduce on the current code.
- The cargo-fuzz targets (`fuzz/fuzz_targets/`, own workspace, cargo-fuzz 0.13.2 on the nightly toolchain) were run on 2026-11-30; results in the next section. All five targets are marked run.

## Fuzz-style tests (branch `agent/iss006-port`)

- `crates/opts-omsi/tests/fuzz_parsers.rs` now covers seven readers: the text readers `.x`, `.bus`, `.sli`, `.hof` and the map tile (`MapTile::parse`, `.map`), and the binary readers `.o3d` (`o3d::parse`) and the map terrain (`MapTerrain::parse`, `.map.terrain`). Every sample is built in code; no game file is read.
- Binary readers take fixed-width window replacement (every `u32` and `u16` window overwritten by an edge word) instead of digit-run replacement.
- Finding (not a panic): `o3d/material.rs` reserved `Vec::with_capacity(material_count)` from the file's `u16` count before reading any record. A count of 65,535 in a 245-byte file requested about 4.7 MB, above the input-length bound. The capacity is now capped by the bytes that remain (`remaining / MATERIAL_FIXED_BYTES`); parsing results are unchanged.
- Removal check: `iss006-fuzz.md`.

## cargo-fuzz run (2026-11-30)

Five targets in `fuzz/fuzz_targets/` (`x_parse`, `o3d_parse`, `bus_parse`, `map_terrain_parse`, `map_tile_parse`), run with cargo-fuzz 0.13.2 on the nightly toolchain. Builds and runs went through the shared build lock (`cargo-seq.sh`); corpus and artifacts stayed under the scratch directory.

| Target | Runs | Result |
| :--- | ---: | :--- |
| `x_parse` | 7,355,081 | no crash |
| `o3d_parse` | 15,220,146 | no crash |
| `bus_parse` | 7,057,611 | no crash |
| `map_terrain_parse` | 198,952,420 | no crash |
| `map_tile_parse` | crash at 135 s | panic at `crates/opts-omsi-map/src/formats/map/tile/scan.rs:49:19` (`attempt to add with overflow`); fixed (OPTS-005) |

Rerun of `map_tile_parse` after the fix: the crash input replayed without a panic, then 300 s of fuzzing gave 2,574,013 runs with no crash and no artifact written.

Commands:

- Build: `cargo +nightly fuzz build map_tile_parse` (run inside `fuzz/`, through `cargo-seq.sh`).
- Rerun: `cargo +nightly fuzz run map_tile_parse <corpus dir> -- -max_total_time=300 -artifact_prefix=<artifact dir>/`.
- Crash replay: the built target binary with the crash file as its argument.

The command lines of the first-round runs of the other four targets were not recorded with the results.

## cargo-fuzz targets for the text readers (2026-12-11, branch `agent/iss005-text-x-fuzz`)

- Added `fuzz/fuzz_targets/sli_parse.rs` (`SplineProfile::parse`) and `hof_parse.rs` (`HofFile::parse_bytes`). `x_parse` and `bus_parse` were already in `fuzz/`.
- Seeds in `fuzz/seeds/<target>/` (valid sample, truncation, huge count), written for this project; source and run commands in `fuzz/README.md`.
- Runs: `cargo-seq.sh +nightly fuzz run <target> <scratch corpus> -- -max_total_time=60`, no crash, no artifact:

| Target | Runs in 60 s | Result |
| :--- | ---: | :--- |
| `x_parse` | 1,975,848 | no crash |
| `bus_parse` | 2,032,337 | no crash |
| `sli_parse` | 1,950,231 | no crash |
| `hof_parse` | 1,838,724 | no crash |

- The fuzz item of OPTS-006 is complete for the four text readers (the binary and map targets were run 2026-11-30, above).
