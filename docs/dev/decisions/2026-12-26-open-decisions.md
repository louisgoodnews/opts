# Open decisions, 2026-12-26 (OPTS-012, OPTS-116, OPTS-117, OPTS-158)

| Field | Value |
| :--- | :--- |
| **Status** | decided, except the one fact marked "needs owner" under OPTS-116 |
| **Date** | 2026-12-26 |
| **Decided by** | decision-maker agent (the owner asked that open decisions go to decision-maker agents) |
| **Method** | Desk check of docs, code, git history and stored gate logs at `66bf6a69`. No build and no game run was made for this record. |

## 1. OPTS-012: two files with one number

**Question.** Is `OPTS-012-berlin-spandau-labels.md` a different issue from `OPTS-012-tunnel-zones-empty-splines.md`?

**Options.** (a) Give the labels file a new issue number. (b) Same issue; leave both files. (c) Same issue; move the labels
file out of `docs/dev/issues/`, so that the number has one issue file.

**Evidence.**

- The register has one OPTS-012, the empty spline list (`docs/audit/issues-2026-11-18.md:24`, `:78`).
- The labels are step 3 of that issue's work list (`docs/dev/issues/OPTS-012-tunnel-zones-empty-splines.md:25`), and the
  issue cites the labels file as its table (`:91`, `:121`).
- The labels file is titled "OPTS-012 / M-0115: labelled tunnel sections" and holds measurements. It has no problem,
  work list or "Done when" section.
- No reference in `docs/` or `ROADMAP.md` uses OPTS-012 for a second problem.

**Decision.** (c). It is the same issue, so there is no new number. The labels file is supporting data and belongs in
`docs/dev/research/`. **The move is not done here.**

Exact move: `docs/dev/issues/OPTS-012-berlin-spandau-labels.md` to `docs/dev/research/iss012-berlin-spandau-labels.md`.

References to change in the same commit:

| File | Line | Change |
| :--- | ---: | :--- |
| `docs/src/roadmap/phase-11/M-0115.md` | 100 | path of the labels file |
| `docs/dev/issues/OPTS-012-tunnel-zones-empty-splines.md` | 91 | path of the labels file |
| `docs/dev/issues/OPTS-012-tunnel-zones-empty-splines.md` | 121 | file name |
| `docs/dev/research/iss012-2026-12-24.md` | 5 | link target becomes `iss012-berlin-spandau-labels.md`; the row should also link the issue file |
| the moved file itself | 86 | link target becomes `iss012-2026-12-24.md` |

All other mentions of OPTS-012 (board, roadmap, phase pages, audits, code comments) name the issue and stay as they are.

**Reason.** A new number would split one piece of work in two. Moving the data ends the duplicate and changes no meaning.

## 2. OPTS-116: reader commit made with `--no-verify`

**Question.** What must be done about `bd5ffc6e`?

**Options.** (a) Log the reason in the issue and record a run of the skipped gates. (b) Also redo or revert the commit.
(c) Rewrite the commit message.

**Evidence.**

- The rule asks for two things: the reason in the commit body, and the skipped gates run by hand and recorded
  (`docs/dev/BOARD.md:81-84`, DoD 11; `CLAUDE.md` section 4).
- The commit body says only that the hook "was skipped on purpose". No reason was found in the issue, the
  [review](../research/review-116-2026-12-24.md) (rows 15 and item 4), the board or related commit messages. The spec commit `fc32c573` has
  the same sentence.
- `bd5ffc6e` is in `master`, and `crates/opts-omsi-html` has not changed since (`git diff bd5ffc6e ee0f9a45` is empty for it).
- The full local gate passed on `ee0f9a45`, which contains `bd5ffc6e`: 20 modules passed, 0 failed, 0 skipped, 2026-12-26
  09:00 UTC (`local_ci.py --all --os all --strict`). It includes format, Clippy, rustdoc, docs, structure and tests. The crate's own
  tests ran in it: 5 encoding, 7 faults, 10 parse, all passed.

