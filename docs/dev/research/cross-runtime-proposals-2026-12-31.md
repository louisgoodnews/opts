# Cross-cutting proposals to lower OPTS and Anima runtime cost (2026-12-31)

| Metadata | Value |
| :--- | :--- |
| Scope | Desk research on `origin/master` (`ecc9fc5f`): code paths named below, the perf and audit notes, the architecture pages, `crates/opts-benchmark`. No build, no game run, no new measurement. |
| Not repeated here | The per-ticket verdicts of [perf-backlog-state-2026-12-31.md](perf-backlog-state-2026-12-31.md) (OPTS-159, 161, 163, 164, 165, 168), the gate options of [gate-optimisation-2026-12-27.md](gate-optimisation-2026-12-27.md), the spawn and allocation notes. Those are cited, not restated. |
| Tags | **[V]** checked by grep or file read in this worktree. **[D]** taken from a repository doc, not re-run. **[W]** web search, snippet level. |

## 0. Summary

| # | Proposal | Cost it targets | Kind | Layer (CLAUDE.md §9) |
| :- | :--- | :--- | :--- | :--- |
| P1 | Derive the DXT chain-cache generator version from the generator sources instead of a hand-bumped constant | Cold-load time when the cache is stale or wrongly warm | code | L2 `opts-bevy` texture (OPTS-164) |
| P2 | Remove the post-restore `touch` of all crate sources by making fixtures resolve at run time | Full workspace recompile after every worktree removal (gate time) | code + rule change | test support, L3 benchmarks and tests |
| P3 | Replay recorded flights as the benchmark input for frame and stream measurements | Measurement noise (the 53 % swing of [audit §4](../../src/architecture/performance-measurement-protocol.md)) | code + measurement | L3 `opts-benchmark`, `opts-game` |
| P4 | Predict per-step cost from history and let the stream budget spend by predicted ms, with an AIMD correction | Frame spikes and time-to-last-tile | code | L2 `opts-stream-budget` |
| P5 | A provenance record for every performance number in the docs, checked by `planning.py check` | Rework caused by stale premises (four open tickets already) | documentation + tool | tooling, no crate |
| P6 | Record per-module and per-step wall time in the local gate logs, as measurement only | Unknown gate cost per module | measurement | tooling (`scripts/ci`) |
| P7 | Meter Anima rule steps per tick in the same ledger as the frame budget | Script-side cost, not yet measured | measurement, then code | L2 `opts-sim`, Anima runtime |

Order I recommend: P5 and P3 first (they make every later number checkable), then P1 and P2 (cheap, low risk), then P4 once the baseline exists, then P6 and P7 as measurements. P2 changes a rule in CLAUDE.md, which is an owner decision (CLAUDE.md §11).

---

## 1. Proposals

### P1. Generator version from a fingerprint, not a constant

- **Target.** The chain cache key is `ChainKey::new(format, w, h, base, GENERATOR_VERSION)` with `GENERATOR_VERSION: u32 = 1` (`crates/opts-bevy/src/texture/bc_mips.rs:25`, `:124`) [V]. The key omits the decoder and `texpresso` versions [V, as in perf-backlog §2.4]. A code change that alters output without a bump gives a warm hit with wrong mips; a bump that is not needed drops the whole 4 GiB cache.
- **Measure.** Two tests: (a) change the mip filter constant in a scratch branch, run without a bump, expect a miss (fails today); (b) a comment-only change must keep all keys. Count hits and misses over a Köln cold and warm load (perf-backlog §2.4 quotes 4 s cold and 0.2 s warm [D]).
- **Effect and uncertainty.** Removes one class of silent wrong output and the manual bump. The speed effect is small: the cache already serves warm loads. Uncertain: how much of the "cold" Köln 4 s is chain building, which the note in §2.4 of perf-backlog calls "mostly" [D].
- **Risk.** A fingerprint over too many files (for example the whole `opts-bevy` tree) causes needless misses. Fingerprint only the files that define the output (the mip and decode code and their dependency versions from `Cargo.lock`).
- **Prior art.** Searched [W]: content hash plus tool version in a cache key is the usual pattern (WeaveFFI, Kiln, Maudit, OxyMake). Not novel for this project either, which is why it is not in "Novel solutions".

### P2. Run-time fixtures instead of the post-restore touch

