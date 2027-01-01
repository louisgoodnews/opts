# Owner briefs: OPTS-185 (frame target) and OPTS-186 (cold load of the other maps)

| Field | Value |
| :--- | :--- |
| **Tickets** | [OPTS-185](../../planning/issues/tasks/OPTS-185-perf-q6-frame-target.md), [OPTS-186](../../planning/issues/tasks/OPTS-186-perf-q7-cold-maps.md) |
| **Date** | 2027-01-01 (desk research, no build, no game run, no cargo) |
| **Status of this document** | **Proposal.** The owner decides. This brief does not record a decision and changes no ticket status, resolution or priority. |
| **Decisions already on record** | OPTS-185: 60 fps on high settings, 30 fps on low (owner, 2026-12-11). OPTS-186: measure the two other reference maps cold before any load-time decision (owner, 2026-12-11). |

Path convention: repository-relative paths, with line numbers where a claim was read in this checkout (`origin/master` at the time of writing).

**What changed since the 2026-12-24 notes.** [iss185-2026-12-24.md](iss185-2026-12-24.md) and [iss186-2026-12-24.md](iss186-2026-12-24.md) say the target is not wired and the cold maps are not measured. Both still hold. Two points are new in this brief:

1. The target is already a user setting, `graphics.light_governor_target_fps` (30 to 240, default 60). So a new setting is not needed for option A below.
2. The BOARD lines that both tickets cite for the Köln cold figure (`BOARD.md:320-322`) no longer hold that text. The board was archived on 2027-01-01 (`docs/planning/archive/BOARD-2026-12-31.md`, header at line 1). The Köln record is at `docs/planning/archive/BOARD-2026-12-31.md:329` and in `docs/src/roadmap/phase-8/M-0058.md:65-74`.

---

## Part 1. OPTS-185: which setting picks 60 fps or 30 fps?

### 1.1 Evidence

- The governor constants: `DEFAULT_TARGET_FPS = 60`, `MIN_TARGET_FPS = 30`, `MAX_TARGET_FPS = 240` (`crates/opts-light-quality/src/governor/constants.rs:3-8`). No code maps a profile or a ladder level to a target.
- The user setting: `TARGET_FPS_KEY = "graphics.light_governor_target_fps"` (`crates/opts-game/src/settings_registry/lighting.rs:38`). `target_fps_of` reads it, clamps it to 30..=240 and falls back to 60 (`lighting.rs:127-134`).
- The setting is copied live into the governor resource (`crates/opts-game/src/settings_registry/lighting/systems.rs:42-47`). The budget uses it in `target_ms` (`crates/opts-light-quality/src/governor/budget.rs:14-24`).
- **The setting is locked outside automatic mode.** The settings screen marks it inert when the light mode is not automatic (`crates/opts-game/src/settings_screen/rows.rs:50-58`). So in custom mode the user cannot change the target at all.
- Built-in profiles (`crates/opts-game/src/map_profiles/profile/builtin.rs`):
  - `performance` (lines 20-39): `light_quality_mode = custom`, `mirror_rate = 4`. It sets no target.
  - `balanced` (lines 41-53): `light_quality_mode = automatic`. It sets no target.
  - `quality` (lines 55-72): `light_quality_mode = custom`. It sets no target.
- The light ladder has levels 0 to 5 (`crates/opts-light-quality/src/ladder.rs:15-50`). The governor moves the level. Tying the target to the level would therefore make the target depend on its own output. I did not trace every caller to confirm this.
- Docs: the protocol records the pair as the target but says no frame target is a pass or fail rule until the page is accepted (`docs/src/architecture/performance-measurement-protocol.md:71-79`, and `:108-112` in §9). The lighting rule still says "at least 60 fps at all times ... with all of System 6 at its default quality" (`docs/src/architecture/lighting-system.md:404-406`). The audit has no 30 fps row (`docs/dev/audits/perf-paradigms-2026-12-11.md` §7.4, lines 427-441). Its open question is at line 462.
- Decision memo: `docs/dev/research/decision-memos-2026-12-27.md:96` says the first step is to map the target in code, without a new decision.

### 1.2 The question

Which setting decides whether a run is judged against 60 fps or 30 fps? The ticket lists three answers: an explicit setting, the ladder level, or a named preset. The code shows that the explicit setting already exists, and that the built-in presets do not carry it.

### 1.3 Options

- **A. Keep the existing setting; let the built-in profiles set its value.** Add `graphics.light_governor_target_fps` to each profile (for example 30 on `performance`, 60 on `balanced` and `quality`). The target is then visible and documented, and no new setting is needed.
  - Cost: a profile entry and its text. Profiles only write values; nothing in the profile table is checked against the governor's range.
  - Risk: `performance` is in custom mode, where the target row is locked (`rows.rs:57`). The target may then be inert on that profile. Whether the governor still runs in custom mode was not checked (`resolve.rs` was not read).
- **B. Tie the target to the ladder level.** Levels 0 to 1 get 60 fps and levels 4 to 5 get 30 fps (as the iss185 note proposes).
  - Cost: the target depends on the governor's own output. Risk: a feedback loop that nobody has tested.
- **C. Keep one 60 fps target on all settings; let the user lower it.** No code change. The "low settings" rule becomes a user choice and not a pass rule. The docs change in protocol §6 and lighting §9.
  - Risk: low settings are judged at 60 fps, which the owner's decision explicitly does not want.
