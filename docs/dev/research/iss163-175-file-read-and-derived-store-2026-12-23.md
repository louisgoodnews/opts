# OPTS-163, OPTS-164, OPTS-168, OPTS-169, OPTS-175: file reads and the derived-data store

| Metadata | Value |
| :--- | :--- |
| **Issue(s)** | [OPTS-163](../../planning/issues/tasks/OPTS-163-perf-zero-copy-omsi-read.md), [OPTS-164](../../planning/issues/tasks/OPTS-164-perf-content-addressed-derived-data.md), [OPTS-168](../../planning/issues/tasks/OPTS-168-perf-n4-derived-store.md), [OPTS-169](../../planning/issues/tasks/OPTS-169-perf-n5-index-sidecar.md), [OPTS-175](../../planning/issues/tasks/OPTS-175-perf-c2-opts-omsi-view.md) |
| **Date** | 2026-12-23 |
| **Base commit** | `99709fa0` |
| **Scope** | Desk research: repository and public sources. No build, no game run, no OMSI installation. |
| **Status** | Research; proposals need the owner's decision |

Tags: [K] code fact read at this commit; 🌐 public literature; 📚 community fact; ❓ unverified or general knowledge. Source IDs refer to the table in the Sources section.

## 1. Summary

| Question | Answer | Confidence | Evidence section |
| :--- | :--- | :--- | :--- |
| Q1. Does `opts-omsi-reader/src/read.rs:32` sit on the map load path? | No. Its `read_file` has no production caller. The map tile read is `map_stream/parse.rs:28`, and it runs on the async pool. | high | 2.1 |
| Q1. Which whole-file reads run on the frame thread? | O3D meshes (`model/o3d_loading/load.rs:81`), textures (`model/texture_load.rs:113`), terrain and water (`tile_ground/terrain.rs:44`, `water_splines.rs:32`), and the synchronous tile fallback (`job/lookup/tiles.rs:92`). The OPTS-163 claim "the parse runs off the frame thread" holds only for tile parses. | high | 2.1 |
| Q1. Which copies can be removed safely? | About ten copies. The largest are per-line `String`s in the tile scanner, a second copy of every object on the frame thread, and a payload copy in the chain cache read. Section 2.2 lists them. | high (code), unmeasured (cost) | 2.2 |
| Q2. How does the chain cache work? | 128-bit truncated SHA-256 key, versioned file name and header, FNV-1a payload checksum, temp file plus rename, mtime LRU prune once per process, 4 GiB cap. | high | 3 |
| Q2. Other on-disk caches? | Thumbnail PNGs, the catalogue SQLite database (mtime keyed), and the settings database. No other content-hash cache exists. | medium | 3.4 |
| Q3. Is the N4 key design sound? | Partly. The chain cache already shows the pattern. It lacks a generator fingerprint that covers library versions, and it has no eviction beyond startup. Section 4 gives a proposed key. | medium | 4 |
| Q3. Are the named candidate products still computed as described? | Only two are real cold-load costs. The CPU ground composition named in the audit is not used by the game (benchmark only). | high | 4.3 |
| Q4. Hash choice | Keep SHA-256 for the key, or move to BLAKE3 (CC0 or Apache-2.0). xxHash is BSD-2-Clause but is non-cryptographic. Hashing inputs is a real warm-path cost; measure it. | medium | 5 |
| Q5. mmap safety | memmap2 docs: modification of the file in or out of the process is undefined behaviour, and truncation causes SIGBUS. Windows behaviour is only partly documented. The reused-buffer read is the safe path. | high | 6 |
| Q6. Can an OMSI text format skip unused records? | Not by offset. Record length depends on count fields and on `[version]`, and some records bind to earlier records. A tile that is loaded uses all its objects. | high | 7 |
| OPTS-163 proposal | **Measure first.** Safe copy removals as a bundle. mmap: **no-go**. | medium | 8 |
| OPTS-164 proposal | **Measure first.** Extend the cache to one product with a measured cold cost, not to all. | medium | 8 |
| OPTS-168 proposal | **Go for the design, measure first for the build.** Owner has adopted N4; the key in section 4 needs sign-off. | medium | 8 |
| OPTS-169 proposal | **No-go** as specified (offset sidecar). Measure allocation cost in the scanner first. | high | 8 |
| OPTS-175 proposal | **No-go for a new crate now.** The safe fixes need no crate. | medium | 8 |

## 2. OPTS-163: whole-file reads and copies on the load path

### 2.1 Premise check and threads

Each row states where the read runs. "Pool" is `AsyncComputeTaskPool` (`map_stream/coordinator.rs:118-123`). "Frame" is the Bevy system that advances the tile build (`tile/streaming.rs:61` `advance_tile_loading`, called from `tile_build::advance`).

