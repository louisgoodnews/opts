# OPTS-164: design and measurement plan for the derived-data store

| Metadata | Value |
| :--- | :--- |
| **Issue** | [OPTS-164](../../planning/issues/tasks/OPTS-164-perf-content-addressed-derived-data.md) (with OPTS-168, the N4 store) |
| **Milestone** | [M-0193](../../src/roadmap/phase-20/M-0193.md) |
| **Date** | 2026-12-31 |
| **Base** | `origin/master` at the time of the branch `agent/iss164` |
| **Scope** | Design and measurement plan only. No store code, no game run, no OMSI files read. |
| **Builds on** | [iss163-175 file read and derived store](iss163-175-file-read-and-derived-store-2026-12-23.md) §3, §4; [decision memos](decision-memos-2026-12-27.md) §164 |

Tags: [K] code fact checked at this base; [P] proposal for the owner to confirm; [?] open.

## 1. Current state [K]

- The chain cache (`crates/opts-bevy/src/texture/chain_cache/`) keys a block-compressed mip chain by SHA-256 over format, width, height and level-0 bytes, truncated to 128 bits (`key.rs:24-33`). The generator is a hand-bumped constant, `GENERATOR_VERSION = 1` (`bc_mips.rs:25`), written only into the file name (`key.rs:43`). No dependency version is in the key.
- The key hashes the full level-0 buffer before the lookup (`bc_mips.rs:124`), so a warm hit pays the hash too.
- Merged instancing meshes are not cached. `StaticMerger::bake` transforms vertices into world space (`bake.rs:56-70`), so the placement is baked into the data. The merged mesh is therefore shareable only between identical tile compositions.
- The ground composition named in the audit is used only by a benchmark (`opts-benchmark/benches/ground_compose.rs:78`). The game uses the GPU blend.
- Parsed O3D records are cached in memory only (`ContentCache::parts`, `model.rs:63`). This is the only derived product that is both shareable by content and kept out of the disk cache.

## 2. Decisions I can make (proposals, owner may overrule)

| # | Decision | Reason |
| :--- | :--- | :--- |
| D1 | **Key = SHA-256 over a canonical encoding of:** product kind (fixed string, for example `mesh.part.v1`), generator version, generator fingerprint, input content hashes, output-changing options (sorted), platform fields (stated even when empty). | Matches the note §4.2. Every input that changes the bytes is in the key, so no invalidation step is needed for inputs. |
| D2 | **Generator fingerprint** = a hash of the generator's dependency versions from `Cargo.lock`. | Closes the gap that the chain key has today. **Needs a `build.rs`** (none exists in `opts-bevy`). Per CLAUDE.md §4 a `build.rs` change runs the whole-workspace gate, so this is a cost to plan for. A hand-bumped constant alone is the fallback. |
| D3 | **Hash: keep SHA-256** (no new dependency). Revisit BLAKE3 only if the measurement in §4 shows the key hash dominates a warm load. | A local cache needs no collision resistance against an attacker. The speed of SHA-256 on the owner's CPU is unknown until `sha_ni` is checked (note §5.1). |
| D4 | **One store module** next to the chain cache: same temp-file-and-rename writes, same header (magic, kind, generator, payload length, checksum), same user cache directory. Files go to `<cache>/opts/derived/<kind>/<hash>-g<gen>.bin`. | Reuses the atomic write and corruption handling that already work. A new kind is a new folder, not a new format. |
| D5 | **Corruption:** a short, mismatched or bad-checksum file is ignored and rebuilt. Checksum stays FNV until measured; a stronger one needs a format bump. | Same rule as today. |
| D6 | **Eviction:** keep the 4 GiB cap (OPTS-187). Prune after every N writes (N = 64 proposed) instead of once per process. | The cap then holds within a long session. |
| D7 | **Switch for measurement:** an environment variable, `OPTS_DERIVED_STORE=off`, which the measurement uses for the store-off runs. A setting comes later if the store ships. | The acceptance test needs store on and off in one build. |
| D8 | **Clean room:** the store holds only data derived on the user's machine from files the user owns. Nothing is written into the repository; test fixtures are synthetic. | ADR-0002 and CLAUDE.md §8. |
| D9 | **Warm-path cost:** drop the `to_vec` copy (`store.rs:44`) and read the header before the payload. These keep the file format. | Cheap wins, measured with the rest. |