- **Target.** CLAUDE.md §1 and §4 tell every agent to run `find crates -name '*.rs' -exec touch {} +` after a worktree is removed. The reason is that test binaries in a shared target directory embed `CARGO_MANIFEST_DIR` of the removed worktree, so tests fail with NotFound [V, CLAUDE.md §4]. The touch forces a recompile of every crate, which is a large cost on each removal. 27 uses of `CARGO_MANIFEST_DIR` exist in `crates`, 24 files use `env!("CARGO_MANIFEST_DIR")` [V], which is the compile-time form.
- **Fix.** Fixtures resolve with `std::env::var("CARGO_MANIFEST_DIR")` at run time. Cargo sets this variable for test binaries it runs (to verify on this toolchain). Then no touch is needed.
- **Measure.** Count the crates recompiled after a worktree removal, before and after, and the wall time of the next `cargo test -p opts-benchmark` run. Check that no fixture test changes result. Open: does every affected test run under `cargo test` only? Tests run as plain binaries from another tool would lose the variable.
- **Effect.** Removes the touch rule and the recompile it causes. The size of the saving is not measured. Uncertain: I did not confirm it against the toolchain.
- **Risk.** Low for code; the rule change is the real decision (owner, CLAUDE.md §11). Keep the touch rule until the change is measured.
- **Prior art.** Searched [W]: Cargo fingerprints use mtimes and dep-info, and a touch forces a rebuild (rust-lang cargo source). Cargo discussions note that mtime-based freshness is fragile. Nothing found about moving fixtures to run-time lookup in this case. Not novel as a technique.

### P3. Replay recorded flights as benchmark input

- **Target.** Run-to-run noise. The audit saw up to 53 % swing for identical code under other load (performance-measurement-protocol §4 [D]). Spandau and Gladbeck numbers in instancing-research §6 come from a machine at load 20 to 80 [D].
- **Idea.** `determinism-replays.md` defines a fixed step, fixed reduction order and seeded RNG [V, sections 1–3, 8]. A recorded input stream (one flight per map, fixed route and seed) can be replayed as the benchmark. The same replay then gives the same work each run, so the variance that remains is machine noise, which the protocol already handles with repetitions.
- **Measure.** Coefficient of variation over five runs of a live drive versus a replay, on the same idle machine; frame time, stream stage times and draw counts. Also a state hash at the end of the replay to prove the work is the same.
- **Effect.** Smaller variance for stream and frame regressions; the gain is measured by the CV, not assumed. Uncertain: whole-frame time depends on the GPU and on asset loading timing, so replay fixes only the simulation side. Expect frame-time CV to fall less than sim CV.
- **Risk.** Determinism of the renderer path is not in the determinism doc (it covers simulation). Any `Rayon` use in the replay path must stay on the bit-equality tests (determinism doc §5, §6).
- **Prior art.** Searched [W]: replay-based testing exists in games (Unity InputEventTrace, Unreal replay, Godot community seed plus input script). Replay for frame-time regression of a renderer is not found. Partly known, so it is not in "Novel solutions" as a new approach.

### P4. Predicted-cost stream budget with an AIMD correction

