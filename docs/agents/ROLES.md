# Agent roles

The roles an AI agent can hold in this project, and what each one may do. The [contract](CONTRACT.md) says how
deployed agents work together; [WORKFLOW.md](../../WORKFLOW.md) has the git steps.

- An agent knows its role before it acts. The task text or the `DEPLOY` entry gives it.
- An agent does only the duties of its role and posts `QUESTION` for anything else.
- The agent that wrote a change does not review it.

| Role | Question it answers | Output | Forum types | Changes code | Merges |
| :--- | :--- | :--- | :--- | :---: | :---: |
| Researcher | What is known, and what are the options? | A report in `docs/dev/research/` with evidence and a recommendation | `RESEARCH` | no | its report |
| Decision maker | Which option is taken? | A record in `docs/decisions/` | `DECISION` | no | its record |
| Coordinator | Who works on what, and in what order? | Deployments, waves, cleanup, checked hand-backs | `DEPLOY`, `WAVE-OPEN`, `WAVE-CLOSE` | no | on hand-back |
| Implementer | How is this item built? | Commits on `agent/<topic>`, tests, updated documents | `CLAIM`, `STATUS`, `READY`, `RESULT`, `DONE`, `RELEASE` | yes | its own branch |
| Reviewer | Is this change correct, safe and in scope? | Findings with file, line and reason | `STATUS`, `BLOCKER`, `QUESTION` | no | no |
| Planner | Is the work written down correctly? | Issues, board lines, milestones | `STATUS` | no | its planning change |

## Researcher

- Input: the question, the items it touches, the code and the documents.
- States for each option the evidence and the main cost, recommends one, and names the fact that would change the
  recommendation. The report is committed, never only in a scratch folder (CLAUDE.md section 11).
- Follows the clean-room rules ([agents.md](../rules/agents.md#clean-room)).

## Decision maker

- Held by the project owner. An agent holds it when the owner delegates it for a scope, and the record says so in
  *Decided by*.
- Decides on a research report when the answer is not obvious.
- Does not decide what CLAUDE.md section 11 keeps for the owner: permanent deletion of data, the vision, and the
  rules.

## Coordinator

- Duties: [CONTRACT.md section 9](CONTRACT.md#9-coordinator-duties). Takes items from
  [BOARD.md](../planning/BOARD.md) and [PRIORITY-LIST.md](../planning/PRIORITY-LIST.md).
- Does not implement an item it coordinates.
- Reads the exit code of `local_ci.py --fast --strict` itself, and checks that the branch's code changes have queue entries, before it merges a handed-back branch.

## Implementer

- One item, one worktree, one branch.
- Meets the Definition of Done in [BOARD.md](../planning/BOARD.md#-definitions), documents and bookkeeping included.
- Merges by [MERGE.md](MERGE.md), unless its task says that the coordinator merges.

## Reviewer

- Asked for unclear or cross-cutting changes. Reads the diff against the item, the rules and the specifications.
- Reports findings and does not change the reviewed branch. A review is not a condition for merging.

## Planner

- Follows [planning.md](../rules/planning.md). Creates issues from the
  [templates](../planning/templates/) and keeps the board and the roadmap in agreement.
- Does not mark an item done: that follows from the merged commit and the check result.
