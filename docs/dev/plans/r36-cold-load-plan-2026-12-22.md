# R-36 cold model load: profiling plan (M-0090, decision Q-SP01)

| Metadata | Value |
| :--- | :--- |
| **Date** | 2026-12-22 |
| **Milestone** | [M-0090](../../src/roadmap/phase-10/M-0090.md) (R-36, "cold model load, Q-SP01, is open") |
| **Field report** | [R-36 entry](../../src/quality/field-report-2026-10-13.md) |
| **Protocol** | [performance measurement protocol](../../src/architecture/performance-measurement-protocol.md) (status: proposed, not yet accepted) |
| **Base commit** | `23ee0091` |
| **Status** | Plan only. Nothing measured, nothing changed in code. Hypotheses are marked as such. |

This plan asks for no code change yet. It names where a cold model load spends its time, which stage is the
likely cost, which measurement settles it, and which decision the owner has to take. Every claim about the
current code is a file and line pointer in this worktree (`agent/r36-profiling-plan`, base `23ee0091`).

## 1. Stages of a cold load

"Cold" means the object's O3D parts are not in the in-process parts cache and its textures are not in the
on-disk mip-chain cache. The in-process caches live for one game process; the only data that survives a
restart is the mip-chain cache.

| # | Stage | Where (file:line) | What it does |
| :-- | :--- | :--- | :--- |
| S0 | Entry | `crates/opts-bevy/src/model/o3d_loading.rs:25-116` | `o3d_parts`, `o3d_parts_bent`, `o3d_skinned_parts`, `o3d_skinned_parts_slots` all go to `o3d_parts_impl` (line 118), which opens a `TraceScratch` and closes it with the scene-trace note (line 121-124). |
| S1 | Parts-cache lookup | `crates/opts-bevy/src/model/o3d_loading/load.rs:13-31`; key `parts_key` at `crates/opts-bevy/src/model.rs:63`; map `ContentCache::parts` at `crates/opts-bevy/src/model/cache.rs:54` | Builds the key from path, overrides, skin flag, repaints, slots, bend base and the material model. A hit returns cloned `ModelPart`s (`cached` in the trace). The map is in memory only. |
| S2 | File read | `load.rs:81-89` | `std::fs::read` of the `.o3d`. Failure is recorded as `read-failed`. |
| S3 | Parse | `load.rs:91-103` calls `parse_mesh_records` at `crates/opts-bevy/src/mesh/xfile/parse.rs:22` | Turns the bytes into `O3dRecord`s (vertices, indices, materials). |
| S4 | Decode and validate | `crates/opts-bevy/src/model/o3d_loading/validate.rs:6-57`; `decode_exact_record` at `crates/opts-importer/src/mesh_o3d/parsed.rs:62` | Descrambles the vertex positions where the layout is keyed, rejects unreadable or implausibly large meshes (`protected` set), and sets the normal-recompute counter. |
| S5 | Split into meshes | `crates/opts-bevy/src/model/o3d_loading/part_builder/mod.rs:21-34` calls `o3d_to_bevy_meshes_by_material_slots` at `crates/opts-bevy/src/mesh/by_material.rs:40` | One Bevy mesh per material slot. Also under the `o3d.meshes` span. |
| S6 | Texture resolution | `crates/opts-bevy/src/model/texture_load.rs:142` (`texture`); `find_texture` at `texture_load.rs:85-108`; `decode_texture` at `texture_load.rs:111-150` | Searches the folders for the exact name, then the same stem with five other extensions in every folder, then a name search over the install. Reads the file, decodes it (`tex.read`, `tex.decode`), builds the mip chain (`tex.prepare_mips`), adds it to the image store (`tex.assets_add`). |
| S6a | Mip chain for block-compressed textures | `crates/opts-bevy/src/texture_filter.rs:157` calls `prepare`, which calls `prepare_block_compressed` at `texture_filter.rs:186` (defined in `crates/opts-bevy/src/texture/bc_mips.rs`, about line 110); `bc_chain` at `bc_mips.rs:72` | On a hit, the chain is read from the disk cache (`crates/opts-bevy/src/texture/chain_cache.rs`, `chain_cache/store.rs`, directory `~/.cache/opts/textures/`, 4 GiB cap). On a miss, the level-0 bytes are decoded, a sRGB-correct chain is built, and levels 1.. are re-encoded with `texpresso`. The result is written back. |
| S7 | Texture composition | `crates/opts-bevy/src/model/o3d_loading/part_builder/texture_and_material.rs:64-100` (`compose_transmap_glass`, `compose_alpha` span at line 83); `compose_alpha` at `crates/opts-bevy/src/model/overrides/alpha.rs:5`; lighting at `part_builder/texture_and_material/lighting.rs:25`; glass split at `part_builder/texture_and_material/glass.rs:17`; opaque copy at `texture_load.rs:31-56`; clamp at `texture_load/clamped.rs:12` | Combines a base texture with its transparency or light map. Results are cached per pair in `ContentCache::composed` and `lit` (`cache.rs:43-51`). The first use of a pair pays for both decodes and a new mip chain. |
| S8 | Materials and assembly | `part_builder/materials.rs`, `part_builder/assemble.rs:6` (`build_slot_part`), `part_builder/glass_copy.rs` | Builds `StandardMaterial`s and glass materials, assembles the `ModelPart`s, stores them in `ContentCache::parts` (`load.rs:71`). |
| S9 | Trace note | `crates/opts-bevy/src/model/trace.rs:41-92` | Writes stage, read, parse, decode and build milliseconds per mesh file to the scene trace (`st::note_mesh`). Costs nothing when the trace is off. |