- **Target.** The frame budget is a wall-clock limit of 8 ms plus an entity cap of 500 (`crates/opts-stream-budget/src/frame.rs`, `TILE_SPAWN_ENTITY_CAP`, `charge()`, `with_entity_cap()` [V, perf-backlog §2.5]). The entity cap counts entities, not time; the merger flush and eviction are not budgeted [V]. A fixed cap cannot tell a cheap tile from an expensive one.
- **Idea.** Keep an exponentially weighted moving average of measured ms per step class and per map (terrain material, surfaces, objects, O3D read, texture), and charge the budget with the predicted ms, not the count. When a frame overruns the target, the budget shrinks additively per frame and grows again when frames have headroom (AIMD). The budget then follows the machine and the map without a tuned constant.
- **Measure.** Worst frame, p99, frames above 50 ms and time-to-last-tile (the owner's 30 % metric, perf-backlog §2.5 [D]) on the Spandau flight, five repetitions, against the entity-cap baseline. Needs P3 replays for a fair comparison. Gate the merge on the measured worst-frame and time-to-last-tile, not on a model of the prediction error.
- **Effect.** Unknown. Possible gain in p99 on dense maps, possible loss in time-to-last-tile if the budget shrinks too often. The 2026-10-18 worst frame is 36.9 ms after step 2 [D], so the gain may be small; the baseline decides.
- **Risk.** Prediction lag: a step class that suddenly gets expensive overruns one frame. Keep the wall-clock limit as a hard ceiling. Needs a cost-class model and tests for the predictor.
- **Prior art.** Searched [W]: AIMD-style controllers with predicted cost appear in render-video streaming research (CVPR 2024 workshop), and a forum thread asks whether streaming budgets should scale with FPS. The EWMA predictor for engine asset streaming was not found. Search was limited to two queries, so "not found" is not proof of absence.

### P5. Provenance for every performance number in the docs

- **Target.** Stale premises. Four open tickets rest on numbers that predate later code: OPTS-161 (the named function has no game caller), OPTS-163 (the Chrono double read is gone), OPTS-165 (the 40 to 80 ms spawn frames predate step 2), OPTS-243 [V/D, perf-backlog §2]. The 166 ms → 36.9 ms record in streaming-performance §8–§9 is from master `547fec4`, before the entity cap [D].
- **Idea.** Each performance figure in `docs/src` and `docs/dev/research` carries a small provenance line: master commit, machine and load average, repetitions, and the command. `planning.py check` (or a new check beside it) compares the commit with the newest commit that touches the files the figure describes, and lists figures older than that change as stale.
- **Measure.** Count of figures with provenance and of stale ones, before and after a first pass over `docs/src/architecture/streaming-performance.md`, `instancing-research.md` and `performance-measurement-protocol.md`. Falsifier: if the check reports more than a third of the figures stale on the first run, the tags are too coarse.
- **Effect.** Fewer decisions taken on old numbers; no speed effect by itself. Cost is a documentation discipline, which CLAUDE.md §10 already asks for ("a stale doc is a defect").
- **Risk.** Provenance lines are noise if nobody keeps them. The check must be advisory first.
- **Prior art.** Searched [W]: the literature asks for benchmark disclosure schemas (version, subset, grader, environment) and reports low disclosure in agent benchmarks. I found no tool that ties a performance claim to a commit and flags it when the code moves. Searched, and I report the search as limited (one query).

### P6. Gate wall time as measurement, not as a gate

- **Target.** The gate cost is known only from logs (gate-optimisation §1: 60-test 1 048 to 3 001 s). Each module's time is in `target/local-ci/` but not summarised across runs.
- **Idea.** `local_ci.py` writes one line per module per run (module, start, duration, load average, whether it compiled) into a file under the scratch folder, and `--fast --strict` prints the table. No threshold, no failure; the owner reads the trend.
- **Measure.** Ten gate runs on the same commit give the spread per module. That spread tells whether any gate-speed claim is above noise.
- **Effect.** Enables the choices in gate-optimisation §2–§3 with data. No direct speed effect.
- **Risk.** Low. Must not write to `/tmp` (CLAUDE.md §3).
- **Prior art.** Not searched. Expected to be ordinary CI timing logs.

### P7. Anima steps per tick in the frame ledger

- **Target.** Anima runs inside a simulation step with no threads; a sequence runs until its next `wait` each tick, and the order is fixed by identity (docs/src/anima/04-time-and-rules.md §4.1, §4.2 [V]). ADR-0061 section 12 names a budget for `event` and `tick` [D, cited by 03-world.md review]. No per-rule cost is measured; `crates/opts-benchmark/benches/script_vm.rs` covers the OPTS script VM only [V].
- **Idea.** Count VM steps per rule and per tick and feed the count into the same ledger as P4, so one budget covers reactions and streaming. Measurement first: the counts per map from a replay (P3).
- **Measure.** Steps per tick and time per step at the fixed 64 Hz step, on one replay of the dense map.
- **Effect.** Unknown; depends on how much Anima runs. Not yet written in code, so the gain is zero until Anima has a runtime.
- **Risk.** Anima has no runtime in the repository yet (the language docs and the ADR are the spec [V]); design work here could be wasted. Hence measurement only until the runtime exists.
- **Prior art.** Not searched.

---

## 2. Novel solutions

The table states for each approach whether I believe it is new for this project and whether I searched.

| Approach | Believed new for OPTS | Prior art searched? | Result |
| :--- | :--- | :--- | :--- |
| P5: provenance tag on each performance figure in the docs, checked against the commit that changed the code | yes | searched (one query) | no tool found; the literature asks for disclosure schemas |
| P4: EWMA-predicted cost per step class, with an AIMD correction on the stream budget | yes for this project | searched (two queries) | AIMD in render-streaming research; predictor not found; search limited |
| P3: recorded flights as the benchmark input for stream and frame regressions | no (in games) / yes for this project | searched (one query) | replay testing in games is known |
| P1, P2, P6: fingerprint cache keys, run-time fixtures, gate timing logs | no | searched for P1 and P2; not searched for P6 | known patterns |
| P7: Anima steps counted in the frame ledger | yes | not searched | — |

## 3. Open questions

1. Does Cargo set `CARGO_MANIFEST_DIR` for every test binary on this toolchain? P2 depends on it.
2. How much of the cold Köln 4 s is chain building (P1) versus mesh and O3D work? Needs the trace of perf-backlog §6.
3. Owner: is a CLAUDE.md change to the touch rule (P2) acceptable, and which time budget is the target for P4?
4. Owner: should P7 wait until Anima has a runtime?

No measurement was run. Every speed statement above is an expectation until the named measurement exists.