| Read | file:line | Thread | Status of the ISS premise |
| :--- | :--- | :--- | :--- |
| Map tile `tile_*.map`, `std::fs::read` | `crates/opts-bevy/src/map_stream/parse.rs:28` | Pool ([K] coordinator.rs:123, max in flight from `load_job.rs:25`, `PREFETCH_IN_FLIGHT = 2`) | Correct. |
| `opts-omsi-reader` `read_file` | `crates/opts-omsi-reader/src/read.rs:32` | None on the map path. Reached only through `read_resolved` → `opts-omsi-scan::read_text_resolved` (`opts-omsi-scan/src/read.rs:16-17`), which has no production caller (tests only, `opts-omsi-scan/tests/read.rs`). | **Wrong premise.** Not on the map path. |
| O3D mesh, `std::fs::read` | `crates/opts-bevy/src/model/o3d_loading/load.rs:81` | Frame ([K] called from `tile_build`, `o3d_parts` in `opts-world-load/src/tile/meshes.rs`) | **Missing from the ISS.** Runs on the frame thread, not the pool. |
| Tile fallback, `std::fs::read` | `crates/opts-world-load/src/job/lookup/tiles.rs:92` (in `read_tile`, line 90) | Frame. Used when the prefetch has not finished (`tile_build/begin.rs:21-22`) or the tile has Chrono overlays (`tiles.rs:77-84`). | **Missing from the ISS.** |
| Texture file, `std::fs::read` | `crates/opts-bevy/src/model/texture_load.rs:113` | Frame | **Missing from the ISS.** |
| Terrain `.map.terrain`, `std::fs::read` | `crates/opts-world-load/src/tile_ground/terrain.rs:44` | Frame | **Missing from the ISS.** |
| Water, `std::fs::read` | `crates/opts-world-load/src/tile_ground/water_splines.rs:32` | Frame | **Missing from the ISS.** |
| O3D bone chunk copy | `crates/opts-omsi-binary/src/formats/o3d/chunks.rs:132` | Frame (same call chain as the O3D read) | Correct, but see 2.2 for the other copies in the same function. |

Consequence [K]: the audit's statement that the parse "runs off the frame thread" (`OPTS-163`, `audit §1.1 item 9`) is true for map tiles only. Most of the per-object cold cost (O3D, textures) is on the frame thread. The owner should weigh frame time, not only background time, when deciding whether copies matter.

### 2.2 Copies on the map tile path, and which are safe to remove

Tile path, in order (pool thread unless marked):

