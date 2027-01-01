# Agent deployment contract

This contract governs AI agents that a coordinator deploys to work on OPTS at the same time. It adds the
teamwork rules to [CLAUDE.md](../../CLAUDE.md) and the [rules](../rules/README.md); where it disagrees with
CLAUDE.md, CLAUDE.md wins. It comes from the owner's template project
([decision 0054](../decisions/0054-hybrid-agent-process-on-the-existing-board.md),
[decision 0093](../decisions/0093-template-structure-adopted.md)).

A single session without a deployment needs only CLAUDE.md and [WORKFLOW.md](../../WORKFLOW.md).

## 1. Terms

| Term            | Meaning                                                                                  |
|-----------------|------------------------------------------------------------------------------------------|
| Agent           | One AI session working on one planning item, in one worktree.                           |
| Research agent  | An agent deployed to analyse a question. It writes a report and changes no code.        |
| Coordinator     | The party that deploys agents, opens and closes build waves and records decisions. Default: the project owner. An agent takes the role when the owner or a prompt in [docs/prompts/](../prompts/README.md) delegates it. |
| Item            | An issue (`OPTS-NNN`) or a milestone (`M-NNNN`).                                         |
| Worktree        | A `git worktree` checkout `../opts-wt-<topic>` beside the main checkout.                 |
| Wave            | One time window in which agents are allowed to build. Only one wave is open at a time.   |
| Forum           | `docs/agents/FORUM.md` in the main checkout, the shared log that agents use to communicate. |

**Supported topology.** One machine: the coordinator, the agents, the forum and the worktrees share it.
[ROLES.md](ROLES.md) splits these terms into smaller roles.

## 2. Identity

- Every deployed agent has an ID of the form `AGT-NNN`, for example `AGT-007`. The coordinator assigns it. IDs are
  never reused.
- An agent uses its ID in its forum entries. Commit messages carry no AI attribution and no model
  names (CLAUDE.md section 7).

## 3. Deployment

- The coordinator deploys an agent by posting a `DEPLOY` entry for the item. The body has three lines:

  ```sh
  printf 'agent: AGT-007\nworktree: parse-links\nbranch: agent/parse-links\n' \
      | python3 scripts/agents/forum.py post --agent COORD --worktree main --type DEPLOY --item OPTS-251
  ```

- One agent works in one worktree on one item. It MUST NOT take on a second item in the same worktree.
- The task text names the goal, the files the agent may change, what is out of scope, the project rules that matter
  and the form of the hand-back.
- Deployment is the coordinator's request to deliver the item. It covers the commits on the agent's branch and
  the merge steps of CLAUDE.md section 2, unless the task says that the coordinator merges.
- There is no fixed limit on the number of agents. Builds are the limit: they run one at a time (section 6).

## 4. Claims

- Before starting, an agent MUST read the forum and [BOARD.md](../planning/BOARD.md). An item that another agent has
  claimed or that is in progress MUST NOT be taken.
- An agent claims its item with a `CLAIM` entry, and marks the board line `[~]` on its branch.
- An agent that stops work MUST post `RELEASE` with the reason, so the item can be claimed again.

## 5. Worktrees

**Creation.** One script creates the worktree and the branch, from the latest `master`:

```sh
git fetch origin
scripts/agent-worktree.sh parse-links origin/master   # ../opts-wt-parse-links on agent/parse-links
```

**Removal.** A worktree is removed once its branch is in `master` and its agent has posted `DONE`, never before. The
helper checks both, and posts the `REMOVED` entry. It keeps a worktree with uncommitted, untracked or ignored files
(except `target/` and `__pycache__/`), and one whose `DONE` is not newer than its latest `DEPLOY` and `REMOVED` and than
the worktree itself:

```sh
git fetch origin
python3 scripts/agents/worktrees.py list                      # why each worktree stays
python3 scripts/agents/worktrees.py remove-merged --dry-run   # report only
python3 scripts/agents/worktrees.py remove-merged             # remove, then post REMOVED
```

By hand: `git worktree remove ../opts-wt-parse-links`, then `git branch -d agent/parse-links`.

- A worktree with uncommitted changes or an unmerged branch MUST NOT be removed.
- After a removal, touch the crate sources of the remaining worktrees
  (`find crates -name '*.rs' -exec touch {} +`): a shared target directory holds test binaries with the old paths
  (CLAUDE.md section 4).
- `git stash` MUST NOT be used in any worktree: all worktrees share one stash list.

## 6. Shared build and build waves

**One build at a time.** Every command that compiles or runs the code holds the build lock. How the lock works is in
[BUILDS.md](BUILDS.md). Editing code, documents and planning files, and `local_ci.py --fast`, need no lock.

**Target directory.** The agents of a deployment may share one target directory to share the build cache. The
coordinator records the choice as a decision ([0053](../decisions/0053-shared-build-directory-on-nvme-scratch.md) is the last
one), and each agent sets it in its environment, never in `.cargo/config.toml`:

```sh
export CARGO_TARGET_DIR="<the path recorded in the decision>"
```

**Waves.** When several deployed agents need builds, the coordinator orders them in waves:

1. An agent with a change ready to build posts `READY` with its worktree and commit.
2. The coordinator posts `WAVE-OPEN <n>` with the agents in build order. Only these agents build.
3. Each listed agent runs its check when its turn comes, and posts `RESULT` with `pass` or `fail`, the exit code,
   and the output of the failing command.