- **D. Name a graphics preset as the carrier (the ticket's option C).** Not checked: the only named presets are the three profiles above, and they are map profiles, not graphics presets.

### 1.4 Most plausible option (proposal)

**Option A, with the profile mapping settled before code.** It uses the setting that already exists, keeps the ticket's "60 on high, 30 on low" wording, and puts the mapping in one table. It needs the owner to answer the locked-row question first, because the `performance` profile (the natural "low") is in custom mode. If the governor does not run in custom mode, option A on `performance` is a no-op, and the owner has to choose between making `performance` automatic, or accepting the lock (option C for that profile).

### 1.5 What the owner still has to check

1. Which settings count as "high" and "low": the three profiles, or the light quality mode, or the ladder? (The iss185 note asks the same question.)
2. Does the governor run in custom mode? If not, is `performance` allowed to become automatic?
3. The pass rule at 30 fps: the audit gives only the 60 fps figures (average below 16.7 ms, p99 below 25 ms, §7.4). The 30 fps thresholds are not written anywhere.
4. Whether the lighting rule in `lighting-system.md` §9 keeps its 60 fps wording for the default profile.
5. The reference route for 30 fps. The protocol uses Spandau and Bad Hügelsdorf (§8, `performance-measurement-protocol.md:103`).

**If the owner defers:** the governor keeps its single 60 fps default on every setting. Low settings will then be judged against a target the owner did not choose, and the frame-budget work (OPTS-165) cannot set its class budgets.

---

## Part 2. OPTS-186: measure the two other reference maps cold first?

### 2.1 Evidence

- The only cold record is Köln. The 2026-10-25 run: the first load built 124 chains in 4.3 s; a later warm load took the 125 textures from the cache in 0.2 s (`docs/src/roadmap/phase-8/M-0058.md:65-74`). The board line that holds "about 4 s cold, 0.2 s warm" is archived at `docs/planning/archive/BOARD-2026-12-31.md:329`. The current `docs/planning/BOARD.md` has no cold-cache line, so the ticket's `BOARD.md:320` is stale.
- **The Köln figure may not be the protocol's cold.** The M-0058 run measures chain generation on a first load. Whether the OS page cache was cleared is not stated. Protocol §8 requires that (`performance-measurement-protocol.md:104-105`).
- The protocol's cold method: clear the derived cache and the OS page cache. `drop_caches` needs root; if root is missing, the report must say so (§8, lines 104-105).
- The protocol names no reference maps. It names the routes Spandau and Bad Hügelsdorf (§8, line 103). The third map is Köln by inference only. OPTS-163 and OPTS-160 both say "the three reference maps" without listing them.
- The derived cache path comes from `directories::ProjectDirs` (`crates/opts-bevy/src/texture/chain_cache/store.rs:129-130`). On Linux that crate follows `XDG_CACHE_HOME` (not run here). The repo already uses this variable to isolate test dirs (`crates/opts-game/src/isolation.rs:10-26`). So an empty derived cache can be made without root. The OS page cache cannot.
- Load-time tickets waiting on the data: OPTS-163 (margin B, needs cold load on 3 maps, `OPTS-163-perf-zero-copy-omsi-read.md` margin section), OPTS-164 (`OPTS-164-perf-content-addressed-derived-data.md:73`), OPTS-168 (`OPTS-168-perf-n4-derived-store.md`). OPTS-163 recommends the same map set as OPTS-186 plus Köln (its line 82).
- No agent can run the measurement. The game data is on the owner's machine (the ticket's own note).

### 2.2 Options

- **A. The owner runs the full protocol §8 cold procedure** on two named maps, with root, five repetitions each (audit §7.3 and protocol §3). Gives a full table. Cost: owner time; root for `drop_caches`.
- **B. Owner runs a one-pass cold measurement without root.** Empty derived cache via `XDG_CACHE_HOME`, OS page cache not cleared, the report says so. Cheaper; the figure is weaker, as the M-0058 run already is.
- **C. Defer.** Take no load-time decision until A or B exists. This is what the 2026-12-11 decision already says; the cost is that OPTS-163, 164 and 168 stay blocked.
- **D. Name the maps first.** A precondition of A and B, not a separate route: the owner names two maps (and confirms Köln is the third).

### 2.3 Most plausible option (proposal)

**Option A on the same map set as OPTS-163, preceded by D.** It is the only method the protocol accepts, and the decision of 2026-12-11 already asks for it. If root is not available, use B and say in the report that the page cache was not cleared. Do not read the M-0058 Köln run as the protocol cold figure until the owner confirms its method.

### 2.4 What the owner still has to check

1. The two map names. Ticket and protocol both leave them open.
2. Whether the three reference maps are Köln, Spandau and Bad Hügelsdorf. The protocol routes suggest it, but nothing says so.
3. Root access on the measuring machine, for `drop_caches`.
4. Who runs the five frame runs and the load runs (protocol §9, line 110).
5. Whether Köln's 2026-10-25 figure followed §8. If not, re-run Köln in the same campaign.
6. Which load-time decisions this blocks: OPTS-163, 164 and 168 (ticket's list). Confirm that list.

**If the owner defers:** OPTS-163 (margin), 164 and 168 cannot be decided on the three maps. Köln alone stays the only data point.

---

## Evidence gaps (not verified in this brief)

- No frame time or load time was measured. All figures above are from the docs and the M-0058 record.
- Whether the governor runs in custom mode (`crates/opts-light-quality/src/resolve.rs` was not read).
- Whether the `directories` crate's Linux cache path follows `XDG_CACHE_HOME` (not run).
- Whether every caller of `ladder_preset` is the governor (only test callers were checked).
- Whether the 2026-10-25 Köln run dropped the OS page cache.
- The M-0183 idle-check script was not opened.