| # | Copy | file:line | Safe removal | Note |
| :-- | :--- | :--- | :--- | :--- |
| C1 | Whole file into `Vec<u8>` | `map_stream/parse.rs:28` | Reused buffer pool (safe). The copy itself stays, because decoding needs the bytes. | Saves one allocation per tile. |
| C2 | UTF-16 path: `Vec<u16>` then `String` | `crates/opts-omsi-scan/src/decode.rs:12-16`, `21-25` | Decode directly into the `String` with `char::decode_utf16` (safe). | Removes one intermediate buffer. Most OMSI `.map` files are UTF-16 per the code comment at `decode.rs:10`. |
| C3 | UTF-8 path: `s.to_string()` of a valid buffer | `decode.rs:35-36` | Take the `Vec<u8>` by value and use `String::from_utf8` (safe). Needs a new owned entry point, because `decode_bytes` takes `&[u8]`. | Removes one full copy. |
| C4 | Two `String`s per line of every tile block | `crates/opts-omsi-map/src/formats/map/tile/scan.rs:91` and `:93` | Borrow `&str` slices with a lifetime (`TileBlock<'a>`) (safe). `LineCursor` (`scan.rs:22-30`) takes `&[String]`, so its signature changes too. | The largest allocation count in the path, by reading. Not measured. |
| C5 | Decoded text into `MapTile` | `crates/opts-omsi-map/src/formats/map/tile.rs:81` | Not removable without streaming. Keep. | |
| C6 | Field-by-field copy from `MapTile` into `MapTileRecord`, with `clone` of strings | `crates/opts-importer/src/map_tile.rs:17-20`, `24-48`, `52` (`object_from`) | Move fields out of the owned `MapTile` instead of cloning (safe). `map_tile_from_bytes` already owns the tile. | Copies `sco_file` and other strings once per object. |
| C7 | Second full copy on the frame thread: `TileElements::from_record` clones every object and spline | `crates/opts-world-load/src/tile_parts.rs:22` and `crates/opts-importer/src/map_tile_elements.rs:35-41`; called from `tile_build/begin.rs:26` | Move, or delete once the consumers are moved (the file's own comment says S7c2 removes it) (safe). | **Frame thread.** Clones all objects of every loaded tile. |

Bone payload path, O3D (frame thread):

| # | Copy | file:line | Safe removal |
| :-- | :--- | :--- | :--- |
| C8 | Per-bone name buffer, discarded | `crates/opts-omsi-binary/src/formats/o3d/chunks.rs:118-119` | Advance the cursor instead of reading into a temporary (safe). `Cursor::read_bytes` returns a borrowed `&'a [u8]` (`crates/opts-omsi-binary/src/cursor.rs:80`), so the length check stays. |
| C9 | Per-bone entries buffer, discarded | `chunks.rs:127-128` | Same as C8. |
| C10 | Payload copy into `UnknownChunk.data` | `chunks.rs:132` | Keep the copy unless the record holds a borrow. A borrow would need a lifetime on `O3d`. Not safe to call a small change. |
| C11 | Chunk clone into the record | `crates/opts-importer/src/mesh_o3d.rs:37` and `chunk_from` at `:67-71` | Move from the owned `O3d` (safe) if `mesh_from_parsed_o3d` takes ownership. |
| C12 | Bone decode from the payload, a second time | `crates/opts-importer/src/mesh_o3d.rs:91-98` (`bone_influences_from`), `decode_bone_weights` at `crates/opts-omsi-binary/src/formats/o3d/chunks.rs:174-` | Keep. Creates the `String` names and entry vectors once per use. |

Verdict for OPTS-163: the safe copy removals are C2, C3, C4, C6, C7, C8, C9 and C11. None needs `unsafe`. Their cost is not measured. Measure them before building anything, as the owner approved.

## 3. Q2: the existing chain cache

### 3.1 What it stores and how it is keyed [K]

- Location: `~/.cache/opts/textures/` through `directories::ProjectDirs` (`crates/opts-bevy/src/texture/chain_cache/store.rs:125-131`). Module doc: `crates/opts-bevy/src/texture/chain_cache.rs:1-11`.
- Content: one block-compressed mip chain per base texture (BC1, BC2, BC3), built by `bc_chain` (`crates/opts-bevy/src/texture/bc_mips.rs:72-108`).
- Key: SHA-256 of `format code (u32) || width (u32) || height (u32) || level-0 bytes`, truncated to 16 bytes and hex-encoded (`chain_cache/key.rs:26-36`). Format code collapses sRGB and linear variants to one number (`key.rs:59-66`).
- File name: `<hash>-g<generator>.mip` (`key.rs:46-48`). Generator version is `GENERATOR_VERSION = 1` (`bc_mips.rs:25`) and is also in the header.
- Header: magic `OPTSBCM1`, generator, format, width, height, level count, payload length, FNV-1a checksum. The checksum is byte-wise FNV-1a over the payload (`chain_cache/parse.rs:5-10`).
- Validation on read: magic, every header field against the key, the level count against `full_chain_levels`, payload length against `chain_bytes`, checksum, and the payload starts with the level-0 bytes (`parse.rs:13-32`; `store.rs:38`).

### 3.2 Writes, atomicity, concurrency [K]

- Write: create the directory, write to `.<file>.<pid>.<serial>.tmp`, `sync_all`, then `fs::rename` to the final name (`store.rs:55-79`).
- Two processes writing the same key both succeed; the last rename wins, and both files hold the same valid chain.
- Failed writes are logged at debug and ignored (`store.rs:49-53`). The cache only saves time.
- Corrupt files are not deleted on read. `get` returns `None`, the chain is rebuilt, and `put` overwrites the file (`store.rs:34-45`).
- On Windows, `std::fs::rename` replacing an existing file is expected to work: ❓ general knowledge. I could not fetch the std documentation (host blocked, see Sources).

### 3.3 Eviction and versions [K]

- Prune runs once per process, on a background thread, the first time `global()` is called (`store.rs:125-139`). It deletes files of other generators and `.tmp` files older than 3600 s, then removes least-recently-used files by mtime until the total is under 4 GiB (`store.rs:83-120`).
- A hit touches the file's mtime (`store.rs:41-43`), so mtime is the LRU clock.
- Limit: the cache can grow past 4 GiB during one session. Nothing prunes after the first call. Only the first prune is run.
- Version: `GENERATOR_VERSION` must be bumped by hand when `bc_chain` changes its output (doc comment, `bc_mips.rs:23-25`). The key does not cover the texture decoder (`decode_to_rgba8`), the `texpresso` version, or the mip filter code. A change in any of those, without a bump, serves stale chains. This is the main design gap for N4.

### 3.4 Other on-disk caches [K]

| Cache | Location and key | Eviction | Note |
| :--- | :--- | :--- | :--- |
| Thumbnail PNGs | `opts-game/src/new_game_screen/thumbnails/cache.rs:31-53` (`load_thumb`), prune at `:55` | Mtime LRU, prune after each write | Key built in `cache_file`, not read for this note. Falls back to a temp directory if no cache dir. |
| Catalogue database | `opts-catalogue/src/schema.rs:13-79`: `directories` and `files` tables keyed by `mtime_sec`, not by content hash | None found | Incremental scan keyed by mtime, which the audit proposes to extend (N4). |
| Settings and profile stores | `opts-settings-io` (SQLite, config dir), `opts-game/src/hud/profile/store.rs:57` (config dir) | None | Configuration, not derived data. |
| Benchmark decode cache | `XDG_CACHE_HOME` passed to workers (`opts-benchmark/src/scenery/supervisor/pool/spawn.rs:47`) | None | Tool only. |

No other cache keys derived data by content hash. The in-memory `ContentCache` (`opts-bevy/src/model/cache.rs:30-60`) is per process.

## 4. Q3: N4 design, desk half

### 4.1 Candidate products: where computed now, and inputs

| Product | Where computed now | Inputs | Cached now? | Shared across maps? |
| :--- | :--- | :--- | :--- | :--- |
| Mip chain (BC1/2/3) | `texture/bc_mips.rs:110-141` | Level-0 bytes, format, size, generator | Yes, on disk (section 3) | Yes, by content |
| Merged instancing mesh | `opts-bevy-instancing/src/bake.rs:37` (`bake`), `:92` (`flush`); eligibility `merge.rs:51-80`. Env-gated (`opts-bevy/src/model/cache.rs:58-60`). | Part mesh, part material, placement transform per instance, merge cell size | No | **No.** The key includes the placement transform, so only identical tile compositions match. The shareable unit is the local part, not the merged group. |
| Composed ground texture (CPU) | `opts-bevy-ground/src/compose.rs:20-45` | Layers, masks, size | No | **Not used by the game.** The only caller is the benchmark `opts-benchmark/benches/ground_compose.rs:78`. The game uses a GPU blend: `mask_array` (`opts-bevy/src/ground_material/array.rs:86`) called from `opts-world-load/src/ground.rs:78`. |
| Per-tile mask array (the real current ground product) | `opts-world-load/src/ground/discover.rs:50` (`read_masks`), DDS reads at `:68` | Tile mask DDS files, layer index, slot parameters | No | Possible: keyed by DDS content hash. |
| Glass premultiply | `opts-bevy/src/glass/sync.rs:105` → `premultiplied_copy` (`glass/premultiply.rs:56`) → `premultiply_rgba8` (`premultiply.rs:8`) | Source texels, sRGB flag | One-entry memo (`premultiply.rs:50`) | Yes by content, if keyed. |
| Foliage flag | `opts-tree-foliage/src/lib.rs:102` (`is_mesh_tree`), called from `opts-world-load/src/scenery_objects/finish.rs:18` and `:49` | Material alpha modes and texture names of the `.sco` | No | Cheap pure function. Caching it is probably not worth the I/O. Measure. |
| Parsed O3D records | `model/o3d_loading/load.rs:81` (read), `opts-bevy/src/mesh/xfile/parse.rs:22` (`parse_mesh_records`) | `.o3d` or `.x` bytes | In memory only (`ContentCache::parts`, key `model.rs:63`: path, overrides, skin, repaints, slots, bend base, material model) | Yes by content. Candidate for the N4 store. |
| Parsed map tile | `map_stream/parse.rs:27-30` | Tile bytes | No | Yes by content. Candidate, but see section 7 (N5). |

Only the O3D parse and the map tile parse have a measured-looking cold cost in the R36 plan (H1, `docs/dev/plans/r36-cold-load-plan-2026-12-22.md` §2). The R36 plan says the O3D parse is the second candidate and texture work the first. Neither is measured. The ground composition named in the audit (N4, P1 item 7) is not a current cost.

### 4.2 Proposed key (proposed, for owner sign-off)

Key = SHA-256 over a canonical encoding of:

1. product kind (fixed string, e.g. `mesh.instanced.v1`);
2. generator version (integer, bumped by hand, and also a fingerprint of the crate versions of the generator's dependencies, taken from `Cargo.lock` at build time) (proposed);
3. input content hashes (per input file, SHA-256 of its bytes);
4. options that change the output (overrides, repaint, skin flag, material model, quality setting), serialised in sorted order;
5. platform fields that change output (endianness, pixel format support). Likely none for these products; state it explicitly.

The current chain key covers only items 1 (format), 3 (level-0 bytes) and 2 (generator constant), and omits the fingerprint in item 2. That is the gap.

### 4.3 Invalidation, writers, corruption, eviction

- **Invalidation:** a changed input changes the key, so no invalidation is needed for inputs. Generator changes need the version bump or the fingerprint. Test: change the generator constant and assert that the old entry is not returned (the falsifier in OPTS-168 asks for this).
- **Concurrent writers:** temp file plus rename, as in `store.rs:55-79` (already in place; reuse).
- **Corruption:** magic, header, length and checksum, as in `parse.rs:13-32`. A stronger hash than FNV (section 5) is proposed for the checksum, to catch damage across the whole payload.
- **Eviction:** the 4 GiB mtime LRU (`store.rs:83-120`) runs once per process. Proposed: prune after every N writes or when the total is measured above the cap, so the cap holds within a session. Owner decision (OPTS-187 is decided: keep 4 GiB).
- **Clean room:** the store lives in the user cache directory (as now). Nothing from OMSI is written into the repository. ADR-0002 and CLAUDE.md §8 apply to the cache contents too.

### 4.4 Public prior art

| System | Key | Store | Source and read mode |
| :--- | :--- | :--- | :--- |
| Bazel remote cache | Action digest: command, arguments, environment, declared inputs and outputs, serialised as a protocol buffer and digested. Two stores: action cache and content-addressable store (CAS) of outputs. | Digest-addressed blobs (CAS) and action results | 🌐 snippet only: `bazel.build/remote/caching` (search result, `bazel.build` fetch blocked). The SHA-256 default comes from a secondary source (CACM article), snippet only. ❓ for the exact default. |
| Unreal Engine Derived Data Cache | `FCacheKey` is a bucket plus a hash (`FIoHash`); `FCacheKeyBuilder` hashes arbitrary serialised values; the plugin version string is part of the key. | Local and shared backends | 🌐 snippet only: `dev.epicgames.com` API pages (fetch blocked). Exact hashing rules not retrieved. |
| Bevy asset processor | Processed assets store a hash of the source in their metadata; reprocessing happens only when the source or meta file changes. A transaction log recovers failed runs. Processed output lives in a separate folder. | Files in an imported-assets directory | 🌐 snippet only: `docs.rs/bevy/0.18.1/bevy/asset/processor/` (fetch blocked). The version of Bevy used by OPTS is not checked here. |

Lessons that apply: Bazel separates action identity from output identity; Bevy stores the source hash next to the output and reprocesses only on change; Unreal folds a version string into the key. The OPTS design in 4.2 follows all three.

## 5. Q4: hash choice

### 5.1 Licences and published speeds

| Option | Licence | Published speed | Source and read mode |
| :--- | :--- | :--- | :--- |
| SHA-256 (`sha2` 0.10, the crate in use) | Apache-2.0 or MIT (`sha2` README) | No figure given. Uses SHA-NI on x86 when detected at run time (fetched). | 🌐 `raw.githubusercontent.com/RustCrypto/hashes/master/sha2/README.md` (fetched) |
| BLAKE3 | CC0 1.0 or Apache-2.0 (fetched) | README gives no GB/s figure (fetched). One chart on a 2019 Cascade Lake-SP CPU, values not in the text. | 🌐 `raw.githubusercontent.com/BLAKE3-team/BLAKE3/master/README.md` (fetched) |
| xxHash (XXH3 / XXH128) | Library BSD-2-Clause. The `xxhsum` CLI is GPLv2 and must not be used or vendored. | XXH3 AVX2 59.4 GB/s, SSE2 31.5 GB/s, XXH128 AVX2 57.9 GB/s, on an i7-9700K with Clang 10 `-O3`, and a memcpy reference of 28.0 GB/s (fetched). Not the owner's CPU. | 🌐 `raw.githubusercontent.com/Cyan4973/xxHash/dev/README.md` (fetched) |
| BLAKE3 vs SHA-256, single-thread 64 KiB | — | One post: OpenSSL SHA-256 1816 MB/s, BLAKE3 AVX2 4898 MB/s, BLAKE3 AVX-512 8754 MB/s. Whether SHA-NI was active is not stated. | 📚 snippet only: `bugs.python.org/msg415948` (search result) |

Notes:
- The owner's CPU is an i9-11900K (audit §2.1). Whether it has the SHA extensions was not checked. ❓. Check with `grep -o sha_ni /proc/cpuinfo | head -1` on that machine before relying on any SHA-256 number.
- A cryptographic hash is only needed against adversarial collisions. The cache is local and written by the user's own process, so xxHash would be enough for the key. Keep SHA-256 or BLAKE3 for the key if the store may ever be shared, which the ADR-0002 rule forbids for OMSI content. Proposed: keep SHA-256 (no dependency change), or BLAKE3 if measurement shows the key hash dominates warm loads.

### 5.2 Is hashing inputs a cold-load cost, and what does the code do now?

- Yes, potentially. `ChainKey::new` hashes the full level-0 bytes on every call to `prepare_block_compressed`, before the cache lookup (`bc_mips.rs:124`), so a warm hit pays the hash too.
- Then the warm path reads the whole chain file (`store.rs:36`), runs FNV-1a over the payload (`parse.rs:5-10`, byte-wise, so slow), compares the level-0 prefix (`store.rs:38`), and copies the chain again (`store.rs:44`, `chain.to_vec()`). All of this is on the frame thread (section 2.1).
- Cost estimate, not measured: for a 2048 × 2048 BC1 base (2 MiB level 0), SHA-256 at 1 to 2 GB/s takes about 1 to 2 ms per texture (inference from the throughput above; SHA-NI status unknown). Multiplied by the textures of a load, this can be the same order as the warm load time. Measure it.
- Easy wins that keep the format: remove the `to_vec` copy (`store.rs:44`), and read the header before the payload so a mismatched key is rejected without reading the whole file. Changing the checksum changes the file format and needs a generator bump.

## 6. Q5: memory mapping

- Safety (fetched, `raw.githubusercontent.com/RazrFalcon/memmap2-rs/master/src/lib.rs`): `Mmap` docs say that if the underlying file is modified "in or out of process", the result is undefined behaviour, and the mitigations are "platform specific and limited". Truncation "will cause SIGBUS (or equivalent)". `MmapOptions::map_if_safe` is documented as verifying that the file cannot be modified or truncated; the wording is quoted from the docs, not checked against the implementation.
- Windows: the same source says `no_probe_handle` "only has an effect on Windows". It gives no Windows warning about files changing while mapped. ❓ general knowledge: Windows usually stops other processes from truncating or deleting a mapped file, but other writers can still change bytes, so the UB rule still applies.
- Unsafe policy [K]: `[workspace.lints.rust] unsafe_code = "deny"` (`Cargo.toml:171`). The crates `opts-omsi-reader` (`src/lib.rs:14`) and `opts-bevy` (`src/lib.rs:17`) repeat `#![deny(unsafe_code)]`. A local exception has precedent: `opts-game/src/entry.rs:50-51` (`#[allow(unsafe_code)]` with a comment), and in tests `opts-omsi/tests/fuzz_parsers.rs:18`.
- OPTS-182 says "ADR 0071 records the exception". That is wrong. `docs/decisions/0071-replay-format.md` is the replay format record. The repository has ADRs 0064 and 0070 to 0073 and no unsafe ADR. ADR 0066 for C2 does not exist yet.
- Safe variant [K]: a buffered read into a reused buffer. `coordinator.rs:123` spawns one closure per tile, so reuse needs a pool owned by the coordinator (for example `Mutex<Vec<Vec<u8>>>`). The gain is the allocation only. The copy into the buffer stays. A zero-copy result without `unsafe` needs a streaming parser over `Read`, which the text parser does not have.

## 7. Q6: N5, can an OMSI text format skip unused records?

Evidence is the repository's own tile format notes (`docs/src/formats/map/tiles.md`, read in full for the relevant parts) and the parser code. OMSI files are not opened for this note.

- **Record length is not fixed.** `[object]` has a count field for string variables. The record length is 9 + 2 (version 14) + N + 1 or 2, and N ranges from 0 to 33 or more (`tiles.md:101-106`). A reader must read the count to find the end.
- **Layout depends on `[version]`.** Version 10 changes `[spline]` (one connection field instead of two) and `[rule]` (`tiles.md:77-79`). Spline records have 14, 15 or 17 lines (`tiles.md:79`).
- **Positional fields skip blank and comment lines**, but string values are taken literally (`tiles.md:391-399`; `scan.rs:22-30`). A byte index must reproduce this rule to find field boundaries.
- **Records bind to earlier records.** `[varparent]` attaches to the previous object (`tile/parse.rs:31-33`, `prev_object`). `[rule]` attaches to the current owner (`rule_owner`, `parse.rs:42-49`). `[attachObj]` names a carrier spline or object. Skipping one record can change how the next one is read.
- **Chrono overlays select by reference.** `[relabel]` and similar entries name an object of the base tile; 98.6 % resolve in the base tile (`tiles.md:183`). This needs an ID lookup, not a file offset.
- **A loaded tile uses every object.** `tile_build/steps/objects.rs:15-40` iterates all `b.tile.elements.objects` and spawns each one. No distance filter is applied at tile level. Splines, rules and attachments are consumed too (`tile_build` and `opts-world-load` consumers, about 40 references).

Conclusion: an offset index cannot skip records. It needs a sequential scan that reads count fields and version, which costs about the same as the current block scan minus float parsing. The 2 to 5 times estimate (audit N5) has no basis for loaded tiles, because nothing is unused. Where the time goes is undetermined; the allocation cost of C4 is the first suspect. Unused records exist only for tiles that are not loaded, and those are not parsed by the streamer.

## 8. Proposals per issue

| Issue | Proposal | Reason | Decisive measurement (exact procedure) |
| :--- | :--- | :--- | :--- |
| OPTS-163 | **Measure first.** Do the safe copy removals as one bundle, measured against the baseline. **mmap: no-go.** | Copies C2–C9 and C11 are safe and cheap. Cost unknown. mmap needs `unsafe` and gains little for files this small (not measured). | Run the parser bench (`opts-benchmark/benches/parsers.rs`) on a fixed set of tiles before and after. Cold load of three maps with the stream trace (`scripts/streaming-perf.py run`, `docs/src/architecture/streaming-performance.md:16`). Decision rule: proceed if read plus copy spans (`map_stream` read, `o3d.read_parse`, `tex.read`) sum to more than 10 % of the cold load wall time on at least two maps. The 10 % threshold is a proposal for the owner. |
| OPTS-164 | **Measure first.** Extend the cache to one product with a measured cold cost (parsed O3D records or the mesh build), not to all five. | The ground product named in the audit is not computed by the game. The merged mesh is not shareable across maps. | Warm versus cold on three maps, store on and off, five repetitions, as in `r36-cold-load-plan` §3 (protocol `performance-measurement-protocol.md`). Also log `bc_chain_stats()` (`bc_mips.rs:44`), which is not yet logged. |
| OPTS-168 | **Go for the design (section 4.2), measure first for the build.** Owner has adopted N4; this note only supplies the key and the invalidation rules. | Key needs a generator fingerprint, which the current chain cache lacks. | Falsifier as in OPTS-168: warm at least 2 times faster on two of three maps. Add a test that a generator change misses the cache. |
| OPTS-169 | **No-go** as specified (offset sidecar). Measure the scanner's allocation cost first. | Records are not seekable (section 7), and loaded tiles use all records. | Count allocations of `scan_tile_blocks` on one tile with a counting allocator (precedent: `opts-omsi/tests/fuzz_parsers.rs:18`). Then time the scanner with and without C4. A sidecar is worth building only if a loaded tile's parse is dominated by work on records the build discards, which section 7 says does not happen for loaded tiles. |
| OPTS-175 | **No-go for a new crate now.** The safe fixes need no crate. Keep the mmap option closed until a measurement justifies `unsafe`. | Gains are unmeasured. A new L1 crate with a reader and sidecar would serve only OPTS-169, which is no-go. ADR 0066 would be needed. | Same as OPTS-163. A crate is reconsidered only if the bundle in OPTS-163 leaves a read share above the threshold. |

Owner decisions these depend on: whether the 10 % threshold is right; whether Chrono-overlay tiles should use the prefetch (today the base parse is discarded and read again, `job/lookup/tiles.rs:74-84`, doc comment on `take_prefetched_tile`).

## Still open

| Question | Who or what can settle it | Exact next step |
| :--- | :--- | :--- |
| Share of cold load in file reads and copies | Owner, on an idle machine (protocol §1 gate) | Stream trace on Köln, Spandau and the third map; sum the read and copy spans; compare with wall time (section 8). |
| Cost of the chain-cache payload checksum and the level-0 hash | Owner or a bench on the owner's CPU | Criterion bench of `ChainKey::new` and `checksum` on a 2 MiB level-0 buffer; check `sha_ni` in `/proc/cpuinfo`. |
| Whether the per-line allocations (C4) dominate the tile scan | Owner or a bench | Count allocations with the counting allocator on one tile; time `scan_tile_blocks` with `&str` borrowing in a branch. |
| Whether Chrono overlays are common enough to matter | Owner's installation (not available here) | Count tiles with active overlays in the owner's install with the existing catalogue scan. |
| Windows behaviour of `fs::rename` replacement and of mapped files | Windows machine | Test: rename over an open file for a reader; check the MS documentation for `MoveFileExW`. |
| Exact hashing rules of Unreal DDC and Bazel's default hash | Fetch access to `dev.epicgames.com`, `bazel.build` | Retry once the hosts are allowed; search results are snippets only. |
| Whether the other two reference maps show the same H1 split | Owner's installation | R36 plan §3 protocol on each map. |

## Follow-ups for other files

| File | Line or claim | What is wrong or stale |
| :--- | :--- | :--- |
| `docs/dev/audits/perf-paradigms-2026-12-11.md` §1.1 item 9 and §3.4 row `opts-omsi-reader` | "read.rs:32 … every map tile" | `read.rs:32` is not on the map path. Map tiles are read at `map_stream/parse.rs:28`. |
| same audit §1.1 item 7 and §4 | "`compose_tile_ground` … runs from the tile build on the frame path (`tile_ground/terrain.rs:82`)" | Wrong. `terrain.rs:82` calls `compose_tile_material`, which uses the GPU mask array (`ground.rs:78`). `compose_tile_ground` has no production caller. |
| same audit §1.1 item 9 | "The parse already runs off the frame thread" | True for map tiles only. O3D and texture reads run on the frame thread (section 2.1). |
| same audit §6 | "next free ADR number is 0065, the directory ends at 0064" | Out of date. The directory has 0064 and 0070 to 0073. 0065 to 0069 are free. |
| `docs/dev/issues/OPTS-182-perf-q3-unsafe-policy.md` | "ADR 0071 records the exception" | Wrong. `docs/decisions/0071-replay-format.md` is the replay format. No ADR records the unsafe exception yet. |
| `docs/src/roadmap/phase-20/M-0192.md:43` | "any unsafe mmap needs Q3 and ADR 0071" | Same error as above. |
| `docs/dev/issues/OPTS-164-perf-content-addressed-derived-data.md` | "`docs/dev/BOARD.md:135`" for the 4 GiB LRU | The line is `BOARD.md:136`. Line 135 is an unrelated repaint item. |
| `docs/dev/issues/OPTS-163-perf-zero-copy-omsi-read.md` | "The parse runs off the frame thread" | True for map tiles only (section 2.1). |
| `crates/opts-bevy/src/texture/bc_mips.rs:23-25` | Generator doc says "bump on any change of its output" | The key does not cover the decoder or `texpresso` version (section 3.3). The rule depends on humans remembering to bump. |
| `crates/opts-omsi-scan/src/read.rs:16-17` | `read_text_resolved` | No production caller. Dead code except tests. |
| `docs/dev/BOARD.md` line for M-0188 / OPTS-160 | M-0188 names "`is_known` scans the queue" | Not checked in this note (outside scope). |

## Sources

| ID | Title | URL | How read | Accessed 2026-12-23 |
| :-- | :--- | :--- | :--- | :--- |
| S1 | memmap2 crate, `src/lib.rs` (Mmap docs) | https://raw.githubusercontent.com/RazrFalcon/memmap2-rs/master/src/lib.rs | fetched | 2026-12-23 |
| S2 | BLAKE3 README | https://raw.githubusercontent.com/BLAKE3-team/BLAKE3/master/README.md | fetched | 2026-12-23 |
| S3 | xxHash README | https://raw.githubusercontent.com/Cyan4973/xxHash/dev/README.md | fetched | 2026-12-23 |
| S4 | RustCrypto `sha2` README | https://raw.githubusercontent.com/RustCrypto/hashes/master/sha2/README.md | fetched | 2026-12-23 |
| S5 | Bazel remote caching (official) | https://bazel.build/remote/caching | snippet only (search); fetch blocked (host does not resolve) | 2026-12-23 |
| S6 | Bazel remote caching, CACM article | https://cacm.acm.org/practice/using-remote-cache-service-for-bazel | snippet only (secondary source for SHA-256 default) | 2026-12-23 |
| S7 | Unreal Engine Derived Data Cache API, `FDerivedDataCacheInterface::BuildCacheKey` | https://dev.epicgames.com/documentation/unreal-engine/API/Developer/DerivedDataCache/FDerivedDataCacheInterface/BuildCacheKey | snippet only; fetch blocked | 2026-12-23 |
| S8 | Bevy asset processor module | https://docs.rs/bevy/0.18.1/bevy/asset/processor/ | snippet only; fetch blocked | 2026-12-23 |
| S9 | Python bug tracker, SHA-256 and BLAKE3 timing post | https://bugs.python.org/msg415948 | snippet only | 2026-12-23 |
| S10 | BLAKE3 methodology page | https://blake3.vercel.app/methodology.html | snippet only; not used for any figure | 2026-12-23 |
| S11 | Rust std `fs::rename` | https://doc.rust-lang.org/std/fs/fn.rename.html | not read; host does not resolve | 2026-12-23 |
| S12 | memmap2 docs.rs page | https://docs.rs/memmap2/latest/memmap2/struct.Mmap.html | not read; host does not resolve | 2026-12-23 |

Hosts that did not resolve in this session: `bazel.build`, `docs.rs`, `doc.rust-lang.org`, `dev.epicgames.com`. Not retried.

---

## Spike answer, 2026-12-27 (OPTS-169)

Desk-only answer. Nothing was built or timed in this spike.

- **Question (OPTS-169):** can an offset index give zero-parse record views of OMSI text files with at least 2× speed-up for used records, and is the index build cheaper than what it saves on the first load?
- **Answer:** no-go for the offset sidecar as specified. Section 7 holds: records are not seekable (record length depends on count fields and on `[version]`, and some records bind to earlier ones), and a loaded tile uses every object (`tile_build/steps/objects.rs:15-40`). For loaded tiles there is no unused record to skip, so the 2× falsifier cannot be met by construction. The sidecar could only help tiles that the streamer never parses, and it does not parse those.
- **Open, measurement:** whether the per-line allocations of the tile scanner (`crates/opts-omsi-map/src/formats/map/tile/scan.rs:70`, `scan_tile_blocks`) dominate the parse. Procedure: section 8, OPTS-169 row. Allocation counting needs an allocator policy first. Carried by [OPTS-241](../../planning/issues/tasks/OPTS-241-perf-tile-scan-allocation-count.md), blocked by [OPTS-240](../../planning/issues/tasks/OPTS-240-owner-decision-unsafe-counting-allocator.md).
- **Open, owner:** whether Chrono-overlay tiles should reuse the prefetched base parse instead of reading it again (`job/lookup/tiles.rs:74-84`). Carried by [OPTS-243](../../planning/issues/tasks/OPTS-243-owner-decision-chrono-overlay-tile-prefetch.md). It bears on the read cost, not on the sidecar answer.
- **Decision status:** the sidecar is closed as no-go. The scanner allocation count is still required before any tile-scanner change; it is not required for the sidecar answer.