4. The next agent starts after the previous `RESULT`.
5. When every listed agent has posted `RESULT`, the coordinator posts `WAVE-CLOSE <n>`.

Waves do not overlap. An agent whose build fails fixes the cause, posts `READY` again and waits for the next wave.
The lock still applies inside a wave, because other sessions may use the machine.

## 7. Forum

**Location.** The forum is `docs/agents/FORUM.md` in the **main checkout**. It is not tracked by git, because each
worktree would otherwise have its own copy. `forum.py` finds it from any worktree and creates it from
[FORUM.template.md](FORUM.template.md) with the first entry.

**Writing entries.** Use the helper. It builds the header from the system clock and checks the contract:

```sh
python3 scripts/agents/forum.py post --agent AGT-007 --worktree parse-links \
    --type STATUS --item OPTS-251 --message "Parser tests pass; starting grammar."
python3 scripts/agents/forum.py lint     # checks every header in the forum
```

**Entry format.** Every entry starts with a header line in this form:

```text
## <datetime> | <agent ID> | <worktree name> | <TYPE> [item ID]
```

- `<datetime>` is ISO 8601 with a UTC offset: `2026-12-02T14:05:00+01:00`.
- `<agent ID>` is the agent's `AGT-NNN`. The coordinator uses `COORD`.
- `<worktree name>` is the topic, without `opts-wt-`. The coordinator uses `main`, for the main checkout.
- `<TYPE>` is one of the types below.

| Type         | Posted by | Meaning                                                         |
|--------------|-----------|-----------------------------------------------------------------|
| `DEPLOY`     | COORD     | An agent is deployed to an item. The body names agent, worktree and branch. |
| `CLAIM`      | agent     | The agent takes an item.                                        |
| `RELEASE`    | agent     | The agent stops and frees its item. Gives the reason.           |
| `STATUS`     | agent     | Progress update in one or two lines.                            |
| `QUESTION`   | agent     | Asks the coordinator or another agent for information.          |
| `BLOCKER`    | agent     | Work cannot continue until something changes. Names the cause.  |
| `RESEARCH`   | agent     | Options and a recommendation for a question. Links the report.  |
| `DECISION`   | COORD     | A decision was made. Names the file in `docs/decisions/`.       |
| `READY`      | agent     | The worktree has a change ready to build.                       |
| `WAVE-OPEN`  | COORD     | Opens wave `<n>` and lists the agents in build order.           |
| `RESULT`     | agent     | Build result for the wave: `pass` or `fail`, with output if failed. |
| `WAVE-CLOSE` | COORD     | Closes wave `<n>`.                                              |
| `DONE`       | agent     | The item is merged, or handed back for the coordinator to merge. Gives the commit and the check result. |
| `REMOVED`    | agent     | The worktree and branch were removed. Posted by `worktrees.py` under the agent's ID. |

**Rules for the forum.**

- Entries are append-only. An agent MUST NOT edit or delete an entry, its own or anyone else's.
- An agent MUST read the entries written since its last read before it acts.
- Entries are short. Long output goes into a file, and the entry links to it.
- The current wave is the most recent `WAVE-OPEN` without a later `WAVE-CLOSE`.

## 8. Merging and conflicts

- Each item is delivered from its branch `agent/<topic>` into `master`, without a pull request. The steps and rules
  are in [MERGE.md](MERGE.md).
- `docs/planning/ISSUES.md` and `docs/planning/PRIORITY-LIST.md` are generated. A conflict in them is solved with
  `python3 scripts/planning/planning.py generate`, never by hand.
- `docs/planning/BOARD.md` and `ROADMAP.md` are hand-written. In a conflict, keep the lines of both sides, then
  run `python3 scripts/gen_roadmap_copy.py` and `python3 scripts/roadmap_audit.py --check`.

## 9. Coordinator duties

- Post `DEPLOY` for each agent, with an ID that has not been used before.
- Deploy a research agent when a requirement is unclear or a decision is missing (CLAUDE.md section 11).
- Record every decision in [docs/decisions/](../decisions/README.md) and post a `DECISION` entry that names it.
- Open and close waves, in the order in section 6.
- Check a report before relying on it: read the exit code of the check and the state of the worktree
  (CLAUDE.md section 5). An idle notice is not progress.
- Answer `QUESTION` and `BLOCKER` entries. The owner is asked only for the things CLAUDE.md section 11 names.
- Remove merged worktrees, following section 5.

## 10. Escalation

An agent MUST stop and post `BLOCKER` or `QUESTION` when:

- the item's acceptance criteria cannot be met as written,
- a change would touch another agent's item,
- a rule conflicts with the task,
- it needs a secret, credential or external access it does not have.

An agent MUST NOT work around a blocker by editing rules, checks, ratchet files or planning files of another item.

## 11. Changing this contract

A change to this contract needs a decision record, and the owner's approval where it changes a rule of CLAUDE.md. It
takes effect from the next `DEPLOY`.

## 12. Helper scripts

| Script                              | Purpose                                                       |
|-------------------------------------|---------------------------------------------------------------|
| `scripts/agent-worktree.sh`         | Create a worktree and its branch.                             |
| `scripts/agents/forum.py post`      | Append a valid entry to the forum.                            |
| `scripts/agents/forum.py lint`      | Check every header in the forum.                              |
| `scripts/agents/worktrees.py list`  | Show each worktree's topic, branch and why it stays.          |
| `scripts/agents/worktrees.py remove-merged` | Remove merged, clean worktrees and post `REMOVED`.    |
