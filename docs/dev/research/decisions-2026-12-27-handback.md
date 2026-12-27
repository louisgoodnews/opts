# Decisions on the open owner points, 2026-12-27: hand-back

| Field | Value |
| :--- | :--- |
| **Date** | 2026-12-27 |
| **Decided by** | decision agent (owner delegation), branch `agent/decide-open-points-2026-12-27` |
| **Input** | [owner-questions-2026-12-27.md](owner-questions-2026-12-27.md); ISS-244 to ISS-250. `open-points-2026-12-27.md` was not on `origin/master` at the start, so it was not used |
| **Build** | none run (docs only, by instruction) |

## Decisions

| ISS | Question | Option chosen | Record | Left open, and why |
| :--- | :--- | :--- | :--- | :--- |
| ISS-246 item 1 / ISS-221 | `int` to `float` widening | (b) strict: no mixing; literals written `2.0` | [0076](../../decisions/0076-integer-float-strict.md) | Checker code change (`ops.rs`, `ty.rs`), fixture `vehicle_limit.script:8`, `checker.md:49-50`: follow-up in ISS-221. Code is not changed here, so the docs describe the decided rule and the code still widens until that follow-up. |
| ISS-246 item 2 / ISS-221, ISS-223 | Host surface for vehicle and person | Fields per kind now, no new field; typed handles after ISS-223; catalogue generated from the manifest | none (ticket decision) | `throttle` unit and range, `position` type, `walk_toward` parameter type, `nearest` return type are not in the repo: supplied by ISS-223. Typed handle by ISS-223. Call convention by ISS-222. |
| ISS-246 item 3 / ISS-240, ISS-182 | Counting allocator | (a) `stats_alloc` as a dev-dependency; no OPTS `unsafe` | [0075](../../decisions/0075-counting-allocator-via-stats-alloc.md) (also records the ISS-182 owner exception, which had no record) | Adding the crate: licence and supply-chain check not done here. ISS-182's "ADR 0071" reference is corrected to 0075 and §2.10. |
| ISS-246 item 4 / ISS-243 | Chrono overlay tiles reuse the base parse | (b) reuse the base `MapTile`; prefetch window stays 2 | none (ticket decision; no rule changes) | Count of overlay tiles unknown: the agent cannot read the installation, and the repo has no count. Implementation (`opts-world-load`, importer) is open. |
| ISS-245 | Git pre-commit hook | Not installed | none | Install is shared config for all worktrees and runs a full clippy and rustdoc build on every commit; no test commit possible here (no cargo). Next step in the ticket: install in a session that holds the build lock, one test commit. |

CLAUDE.md: one note added under section 4 (the hook is not installed in this clone). No rule changed.

## Not decided (owner's)

- Changes to CLAUDE.md rules: none made.
- Permanent deletion of data: none involved.
- Changes to the game's vision: none involved.
- ISS-245: if the owner judges the hook too heavy, CLAUDE.md section 4 would change. That is the owner's call.

## Tickets and board

- ISS-221: status row updated (in `master` through `201260ec`; decided strict). The hand-back `iss221-checker-handback.md` still says "not merged" and is not edited here; ISS-249 tracks it.
- ISS-223: host surface note added.
- ISS-240, ISS-243, ISS-245, ISS-246, ISS-182: status rows and the decision sections updated.
- `docs/dev/BOARD.md`: lines for ISS-182, ISS-240, ISS-243, ISS-245, ISS-246 updated; lines for ISS-221 and ISS-223 added in the 2026-12-27 open-questions block.
- `docs/decisions/README.md`: index rows for 0075 and 0076.

## Commits

- Decision records, tickets, board, CLAUDE.md note: `01341e89`.
- This hand-back: see the merge message on `master`.

## Checks

Recorded in the merge step below (filled in from the run).
