# Decisions on the open owner points, 2026-12-27: hand-back

| Field | Value |
| :--- | :--- |
| **Date** | 2026-12-27 |
| **Decided by** | decision agent (owner delegation), branch `agent/decide-open-points-2026-12-27` |
| **Input** | [owner-questions-2026-12-27.md](owner-questions-2026-12-27.md); OPTS-244 to OPTS-250. `open-points-2026-12-27.md` was not on `origin/master` at the start, so it was not used |
| **Build** | none run (docs only, by instruction) |

## Decisions

| ISS | Question | Option chosen | Record | Left open, and why |
| :--- | :--- | :--- | :--- | :--- |
| OPTS-246 item 1 / OPTS-221 | `int` to `float` widening | (b) strict: no mixing; literals written `2.0` | [0076](../../decisions/0076-integer-float-strict.md) | Checker code change (`ops.rs`, `ty.rs`), fixture `vehicle_limit.script:8`, `checker.md:49-50`: follow-up in OPTS-221. Code is not changed here, so the docs describe the decided rule and the code still widens until that follow-up. |
| OPTS-246 item 2 / OPTS-221, OPTS-223 | Host surface for vehicle and person | Fields per kind now, no new field; typed handles after OPTS-223; catalogue generated from the manifest | none (ticket decision) | `throttle` unit and range, `position` type, `walk_toward` parameter type, `nearest` return type are not in the repo: supplied by OPTS-223. Typed handle by OPTS-223. Call convention by OPTS-222. |
| OPTS-246 item 3 / OPTS-240, OPTS-182 | Counting allocator | (a) `stats_alloc` as a dev-dependency; no OPTS `unsafe` | [0075](../../decisions/0075-counting-allocator-via-stats-alloc.md) (also records the OPTS-182 owner exception, which had no record) | Adding the crate: licence and supply-chain check not done here. OPTS-182's "ADR 0071" reference is corrected to 0075 and §2.10. |
| OPTS-246 item 4 / OPTS-243 | Chrono overlay tiles reuse the base parse | (b) reuse the base `MapTile`; prefetch window stays 2 | none (ticket decision; no rule changes) | Count of overlay tiles unknown: the agent cannot read the installation, and the repo has no count. Implementation (`opts-world-load`, importer) is open. |
| OPTS-245 | Git pre-commit hook | Not installed; hook rule removed (owner decision, relayed by the coordinator) | [0077](../../decisions/0077-pre-commit-hook-not-installed.md) | Nothing open. The hook scripts stay in the repository as files. |

Rule changes (owner-approved, speeds up the project; relayed by the coordinator):
- CLAUDE.md section 4: the bullet "Never bypass the pre-commit hook" is removed (its gate-skip sentence is kept); the hook mention in the test-gate bullet is removed.
- CONTRIBUTING.md: the opt-in "Git pre-commit hook" passage is removed.
- Not touched: CLAUDE.md section 2 line 45 ("Merges that fast-forward skip the commit hook") and any other rule.

Flags for the owner:
- OPTS-233 on the board cites "decision 0075" for its CLAUDE.md rewrite. 0075 is now the allocator record, so OPTS-233 needs its own number (not edited here: not my ticket).
- OPTS-245 acceptance criterion "hook README" names a file that does not exist.

## Not decided (owner's)

- Changes to CLAUDE.md rules: none made.
- Permanent deletion of data: none involved.
- Changes to the game's vision: none involved.
- OPTS-245: decided by the owner (hook not installed, rule removed); nothing open.

## Tickets and board

- OPTS-221: status row updated (in `master` through `201260ec`; decided strict). The hand-back `iss221-checker-handback.md` still says "not merged" and is not edited here; OPTS-249 tracks it.
- OPTS-223: host surface note added.
- OPTS-240, OPTS-243, OPTS-245, OPTS-246, OPTS-182: status rows and the decision sections updated.
- `docs/dev/BOARD.md`: lines for OPTS-182, OPTS-240, OPTS-243, OPTS-245, OPTS-246 updated; lines for OPTS-221 and OPTS-223 added in the 2026-12-27 open-questions block.
- `docs/decisions/README.md`: index rows for 0075 and 0076.

## Commits

- Decision records, tickets, board: `01341e89`. Hand-back: `e1ac0674`. Merge of `origin/master` with conflict resolution (OPTS-245, OPTS-246 status lines kept from this branch): see the merge commit on `master`. Hook decision 0077, rule removal: same merge.
- Merge of `origin/master` with the hook decision: `6085ec78` (gated).
- This hand-back's check section: final commit named in the hand-back message.

## Checks

`python scripts/local_ci.py --only 10-hygiene,20-docs,25-structure,30-script-tests` on the merge commit `6085ec78`: `Local CI PASSED in 341 s: 0 failed, 0 skipped`, exit 0. Modules not run: none of the four were skipped; the full gate (decision 0074 does not require it for docs-only changes) was not run.

Main checkout: see the merge step (ff-only into `C:/Users/LouisGoodnews/Documents/opts`, then push). The final head of this branch is named in the hand-back message.
