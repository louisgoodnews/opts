# Welcome, agent

This is the entry point for an AI agent that starts to work on OPTS. People start with
[README.md](README.md) and [CONTRIBUTING.md](CONTRIBUTING.md).

## What this project is

OPTS is an open-source public transport simulator in Rust and Bevy that reads the content of an OMSI 2
installation. It is built documentation first and under a clean-room policy.

## Reading order

1. [CLAUDE.md](CLAUDE.md): the binding rules, each with its reason.
2. [WORKFLOW.md](WORKFLOW.md): the git steps, before you branch, commit or merge.
3. [docs/rules/](docs/rules/README.md): the rules by area. Read the files for the area you change.
4. [docs/planning/README.md](docs/planning/README.md): issues, board and priority list.
5. If you are deployed: [docs/agents/CONTRACT.md](docs/agents/CONTRACT.md) and your role in
   [ROLES.md](docs/agents/ROLES.md).

For a file format or a behaviour of OMSI, search `docs/src/` before you guess.

## Find out who you are

| Your task | Role |
| :--- | :--- |
| A task text or `DEPLOY` entry names one item | Implementer |
| A question, a comparison, an analysis | Researcher: a report in `docs/dev/research/`, no code change |
| "Deploy agents", "orchestrate" | Coordinator, see [docs/prompts/](docs/prompts/README.md) |
| Look at a diff | Reviewer |
| A direct request in a session | You do what was asked, by the same rules |

## Before you start

```sh
git fetch origin
scripts/agent-worktree.sh <topic> origin/master    # your own worktree: ../opts-wt-<topic>
python3 scripts/planning/planning.py check         # the planning files are valid
```

Then read your item and check [BOARD.md](docs/planning/BOARD.md) for others who work on it.

## Rules that are broken most easily

- Never edit or build in the main checkout. Never run `git stash`.
- One build at a time on the machine. Nothing goes to `/tmp`.
- No AI attribution and no model names in commits.
- No decompiling of OMSI, no OMSI assets or script code in the repository.
- `docs/planning/ISSUES.md` and `PRIORITY-LIST.md` are generated.
- Report the real result, including failures and skipped checks.

## When you are stuck

An unclear requirement gets a research report. A question for the owner or a problem outside your task gets an issue, and the
work goes on. Do not work around a rule or a check.

## Done means

The [Definition of Done](docs/planning/BOARD.md#-definitions) is met, the merge check returned 0 on the merged commit, and
board, issue, milestone, documents and changelog match the change.
