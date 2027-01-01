# 0059: Five decisions for aligning OPTS with the template project

| Field | Value |
| :--- | :--- |
| **Status** | Accepted |
| **Date** | 2026-12-09 |
| **Decided by** | Project lead |
| **Epic** | [OPTS-152](../planning/issues/epics/OPTS-152-epic-align-opts-to-template-project.md) (milestone [M-0182](../src/roadmap/phase-19/M-0182.md)) |
| **Supersedes** | None |
| **Superseded in part by** | [0093](0093-template-structure-adopted.md) (D4: the planning generator) |

The alignment research compared OPTS with the template project in `local/agentic-starter-for-rust-main` (untracked; see OPTS-152). It found five questions where the template and OPTS differ. The project lead approved the recommended answer to each.

## D1: Branch and merge model

Keep `master`, fast-forward merges, no pull requests and no pushes by agents. The template's pull-request, squash and `main` flow is not adopted.

*Why:* [decision 0009](0009-merge-flow-master.md) and [decision 0054](0054-hybrid-agent-process-on-the-existing-board.md) already fix this flow; CLAUDE.md §2 forbids agent pushes and merges without a request.

## D2: `docs/src` stays the mdBook source

The template's per-item API pages under `docs/src/<crate>/` are not added. The mdBook at `docs/src` is kept.

*Why:* the book is deployed from that folder (`deploy-docs.yml`), and a second page tree would clash with it.

## D3: Same-file tests and code-line counting

Tests stay in the same file as the code they test, and the size limit counts code lines (`docs/src/contributing/standards.md` §3.7 and §3.10). The template's rule of a `tests/` folder and a raw line count is not adopted. The OPTS-152 text is amended to say so.

*Why:* the structure ratchet files (`docs/dev/structure-known.txt`, `docs/dev/function-known.txt`) and the existing tests are built on this rule. Moving them is a large change with no gain. It can be revisited later as a separate item.

## D4: Hand-written board, planning generator deferred

The board (`docs/dev/BOARD.md`) and the roadmap stay hand-written. The template's planning generator is not ported now.

*Why:* decision 0054 defers it. Porting it touches the 970-line board, the roadmap audit, the pre-commit hook, CI and about 177 milestone files, which is a separate multi-day item.

## D5: Keep both number spaces, add an index, rename nothing

The decision records (`docs/decisions/NNNN-title.md`) and the ADRs (`docs/src/adr/NNNN-title.md`) keep their two number spaces. The index in `docs/decisions/README.md` lists the records. No file is renamed.

*Why:* renaming would break links from the board, the issues and the book. Two spaces with the same numbers are already in use and are tracked by their folder.
