# Career and progression: scope after the owner direction of 2027-01-02

| Field | Value |
| :--- | :--- |
| **Issue** | [OPTS-047](../../planning/issues/gaps/OPTS-047-career-and-progression.md) |
| **Owner direction** | 2027-01-02: career and progression were never a goal of the game; low priority. |
| **Status of this report** | Findings and a **proposal**. No code, vision, rule or decision changed. |
| **Method** | `git grep` for career, progression, Karriere, `OPTS-047` and `0080`, outside the generated planning views, and reading the hits. No build and no test run. |
| **Earlier research** | [Gameplay scope note, 2026-12-23](iss046-050-gameplay-scope-2026-12-23.md), section 3, which assumed career in scope. |

The owner direction contradicts four records: the vision line, decision
[0080](../../decisions/0080-iss047-career-first-slice-money-after-m0156.md) ("Career is in scope"),
the recommendation in [0099](../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md)
(line 159) to confirm 0080, and the "owner decision 2026-11-22: in scope" in
[M-0167](../../src/roadmap/phase-18/M-0167.md) (line 22).

## 1. Where the repository mentions career or progression

### Vision, decisions, roadmap, ticket

| Place | Says |
| :--- | :--- |
| `docs/src/vision.md:89` | "Single-player career mode with progression." |
| `docs/decisions/0080-iss047-career-first-slice-money-after-m0156.md:1`, `:17`, `:22` | Career in scope; first slice is money only, after M-0156. |
| `docs/decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md:151`–`:177` | Q1 (scope) open; Q2 and Q3 decided: costs and fare in the M-0156 model, the desk ledger is the single source, career reads it. |
| `docs/decisions/README.md:85` | Index row of 0080. |
| `docs/src/roadmap/phase-18/M-0167.md:1`, `:10`, `:18`–`:34` | The career milestone: proposed, not approved to start; depends on M-0156 and M-0101. |
| `ROADMAP.md:572`, `docs/src/roadmap/README.md:572` (book copy) | Open line for M-0167. |
| `docs/src/roadmap/phase-18/README.md:11`, `:34` | Phase page lines for M-0167. |
| `docs/planning/BOARD.md:194` | OPTS-047 card. `ISSUES.md` and `PRIORITY-LIST.md` list it (generated). |
| `docs/planning/issues/gaps/OPTS-047-career-and-progression.md` | `priority: high`, `severity: major`, `milestone: M-0167`, `status: backlog`. |
| `docs/src/roadmap/phase-9/flow.md:22` | Names career as a possible future menu destination. |

[M-0156](../../src/roadmap/phase-16/M-0156.md) (cash desk and change) does not name career anywhere.

### Code

| Place | What it is |
| :--- | :--- |
| `crates/opts-game/src/career.rs` (168 lines) | `Career` resource (`money_cents`, `owned_vehicles`, `shifts_done`, `xp`, `shift`; lines 45–62), `advance` (lines 92–117), `CareerPlugin` (lines 159–167). Values are placeholders with `TODO(owner)` (lines 19–33); `SHIFT_PAY_CENTS` is 0. |
| `crates/opts-game/src/lib.rs:9` | `pub mod career;` |
| `crates/opts-game/src/plugin.rs:66` | The plugin is added to the game, so it runs in every drive. |
| `crates/opts-game/src/save/sections/career.rs` (46 lines) | The `career` save section, version 1. |
| `crates/opts-game/src/save/sections.rs:15`, `:28`, `:155` | Doc table row, module, registration. |
| `crates/opts-challenge-model/src/outcome.rs:1`, `:33` | Doc comments: `ResultSink` is "the hook a career system implements". The trait itself is neutral. |

No test file names `career`. A grep of `crates/` finds no reader of `Career` outside the module and its
save section: no HUD, menu, control command or localisation string. The player sees nothing; the only
effects are log lines and one section in each save.

### Analysis documents (history, no change needed)

`docs/audit/feature-research-omsi-lotus-2026-11-22.md:16`, `:39`, `:84`, `:129`, `:205`;
`docs/src/meta/critical-review-2026-10-11.md:389`; `docs/src/meta/gap-analysis-2026-10-29.md:30`, `:43`;
`docs/research/README.md:45`, `:65`; `docs/research/vision-and-system.md:39`, `:65`;
`docs/dev/research/decision-memos-2026-12-27.md:14`, `:48`;
`docs/dev/research/project-report-2027-01/00-index.md:47` and `08-v1-criteria-and-gap.md:41`, `:87`
(recommends career after 1.0); the 2026-12-31 decision preparation and hand-back files.
"Progression" in `crates/opts-game/tests/startup.rs:1` and `crates/opts-in-game-types/src/lib.rs:48`
means state or loading progression, not career.

## 2. What a game without career needs

**Nothing else depends on career.** The dependency runs one way: career waits for the cash desk.

