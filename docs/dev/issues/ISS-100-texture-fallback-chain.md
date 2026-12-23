# ISS-100: Settle the texture fallback chain against the spec and the code

| Field | Value |
| :--- | :--- |
| **Issue** | ISS-100 (knowledge hub strategy, 2026-11-27) |
| **Severity** | major (decides which textures render, and where a missing texture is hidden) |
| **Milestone** | none yet; to be assigned by the owner |
| **Status** | partly done 2026-12-01 in `dfc7c169` (on `integration`, not yet on master). Implemented: `find_texture` tries the exact name, then the stem with `dds`, `bmp`, `tga`, `png`, `jpg` (each folder before the next extension), then a same-named file elsewhere in the install; every step stays inside the install root. A missing name is reported once per name (`reported_missing`); every miss still counts for the missing-texture sentinel. Against `textures.md`, the spec records only `.bmp` to `.dds` (T204); the other steps and the name search are an OPTS superset, kept as an owner decision (decision (c)). Tests: `texture_fallback_chain`. Open: the in-game OMSI fallback test (runtime, not run). Earlier: open, reported 2026-11-27; code path, install counts and log evidence in `docs/dev/research/iss100-texture-chain-2026-11-29.md`; desk research 2026-12-23, see Research below. |

## Problem

The spec and the code do not use the same texture fallback.

- Spec: `docs/src/formats/textures.md` lines 52–55 say that when a `.bmp` is missing, OMSI loads a `.dds` with the same base name, and that no other extension is in the chain (Q-TX01, marked resolved by Mutation Kit 2, test T204).
- The same paragraph (line 52) counts 888 files where a `.jpg`, `.png`, `.tga` or `.psd` name has a `.dds` of the same base name. The counts describe the install, not OMSI's load behaviour. The paragraph does not say whether OMSI uses those substitutions.
- Code: `crates/opts-bevy/src/model/texture_load.rs` `find_texture` (lines 75–80) tries the exact name, then `dds`, `bmp`, `tga`, `png` and `jpg` in each folder, and then a same-named file anywhere under the install (`find_by_name`).
- Two more readers use the same broad list: `crates/opts-world-load/src/road_surf_load.rs` and `crates/opts-catalogue/src/extract/refs.rs` (`texture_candidates`), as report 04 Code-vs-spec row 2 records.

Report 04 Q-R03 asks which fallbacks OMSI really runs. It is rated 🟡 Medium. The code's leniency means a texture that OMSI reports as missing can render in OPTS.

## Goal

The fallback rule that OMSI runs is recorded with a test ID, and the code either follows it or records the difference as a decision.

## Next

1. Run a behavioural test in the game, with a missing `.tga` and a present `.dds` of the same base name, and with a missing `.jpg` and a present `.dds`. Use our own fixture files. Never copy an OMSI asset into the test (ADR-0002 §3 and §5).
2. Record the result as a Mutation Kit test ID in `textures.md` and close Q-R03 or mark it open.
3. If OMSI's rule is the narrow one, either restrict `find_texture` to it (code owner review, sequential build rule), or write the broader chain into `textures.md` as a deliberate OPTS deviation and into the function's doc comment.
4. Apply the same rule in `road_surf_load.rs` and `refs.rs`, or record why they differ.
5. Explain the 888-substitution sentence in `textures.md` line 52: say whether it is an install count (`[C]`) and whether OMSI uses it (`❓` until tested).

## Done when

- [ ] A test ID for the fallback result is recorded in `textures.md`, with its tag. Not done: the runtime test (Next 1) has not been run. `textures.md` cites T204 only, not re-tested.
- [ ] `find_texture`, `road_surf_load.rs` and `refs.rs` follow the recorded rule, or a written deviation exists in `textures.md` and in each function's doc comment. Partly done: the deviation is written in `textures.md` (OPTS line). Not done: the function doc comments and the code (no code change in this review).
- [ ] Q-R03 is closed in a new report or left open with its remaining case named. Left open: whether OMSI tries `.tga`, `.png` or `.jpg` alternates before logging a miss (see the research note, section 6).
- [x] Line 52 of `textures.md` states whether the 888 substitutions are an install count or a load rule. Done 2026-11-29: an install sample count, not a load rule.

## Research (2026-12-23)

Desk research note: [iss051-100-106 community facts](../research/iss051-100-106-community-facts-2026-12-23.md).

- Answered: no community source found lists OMSI's fallback extensions. One German forum reply says `.bmp` first, then other formats; it conflicts with the spec and is unverified (section 3).
- Still open: Q-R03 (whether `.tga`, `.png` or `.jpg` alternates are tried). The runtime test (fixtures plus log check) is restated in section 3 of the note and is not run.
- Stale line numbers: `find_texture` is now at `texture_load.rs:85`, not 75-80 (section 7 follow-ups).