## 3. Question on the first product [?]

The owner decision (2026-12-11) names the instancing mesh. The code does not support it as the first step as written:

- The merged mesh includes the placement, so two maps rarely produce the same key. The hit rate across maps is probably low.
- The shareable unit is the **local part mesh**, before the bake. Its key is the O3D content hash plus the options in D1, and it is the same across maps.

**Proposal [P]:** measure the cold cost of three candidates (O3D parse, part mesh build, texture chain with the hash cost split out). Pick the one with the largest cold cost that is also shareable by content. If the part mesh wins, the store is built for it, and the merged mesh stays uncached. **The owner must confirm this change from "instancing mesh" to "part mesh".**

## 4. Measurement plan (for the owner's machine)

This run had no game, no installed maps and no `game.lock`/`heavy.lock` rights, so no number here is evidence.

1. **Gate:** `python3 scripts/measure_gate.py` before each run. A 1-minute load of 2 or more makes the run invalid (`performance-measurement-protocol.md` §1).
2. **Cases:** three maps (Köln, Spandau and a third to be named), store on and off, five repetitions each, cold and warm.
3. **Cold split:** the stream trace (`scripts/streaming-perf.py run`), with the spans `o3d.read_parse`, `tex.read`, and the instancing bake span. Log `bc_chain_stats()` (`bc_mips.rs:44`), which is not logged yet.
4. **Key cost:** a Criterion bench of `ChainKey::new` on a 2 MiB level-0 buffer, and `grep -o sha_ni /proc/cpuinfo | head -1` on the owner's machine.
5. **Pass rule (OPTS-168 falsifier):** warm at least 2× faster than cold on two of three maps, outside the run-to-run spread (protocol §3). Otherwise the store is not built.
6. **Test:** a generator change (or a changed dependency in the fingerprint) must miss the cache. The test is written before the store, and it fails on an empty store.

## 5. Prior art and novelty

- **Not novel:** content-addressed keys with a generator version, temp-file-and-rename writes, and an LRU cap are standard (Bazel remote cache, Unreal DDC, Bevy asset processor; all named in note §4.4).
- **Searched in this run:** no. This run used the snippet-level sources of the 12-23 note and did not search again.
- **Proposed but not checked against prior art:** D2's fingerprint of `Cargo.lock` dependency versions inside the key. I have not seen it in the sources I have; treat it as a choice for the OPTS build, not an established method.

## 6. Open questions for the owner

1. Confirm the first product: part mesh instead of merged instancing mesh (§3).
2. Which three maps count for the "two of three" rule, and who runs the game measurement (needs the installed maps and the build locks).
3. Is a `build.rs` for the `Cargo.lock` fingerprint acceptable, given that it runs the whole-workspace gate?
4. Does the 4 GiB cap cover all derived kinds, or does the store get its own budget?
5. Is the store env-gated for now (D7), or does it become a setting when it ships?

## 7. Risks

- **No win:** the warm path may be dominated by the level-0 hash and the FNV checksum, not by the parse. Then the 2× target fails for a reason the store cannot fix. The measurement in §4 is the first check.
- **Low hit rate:** merged meshes rarely match across maps (§3).
- **Stale data:** a dependency change without a fingerprint would serve old bytes. D2 closes this only once the `build.rs` exists.
- **Disk growth:** parsed records are larger than the source files. The cap holds only if D6 is implemented.
- **Shared machine:** the measurement needs the build and game locks of another session (CLAUDE.md §4).