| Thing | Depends on career? | Without career |
| :--- | :--- | :--- |
| Cash desk (M-0156): `crates/opts-sim-passengers/src/passengers/cash.rs`, `crates/opts-bevy/src/host_callbacks.rs:42`–`:52`, `crates/opts-game/src/passengers/system.rs:65`–`:72` | No. It does not read `Career`. | Keep as is. Its ledger (`cash.rs:51`) is already the only money model in use; `Career.money_cents` is never fed. |
| Fares (M-0101, stop fares M-0170, OPTS-053) | No | Fare prices belong to the ticket pack and M-0156. Wages, fuel, depot and vehicle costs are no longer needed. |
| `SessionStats` (duration, distance) and the `counters` save section | No. Career reads them. | Keep. It already covers what a free drive can report. |
| `career` save section | It is career | Removable without a save version change: a section this build does not know is reported and carried over on overwrite (`carry_over_foreign`, `crates/opts-game/src/save/registry/restore_plan.rs:92`, tested in `crates/opts-game/tests/save_tests/compatibility.rs`). Old saves get an `unknown_sections` entry on restore. |
| Challenges (OPTS-048, M-0172), `ResultSink` | No. The challenge crates do not depend on career. | Keep the trait; reword two doc comments. A finished result is a sandbox feature, not progression. |
| M-0167 | It is career | Close as out of scope. |

Neutral sandbox features that could stay: none has to be carved out of `career.rs`. A shift counter
without pay, levels or vehicles would repeat what the session summary and `SessionStats` already give.

## 3. Options

Line counts are counts of the files today; nothing was changed or compiled.

| | (a) Remove from scope, remove the code | (b) Keep only the money model the cash desk needs | (c) Keep career as a low-priority later item |
| :--- | :--- | :--- | :--- |
| Code | Delete `career.rs` (168) and `save/sections/career.rs` (46); edit `lib.rs:9`, `plugin.rs:66`, `sections.rs:15`, `:28`, `:155`, and `outcome.rs:1`, `:33`. No test to delete. | The money model the desk needs is `cash.rs`, which is not part of career. So the code change is the same as (a). Moving `money_cents` out instead would keep a field with no writer. | None. |
| Docs | New decision; vision line; M-0167; roadmap, book copy, phase page, board, OPTS-047. | As (a), with M-0167 rewritten or closed. | Priority low on OPTS-047 and M-0167; decision 0080 amended. |
| Running cost | None | None | The plugin runs in every drive and every save carries placeholder data, with no test (against [BOARD](../../planning/BOARD.md) DoD). |
| Risk | Rework if career returns; `aa87f7f6` keeps the code in history. | As (a). | Records keep saying career is a goal, against the owner. |

A variant of (a) is to **unregister only** (remove `plugin.rs:66` and `sections.rs:155`) and keep the
files. It saves little, and it leaves public code that nothing runs and nothing tests. A Cargo feature
for it is not proposed.

### Recommendation (proposal)

**Option (a): take career out of scope and delete the code** in a separate, low-priority ticket.
Keep the cash desk unchanged; it is what is left of option (b) and needs no career code.

Reasons: the owner says career was never a goal; no player-visible behaviour, test or milestone other
than M-0167 needs the code; removal is about 215 lines plus a few references and leaves old saves
readable; keeping it (c) keeps placeholder numbers that somebody has to decide one day. "Low priority"
is read as the priority of the clean-up, not as a wish for a later career mode (question 1).

## 4. Clean room

[ADR-0002](../../src/adr/0002-clean-room-policy.md) and CLAUDE.md section 8 apply. OMSI's career sits
in a paid add-on; its store page only says that it exists
(`docs/audit/feature-research-omsi-lotus-2026-11-22.md:39`, `:195`) and is not a source for
behaviour, numbers or rules. Nothing from OMSI or LOTUS content was read for this report, and the
existing `career.rs` values are marked as OPTS placeholders.

## 5. Owner questions

1. Does "never a goal" mean out of scope (proposal), or a later item at low priority (option c)?
2. If out of scope: delete the code (proposal), or only unregister it?
3. May the vision state that OPTS is not a career game (wording below), or should line 89 just go?
4. The 1.0 report asks whether career is in 1.0 (`project-report-2027-01/08-v1-criteria-and-gap.md:87`).
   The answer "not at all" removes criterion C13. Confirm.

## Change for the owner to apply

Nothing below is applied.

**1. `docs/src/vision.md`**, in "A Game": delete line 89, `- Single-player career mode with progression.`
Under "What OPTS Will Not Be", add:

> - **A career or management game.** There is no company money to earn, no vehicle to buy and no level to reach. Selling tickets and giving change is part of driving the bus.

**2. A new decision record** (next free number, 0100 today), which supersedes 0080:

> # 0100: Career and progression are out of scope
>
> - **Status:** accepted
> - **Date:** (date of the owner's answer)
> - **Decided by:** the owner
> - **Scope:** OPTS-047; milestone M-0167; supersedes decision 0080
>
> ## Decision
> Career and progression were never a goal of OPTS. M-0167 is closed as out of scope. The career code in
> `opts-game` and its `career` save section are removed in a low-priority ticket. The cash desk of M-0156
> stays as it is; it does not feed a career.

**3. Decision 0080**, status line: `superseded by 0100`, with a link to the
new record, and the same in `docs/decisions/README.md`. In 0099, OPTS-047 Q1 is answered by 0100, and Q2 and Q3
lose their career part (fares stay with M-0156).

**4. Follow-up bookkeeping:** M-0167 status and its "owner decision 2026-11-22: in scope" line, the
roadmap lines and book copy, the phase 18 page, OPTS-047 (resolution), and the removal ticket.