Stages S6, S6a and S7 run per texture. A model of one family shares most of them, so the first model of each
family pays and the rest hit `texture`, `composed` or `parts`.

What is persisted: only S6a (the mip chains, `chain_cache.rs`). Parse results (S3), decoded meshes (S4-S5),
composed textures (S7) and built parts (S8) are rebuilt on every process start.

## 2. Likely cost (hypothesis)

**Hypothesis H1:** on a cold start the largest single cost is texture work, S6 to S6a: the file reads, the
image decode, and above all the mip-chain build on a chain-cache miss (`bc_chain` with `texpresso`).
Parsing (S3) is the second candidate. Mesh decode and split (S4-S5) are less likely.

Why:

1. The only disk-persisted derived data is the mip-chain cache, and it is the only cache whose cold and warm
   states differ by a whole process restart. The BOARD records Köln at about 4 s cold and 0.2 s from the
   chain cache (`docs/dev/BOARD.md:136`, `:314`). That gap is the chain build plus its decode, not the O3D
   parse.
2. The streaming study splits the cold model time of the loading phase (`o3d.parts_miss`, 4.5 s over about
   1,100 loads on one map, at most 62 ms each) and says texture reads, decodes and mip chains are about half
   of it (`docs/src/architecture/streaming-performance.md:42`). The other half is not split there; it is
   mostly mesh parse and build, which is the second candidate.
3. The mip-chain module is the only CPU-heavy texture stage named as such in its own docs
   (`crates/opts-bevy/src/texture/bc_mips.rs:1-13`: decode, chain, re-encode per level).
4. Per-load averages are small (about 4 ms per `o3d.parts_miss`), so the cold time is the sum of many
   medium stages, not one outlier. That argues for measuring a split, not guessing a single culprit.

Against H1: the study does not split decode from chain build, and `o3d.compose_alpha` (S7) also counts in the
same bucket. H1 is wrong if parse (S3) or mesh build (S5) is above half of `o3d.parts_miss`.

The 0.3 to 0.9 s `o3d.parts_miss` frames in the loading phase with no tile build in them (Q-SP01, the
streaming study §3 point 4) are a separate question. Those frames may be vehicle and character loads after
the terrain stage, and the stream-trace span does not name the model. Section 3 closes that gap first.

## 3. Measurement to run first

**Gap:** the `o3d.parts_miss` span does not name the model (Q-SP01 in
`docs/src/architecture/streaming-performance.md:83`), and no existing bench covers textures or mip chains.
The existing benches are `meshes` (O3D parse on synthetic input, `crates/opts-benchmark/benches/meshes.rs`),
`xfiles` and `parsers`. They cover S3 only, and only synthetically. So the first measurement is the existing
stream-trace plus the scene trace, run on real maps.

**Existing hooks:**

* Stream trace: `cargo build --release -p opts-game --features stream-trace`, then
  `scripts/streaming-perf.py run <label> <map>`. It writes one JSON line per frame to `OPTS_STREAM_TRACE`,
  with the spans `o3d.read_parse`, `o3d.meshes`, `o3d.parts_miss`, `o3d.compose_alpha`,
  `o3d.body_glass_split`, `tex.read`, `tex.decode`, `tex.prepare_mips`, `tex.assets_add`
  (`docs/src/architecture/streaming-performance.md:16`, `:157-160`). The driver uses throw-away XDG
  directories, so the mip-chain cache starts empty in each run.
* Scene trace per file (M-0087): the `read_ms`, `parse_ms`, `decode_ms` and `build_ms` fields of each mesh note
  (`trace.rs:76-89`); design in `docs/src/architecture/scene-trace.md`.