**Decision.** (a). The gate half is met by the run above, now recorded in the issue. No revert, no new commit of the code and
no history rewrite. The original omission stays a recorded breach of the rule; this does not make it compliant after the fact.

**Needs owner.** The missing fact: *why the hook was skipped for `bd5ffc6e` (and `fc32c573`)*. Only the person who
committed knows it, so no reason is stated here. One line in OPTS-116 closes the point.

**Reason.** The unchanged code has since passed every gate that was skipped, so there is nothing left to repair in it.

## 3. OPTS-117: the "DirectInput" comment

**Question.** Is the comment on `KeyBinding::scan_code`, "DirectInput keyboard scan code (index into the `.kyb` key-name
tables)", wrong? (`crates/opts-omsi-text/src/formats/engine_config.rs:26`; the same text in `crates/opts-model/src/keyboard.rs:21`.)
OPTS-117 itself does not use the word; it points to this comment in its Review section.

**Options.** (a) Keep it. (b) Replace it with "classic PC scan code". (c) Mark it as unknown.

**Evidence.**

- The code uses the DirectInput numbering: `dik_to_keycode` maps the codes
  (`crates/opts-bevy/src/vehicle_triggers/bindings/scan.rs:60-89`) and `vehicle_triggers/keys.rs:59` feeds it `scan_code`.
  The extended keys have single codes above 128, such as 181 for the numeric keypad's divide key (`scan.rs:65`).
- `docs/src/formats/text/engine-config.md:69` (Q-EC01) records that all 92 `[vehicles]` entries of the installed file map to a
  known DirectInput key; `crates/opts-bevy/tests/vehicle_script_bridge/real.rs:25` checks it when an install is present.
- For the `.kyb` index, `engine-config.md:31` records four matching codes, including 181. `docs/src/formats/kyb.md:62` (Q-03)
  still lists the meaning as unconfirmed.
- The comment names a numbering. The project does not call the DirectInput API for it.

**Decision.** (a). The comment is not wrong and stays; no code edit. "DirectInput keyboard scan code" is the correct wording for
`keyboard.cfg`. For the `.kyb` index the correct wording stays "probably ❓" until Q-03 is closed.

Follow-up, not done here: `crates/opts-omsi-kyb/src/lib.rs:7-9` says "DirectInput scan codes, per the spec page", but the page
says "probably". Correct wording: "probably DirectInput scan codes, open as Q-03 of the spec page".

**Reason.** The code depends on that numbering, and the recorded check of the installed file agrees with it.

## 4. OPTS-158 / OPTS-180: refresh of mirrors on other vehicles

**Question.** From ladder level 1, do mirrors on other vehicles refresh every 8th frame or every 4th?

**Evidence.**

- Player's mirrors: `MIRROR_SHED_EVERY = 4` from level 1, 2 at level 0 (`crates/opts-light-quality/src/ladder.rs:6-8`, `:50-54`).
- Other vehicles: `AMBIENT_EVERY_FACTOR = 2` (`crates/opts-bevy/src/mirrors/ambient/mod.rs:45`), and the interval is
  `mirror_every.saturating_mul(AMBIENT_EVERY_FACTOR)` (`:129-132`). `ambient/cameras.rs:103` renders on that interval.

| Ladder level | Player's mirrors | Mirrors on other vehicles |
| ---: | :--- | :--- |
| 0 | every 2nd frame | every 4th frame |
| 1 to 5 | every 4th frame | **every 8th frame** |

**Decision.** The code answers the question: **every 8th frame from level 1**. The brief for this record expected that "every 8th
frame" is not in the code. That is not so: no literal 8 exists, but the product 4 × 2 gives it. `ladder.rs` alone shows only
the player's rate. The [reconciliation note](../research/iss180-189-reconciliation-2026-12-25.md) (lines 31-33) was right.

The behaviour stays as it is. The factor of 2 predates the change (`cf07eac1`), the body of `8e925e37` states that these
mirrors follow at twice the interval, and the owner approved halving "the mirror refresh" without an exception (OPTS-180).
Whether the slower picture looks acceptable is covered by the visual check that OPTS-189 already asks for.
