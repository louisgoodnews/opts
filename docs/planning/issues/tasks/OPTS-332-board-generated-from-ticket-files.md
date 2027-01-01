---
id: OPTS-332
type: task
title: "Generate the board from the ticket files (kanban view), so board, roadmap and priority list show the same status"
status: done
resolution: completed
priority: high
severity: null
milestone: null
epic: null
blocked_by: []
relates_to: [OPTS-251, OPTS-333]
commits: [71df3e09]
labels: [planning, tooling]
created: 2027-01-01
updated: 2027-01-01
---

# OPTS-332: Generate the board from the ticket files (kanban view), so board, roadmap and priority list show the same status
## Description

`docs/planning/BOARD.md` is hand-written (decision [0059](../../../decisions/0059-template-alignment-decisions.md) D4, kept by [0093](../../../decisions/0093-template-structure-adopted.md)). It is 478 cards, and the audit of 2027-01-01 found 77 cards the checkers cannot read, 22 open cards under "Recently Done", 19 cited IDs without a file and 5 known contradictions. `ISSUES.md` and `PRIORITY-LIST.md` are already generated from the frontmatter by `scripts/planning/planning.py`, so the three planning views can disagree.

The owner asked for:

1. The board generated from the ticket files, laid out like a kanban board (one column per status: backlog, ready, in-progress, blocked, done), so that no one edits it by hand.
2. Board, roadmap and priority list showing the same status for every ticket. Roadmap status comes from the milestone files and the `ROADMAP.md` rows, so the same generator must read those too.
3. A Markdown parser in the Python scripts if it is needed. Decision for this ticket: the frontmatter is parsed by the standard library in `planning.py` today, and the board needs only headings, frontmatter and the `Status` row. Add a pip package only if the standard library cannot read the files reliably; record the reason in the commit.

## Done when

- [x] `scripts/planning/planning.py generate` also writes `docs/planning/BOARD.md`, with one column per status and one card per ticket, from the frontmatter.
- [x] `BOARD.md` carries a header that says it is generated and must not be edited by hand.
- [x] Every ticket in `docs/planning/issues/` appears exactly once on the board. `planning.py check` fails when one is missing or in a wrong column.
- [x] The milestone status in `docs/src/roadmap/` and in `ROADMAP.md` is compared with the same data; a difference is a check failure, not a silent one.
- [x] `board_status.py` and `roadmap_audit.py` are updated or retired so that they read the generated board. Their tests in `scripts/test_board_status.py` and `scripts/test_roadmap_audit.py` pass.
- [x] Decision 0093 (and 0059 D4) is superseded by a new decision record that says the board is generated.
- [x] The rules in `docs/rules/planning.md` and CLAUDE.md §6 say the board is generated, not written by hand.

## Notes

- Done in `71df3e09`: `planning.py` writes `BOARD.md` through `board_view.py`; `board_status.py` retired; the open-milestone list keeps the roadmap audit's B01 rule. The markdown parser is the standard library already used by `planning.py`: no pip package was needed.
- The old board is archived at `docs/planning/archive/BOARD-2026-12-31.md`. Its non-ticket cards (milestone rows, owner-decision lines) are not on the new board, except the open milestones, which the board lists.

- Related: OPTS-251 (board generation, owner question, earlier) must be answered by this change or closed as superseded.
- The commit cites the ticket ID and the placeholder milestone must be replaced by a real milestone number before merge (CLAUDE.md §7).
