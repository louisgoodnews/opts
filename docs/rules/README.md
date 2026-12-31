# Rules

These rules apply to every contributor, human or agent. The files give the short form per area and link to
the document that decides. [CLAUDE.md](../../CLAUDE.md) is binding: where a file here disagrees with it,
CLAUDE.md wins and the disagreement is a defect to fix in the same change.

| File | Covers | Source of truth |
| :--- | :--- | :--- |
| [principles.md](principles.md) | The principles behind the code rules | [standards.md](../src/contributing/standards.md) parts 1 and 3 |
| [code.md](code.md) | General code quality | standards.md part 1 |
| [rust.md](rust.md) | Rust, crates, layers, dependencies | standards.md part 2, [CONTRIBUTING.md](../../CONTRIBUTING.md) |
| [testing.md](testing.md) | What is tested, where tests live, which checks run | CLAUDE.md section 4, standards 3.10 |
| [planning.md](planning.md) | Issues, board, roadmap | CLAUDE.md section 6, [BOARD.md](../planning/BOARD.md) |
| [git.md](git.md) | Branches, commits, merging | CLAUDE.md sections 1, 2 and 7 |
| [documentation.md](documentation.md) | Where documents go, decisions, changelog | CLAUDE.md sections 10 and 11 |
| [agents.md](agents.md) | Extra rules for AI agents, clean-room rules | CLAUDE.md sections 5, 8 and 11 |

How agents work together is in [docs/agents/](../agents/CONTRACT.md). The git steps are in
[WORKFLOW.md](../../WORKFLOW.md).

## Language

- **MUST** and **MUST NOT** mark rules that are not optional. **SHOULD** marks a default: deviate only with
  a reason written in the commit body or the issue.
- *(script)* marks a rule that a module of the local CI checks. The rest is checked in review.

## Changing a rule

Changes to the rules of CLAUDE.md are for the owner to approve (CLAUDE.md section 11). Record the change
in [docs/decisions/](../decisions/README.md), and change every document that states the rule in the same
commit.
