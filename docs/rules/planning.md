# Planning rules

The layout and the steps are in [docs/planning/README.md](../planning/README.md). The order in which work
enters the project is the intake section of [CONTRIBUTING.md](../../CONTRIBUTING.md).

## Intake

- Nothing is implemented before it has a place on the roadmap: a milestone, an item, a line on the board.
- An item enters *Ready* and *Done* only by the definitions in [BOARD.md](../planning/BOARD.md#-definitions).
- A question for the owner, a problem outside the current task or a new idea becomes an issue. Work does not
  stop for the answer (CLAUDE.md section 11).

## Issues

- One Markdown file per issue, in the folder of its type, with valid frontmatter. *(script)*
- File names are `OPTS-NNN-<title>.md`. Numbers are unique over all types and never reused. *(script)*
- Issues are not deleted. Close them with `done` or `dropped` and a `resolution`. *(script)*
- `milestone`, `epic`, `blocked_by` and `relates_to` point at things that exist. *(script)*
- The frontmatter status agrees with the **Status** row of the table, where the issue has one. *(script)*
- `updated` changes with the file. A stale status is a defect.

| Field | Values |
| :--- | :--- |
| `status` | `backlog`, `ready`, `in-progress`, `blocked`, `done`, `dropped` |
| `resolution` | `completed`, `duplicate`, `obsolete`, `wont-do`; `null` while the issue is open |
| `priority` | `critical` (P0), `high` (P1), `medium` (P2), `low` (P3): when it is worked on |
| `severity` | `critical`, `major`, `minor`, `trivial` or `null`: how bad the effect is |

## Generated files

- `ISSUES.md` and `PRIORITY-LIST.md` MUST NOT be edited by hand. Run
  `python3 scripts/planning/planning.py generate` and commit them with the change. *(script)*
- `docs/src/roadmap/README.md` and the checklists of the phase pages are copies of
  [ROADMAP.md](../../ROADMAP.md), written by `python3 scripts/gen_roadmap_copy.py`. *(script)*

## Board and roadmap

- The board (`BOARD.md`) is generated from the ticket files (OPTS-332). To move a card, change the ticket's
  `status` and table Status row, then run `planning.py generate`. Update the milestone file, the phase page
  and `ROADMAP.md` on the branch of the work, at the start and at completion (CLAUDE.md section 6).
- A done ticket's `commits` field lists the commit hashes that resolve it. *(script)*
- `scripts/roadmap_audit.py --check` compares the board, the milestones and the roadmap. *(script)*