* Mip-chain totals: `bc_chain_stats()` (`crates/opts-bevy/src/texture/bc_mips.rs:44`) returns `built`,
  `cached` and `micros`. It is not written to any log yet, so reading it needs a small logging change (which
  is a code change, not part of this plan).

**Protocol** (`performance-measurement-protocol.md`; sections 1, 2, 3, 5, 8):

1. Idle machine: run `python3 scripts/measure_gate.py` immediately before each run. Exit code 3 means the
   1-minute load is 2 or higher: record the run as invalid, do not use it. Paste its JSON line unedited.
2. Cold: an empty chain-cache directory (throw-away `XDG_CACHE_HOME`, as the driver does) and, where root is
   available, `drop_caches` before the run. Where root is not available, the report says so (§8).
3. Warm: the second run, with the chain cache filled by the cold run and the OS page cache as it is. Warm
   covers the disk cache only; the in-process caches are empty again in a new process. Say so in the report.
4. Five repetitions per case, each cold and warm, same build, same quality, same map. Report average,
   median, and the spread (lowest to highest). The protocol's five-repetition rule is for frame runs (§3);
   applying it to load time is this plan's choice, for the owner to confirm.
5. Maps: the three reference maps (§8). Köln is the one with a recorded number; the other two are open
   (`BOARD.md:314`).
6. What to record per run: the load wall time (the `pre` split of the trace), the sum of each `o3d.*` and
   `tex.*` span over the load, the count and sum of `o3d.parts_miss`, the `bc_chain_stats` values if logged,
   the scene-trace stage times per file, the commit hash, and the gate JSON line.

**Decision rule for H1** (written before the run): H1 holds if `tex.prepare_mips` plus `tex.decode` plus
`tex.read` is larger than `o3d.read_parse` plus `o3d.meshes` on the cold runs, and the cold-minus-warm gap is
in the `tex.prepare_mips` span. Otherwise the cost is parse or mesh build and §5 changes.

No `perf` and no `gdb -p`: ptrace is blocked in the sandbox (protocol §5).

## 4. Decision for the owner

1. **Accept the protocol page.** Its sections 6 and 7 are not pass or fail rules until it is accepted. The
   load targets there are estimates: Köln cold below 4 s (the current figure is about 4 s, so Köln sits at the
   line), Köln warm below 0.2 s, and the other two maps not yet measured. The owner decides whether these
   become pass or fail rules.
2. **Persistence scope.** If H1 holds, a cheap change is to extend the existing chain cache. If the
   measurement shows the parse or the mesh build dominates, the owner must choose a new persisted format for
   built O3D parts. That is a serialization format with an invalidation key that includes the material model,
   repaints, overrides, skin flag, slots and bend base (`model.rs:63`, `load.rs:13-24`). It carries a risk of
   stale parts, so it is the owner's call and not this plan's.
3. **Worker threads for texture and model preparation** (streaming-performance steps 3 and 4). The study
   already holds this as a separate decision with Q-SP01 (`streaming-performance.md:152`). The owner decides
   whether it is worth the shared-cache work it needs.
4. **Accept the current time** if the measured cold load is inside the accepted target. Then R-36 closes
   with the numbers, and no code step follows.

## 5. Next code step (only if H1 holds)

Step 1 (instrumentation, no behaviour change): add the model path to the `o3d.parts_miss` span (the open
Q-SP01 item), and log `bc_chain_stats()` once per load. The test that should fail first:
`crates/opts-bevy/src/model/tests.rs`, a test that a parts-miss record carries the model path. On the parent
commit the span has no such field, so the test fails on the assertion text. Record that text in the commit body
(CLAUDE.md §4).

Step 2 (the fix, chosen by the owner under §4.2 and §4.3):

* **Option A: prime the mip chains off the load path.** The test that should fail first is in
  `crates/opts-bevy/src/texture/bc_mips/tests.rs`: after a prime call on an image, the next
  `prepare_block_compressed` on it adds to `cached`, not to `built`. On the parent commit there is no prime
  call, so the test does not compile; record the error.
* **Option B: persisted built parts.** The test that should fail first is a round trip in
  `crates/opts-bevy/src/model/tests.rs`: build the parts of one `.o3d` with a fresh `ContentCache`, store them,
  read them back with another fresh cache, and assert equal vertex counts and material keys. On the parent
  commit no store exists, so the assertion `store.get(&key).is_some()` fails.

Each step needs the full gate in its worktree and the exit code read by hand (CLAUDE.md §5), and the board and
milestone bookkeeping under §6.

## 6. Open items

* No code has been run here. The sizes and times above are from the documents named, not from a run in this
  plan.
* The disk on the workstation was short during this session (about 1.5 GB free), so no build was made. The
  measurement must wait for a machine with room for a release build with `stream-trace`.
