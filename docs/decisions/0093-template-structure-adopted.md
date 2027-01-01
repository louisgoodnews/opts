# 0093: The template's folder structure is adopted, filled with OPTS's own rules

- **Status:** accepted
- **Date:** 2026-12-31
- **Decided by:** the project owner (2026-12-31: clone `louisgoodnews/agentic-starter-for-rust` and adapt its
  structure to OPTS); the details below by the implementing agent
- **Scope:** `docs/planning/`, `docs/rules/`, `docs/agents/`, `docs/prompts/`, `docs/templates/`, `docs/guides/`,
  `WORKFLOW.md`, `WELCOME.md`, `scripts/planning/`, `scripts/agents/`; milestone [M-0182](../src/roadmap/phase-19/M-0182.md)
- **Supersedes:** [0059](0059-template-alignment-decisions.md) D4 in part: the planning validator and generated views are
  adopted now. The board stays hand-written. D2, D3 and D5 of 0059 stay as they are, and D1 as changed by
  [0074](0074-worktree-merge-flow.md).

## Context

OPTS had the template's agent contract ([0054](0054-hybrid-agent-process-on-the-existing-board.md)) and its three standard
crates (OPTS-152), but its planning files lay in `docs/dev/` and the root, and its rules only in CLAUDE.md,
CONTRIBUTING.md and the standards. The owner already names the board `docs/planning/BOARD.md`.

## Decision

Adopted:

- The board, the issue files and the priority lists move to `docs/planning/`, the issues into one folder per type. Text,
  IDs and file names do not change. Stubs stay at `docs/dev/BOARD.md` and `docs/dev/issues/README.md`.
- Every issue file has frontmatter. `scripts/planning/planning.py` checks it in the local CI (`20-docs`) and generates
  `ISSUES.md` and `PRIORITY-LIST.md`.
- Short rule pages, the contract with roles, builds and merging, prompts, templates, guides, `WORKFLOW.md` and
  `WELCOME.md`. They state OPTS's rules and link to the source. CLAUDE.md stays binding.
- `scripts/agents/forum.py` and `worktrees.py`, for `../opts-wt-<topic>`, `agent/<topic>` and `master`.

Not adopted:

| Template | Why not |
| :--- | :--- |
| `main`, pull requests, squash, `merge_gate.py`, `ci.py` | OPTS merges into `master` after its local CI (0074, 0089) |
| An ID prefix per type, `MS-NNN` milestones | The `ISS` and `M` numbers are cited in commits, code and records (0059 D5) |
| Separate statuses for bugs and gaps | The existing issues use one vocabulary |
| Generated `BOARD.md` | It would drop the text of cards without an issue file |
| Nesting limit of two, no `&mut self`, extraction at the third copy, raw line count, `tests/` in every module | OPTS's standards differ (0059 D3) |
| A page per item under `docs/src/`, `docs/adr/` | `docs/src` is the source of the book (0059 D2) |
| `DEC-NNN` names for decisions | The records keep `NNNN-title.md` (0059 D5) |
| Template version, project generator, `project.toml` | They serve the template itself |

## Consequences

- Types, priorities and some statuses in the frontmatter were derived by `scripts/planning/migrate_issues.py`. Its `report`
  command lists every value that was a guess.
- An issue with a table states its status twice. The check fails when the two differ.
- Branches from before the move conflict in the board and must bring their lines over by hand
  ([MERGE.md](../agents/MERGE.md#conflicts)).
- Open: [OPTS-251](../planning/issues/tasks/OPTS-251-board-cards-without-issue-file.md), cards without an issue file, and when
  `BOARD.md` becomes generated.

## Alternatives considered

- **Copy the template as it is.** Rejected: it contradicts OPTS decisions and would break links and citations.
- **Only move the files.** Rejected: without a check, folder, type and status would drift apart again.
- **Generate the board now.** Rejected: 225 of its 373 checklist lines have no issue number.

## Addendum 2027-01-01, OPTS-333: items of the template that are not adopted

Checked against the template at `e422ec3` (version 0.2.0 plus unreleased changes). The full comparison is in
[the OPTS-333 report](../dev/research/iss333-template-comparison-2027-01-01.md). Not adopted, with the reason:

- `.githooks/pre-push` (full check on push): superseded by CLAUDE.md §2 and the build queue (OPTS-334).
- `project.toml` and `scripts/project/`: the template's own project-name tooling; OPTS has no rename task.
- `TEMPLATE_VERSION`, `TEMPLATE_CHANGELOG.md`: version the template, not a project.
- `examples/`, `benches/`, `tests/` at the top level: sample code of the template; OPTS keeps tests next to its crates (0059 D3).
- `docs/guides/start-a-new-project.md`, `scripts/generate/`, `scripts/template/`: for building or versioning the template.
- `docs/planning/milestones/` and subtask folders: milestones are in `docs/src/roadmap/` (see `docs/planning/README.md`).

Adopted later, as tickets (the rustfmt edition stays 2021, the crates' edition): `rustfmt.toml` ([OPTS-335](../planning/issues/tasks/OPTS-335-rustfmt-toml-from-template.md)),
`docs/prompts/standard-crates.md` and `docs/templates/item-doc.md` ([OPTS-336](../planning/issues/tasks/OPTS-336-template-prompt-and-item-doc.md)).
