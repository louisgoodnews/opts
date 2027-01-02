---
id: OPTS-100
type: task
title: "Settle the texture fallback chain against the spec and the code"
status: blocked
resolution: null
priority: high
severity: major
milestone: null
epic: null
blocked_by: []
relates_to: []
commits: [dfc7c169]
labels: []
created: 2026-11-27
updated: 2027-01-02
---

# OPTS-100: Settle the texture fallback chain against the spec and the code

| Field | Value |
| :--- | :--- |
| **Issue** | OPTS-100 (knowledge hub strategy, 2026-11-27) |
| **Severity** | major (decides which textures render, and where a missing texture is hidden) |
| **Milestone** | none yet; to be assigned by the owner |
| **Status** | blocked: the in-game fallback test (Q-R03) needs a game run (decision 0095, OPTS-100 Q3) |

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

Desk research note: [iss051-100-106 community facts](../../../dev/research/iss051-100-106-community-facts-2026-12-23.md).

- Answered: no community source found lists OMSI's fallback extensions. One German forum reply says `.bmp` first, then other formats; it conflicts with the spec and is unverified (section 3).
- Still open: Q-R03 (whether `.tga`, `.png` or `.jpg` alternates are tried). The runtime test (fixtures plus log check) is restated in section 3 of the note and is not run.
- Stale line numbers: `find_texture` is now at `texture_load.rs:85`, not 75-80 (section 7 follow-ups).

## Decision brief (2026-12-31)

### Q1. Is the broad fallback chain OMSI's rule, or a deviation?

The code tries the exact name first, then `dds`, `bmp`, `tga`, `png` and `jpg` in each folder (`crates/opts-bevy/src/model/texture_load.rs:85-99`, list at line 89, verified), then a same-named file anywhere under the install. The spec says only `.bmp` to `.dds` (`docs/src/formats/textures.md:52-55`, as the ticket cites; not opened here).

Options:
- (a) Keep the broad chain as a documented OPTS deviation, until a game test runs. Benefit: textures load that OMSI might load; no change now. Cost: a miss that OMSI reports can render in OPTS. Risk: hides a missing texture.
- (b) Narrow `find_texture` to `dds` and `bmp`. Benefit: matches the spec. Cost: a code change, with the sequential build rule; textures that OMSI does load through other names would break. Risk: high without the game test.
- (c) Run the game test first (Q3), then choose (a) or (b). Benefit: decided by observation. Cost: a game run. Risk: low.

Recommendation: (c), with (a) as the interim. Not (b) before the test.

Owner provides: the choice, and the game test (Q3).

### Q2. Apply the same rule to the two other readers?

Readers: `crates/opts-world-load/src/road_surf_load.rs` and `crates/opts-catalogue/src/extract/refs.rs` (both exist, verified; their lines not opened). Options: (a) align both with the rule Q1 decides; (b) record why they differ. Recommendation: (a) once Q1 is answered.

### Q3. Runtime test: does OMSI try `.tga`, `.png` or `.jpg` before it logs a miss?

Open (ticket Next 1; Done-when line 53). Needs a game run with our own fixtures (never OMSI assets, ADR-0002 §3 and §5, CLAUDE.md §8). Owner provides: the game run, the fixtures made by OPTS, and the log check.

### Q4. Where is the test ID recorded?

Once Q3 is run, the result is written into `textures.md` with its tag (Done-when line 53). Owner provides: nothing beyond Q3.

If the owner defers: the broad chain stays as an OPTS deviation, and Q-R03 stays open.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: The game test decides; until then the broad chain stays, labelled as an OPTS deviation; see [0095](../../../decisions/0095-owner-decisions-2027-01-02-formats-and-evidence.md).
- **Q2.** Decision 2027-01-02: Both readers follow the rule that Q1 settles; see [0095](../../../decisions/0095-owner-decisions-2027-01-02-formats-and-evidence.md).
- **Q3.** Open on 2027-01-02, not decided. Recommendation: Run the test with OPTS's own fixtures; see [0095](../../../decisions/0095-owner-decisions-2027-01-02-formats-and-evidence.md).
- **Q4.** Decision 2027-01-02: The result and its ID go into `textures.md`; see [0095](../../../decisions/0095-owner-decisions-2027-01-02-formats-and-evidence.md).

## Blocked (2027-01-02)

2027-01-02 swarm b04: blocked, the in-game fallback test (Q-R03) needs a game run (decision 0095, OPTS-100 Q3)

- [ ] Test ID in `textures.md`: needs the game run with OPTS's own fixtures.
- [x] Written deviation: `textures.md` and the doc comments of `find_texture`, `beside_names` (`road_surf_load.rs`) and `texture_candidates` (`refs.rs`) (`dfc7c169`, `22672f1c`, `75af1db4`).
- [ ] Q-R03 stays open: whether OMSI tries `.tga`, `.png` or `.jpg` before it logs a miss.
