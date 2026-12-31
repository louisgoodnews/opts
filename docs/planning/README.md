# Planning

Every issue is one Markdown file, versioned with the code. The rules are in
[docs/rules/planning.md](../rules/planning.md); the layout comes from the owner's template project
([decision 0093](../decisions/0093-template-structure-adopted.md)).

```text
planning/
├── BOARD.md           HAND-WRITTEN: the board of current work, Definition of Ready and of Done
├── ISSUES.md          GENERATED: kanban view of all issue files
├── PRIORITY-LIST.md   GENERATED: open issues in the order of their priority
├── issues/
│   ├── epics/         Large bodies of work, broken down into other issues
│   ├── stories/       Increments that belong to an epic or that a player sees
│   ├── tasks/         Concrete steps, research, decisions; also everything that fits no other type
│   ├── bugs/          Behaviour that differs from what is specified or expected
│   └── gaps/          Missing capabilities, tests, measurements or decisions
├── templates/         Starting points for each type (not tracked as issues)
└── archive/           Dated priority lists of 2026-10-28 and 2026-12-26, kept for their text
```

The roadmap is not here: milestones (`M-NNNN`) stay in
[docs/src/roadmap/](../src/roadmap/README.md), and [ROADMAP.md](../../ROADMAP.md) is their checklist.

## Where OPTS differs from the template

| Template | OPTS | Why |
| :--- | :--- | :--- |
| An ID prefix per type (`EPIC-001`, `BUG-001`) | One number space, `ISS-NNN`, for all types | Commits, code comments and decisions cite the numbers. Renaming would break them. The folder and the `type` field name the type. |
| `BOARD.md` is generated | `BOARD.md` is hand-written, `ISSUES.md` is generated | Most board cards have no issue file, so a generated board would lose their text ([ISS-251](issues/tasks/ISS-251-board-cards-without-issue-file.md)). |
| Bugs and gaps have their own statuses (`open`, `fixed`, `planned`, ...) | One status list for all types | The table rows of the existing issues use one vocabulary. |
| Milestones are files in `docs/planning/milestones/` (`MS-NNN`) | `milestone: M-NNNN` names a file in `docs/src/roadmap/` | The roadmap is part of the published book (decision 0059, D2 and D5). |

## Add an issue

1. Copy the matching file of [templates/](templates/) into its folder under `issues/`. Name it
   `ISS-NNN-<kebab-case-title>.md` with the next free number over all types and branches.
2. Fill in the frontmatter and the body. "Open" in the sense of CLAUDE.md is `status: backlog`.
3. Add a line to [BOARD.md](BOARD.md).
4. Run `python3 scripts/planning/planning.py generate` and commit the issue with the generated files.

## Change an issue

- Change `status`, `resolution`, `commits` and `updated` in the frontmatter.
- Issues from before 2026-12-31 also have a table with a **Status** row. Change both: the check compares
  the first word of that row with the frontmatter.

  | Table word | Frontmatter `status` |
  | :--- | :--- |
  | open | `backlog` or `ready` |
  | in progress, in review, partly done | `in-progress` |
  | blocked | `blocked` |
  | done | `done` |
  | deferred | `backlog` with the label `deferred` |
  | superseded | `dropped` |
  | decided | `done`, or an open status when work remains |

## Checks

```sh
python3 scripts/planning/planning.py check       # valid, and the generated files are current
python3 scripts/planning/planning.py generate    # rewrite ISSUES.md and PRIORITY-LIST.md
python3 scripts/roadmap_audit.py --check         # board, milestones and roadmap agree
python3 scripts/planning/board_status.py check   # each card's marker matches its issue's status
```

All three checks run in the module `20-docs` of the local CI. `board_status.py` compares the marker of each issue's own card in `BOARD.md` with its frontmatter status; contradictions that are not explained in `board-status-known.txt` fail the check, and that list can only shrink.

A merge conflict in a generated file is solved by running `generate`, never by hand.

A branch from before the move may still add an issue under `docs/dev/issues/` or a line to
`docs/dev/BOARD.md`. The check refuses both. `python3 scripts/planning/migrate_issues.py move` and then
`... frontmatter` bring such an issue here; its relative links and the board line are moved by hand.
