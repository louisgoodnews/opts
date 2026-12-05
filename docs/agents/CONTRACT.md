# Agent deployment contract

This contract governs every AI agent deployed to work on this project. It applies on top of the
`rules`. Where the two disagree on how agents work together, this contract wins.

## 1. Terms

| Term            | Meaning                                                                                  |
|-----------------|------------------------------------------------------------------------------------------|
| Agent           | One AI session working on one planning item, in one worktree.                           |
| Research agent  | An agent deployed to analyse a decision and propose options. It never builds, commits or merges. |
| Coordinator     | The party that deploys agents, opens and closes build waves, records decisions and merges. Default: the human owner. An agent takes the role when a prompt in `docs/prompts/` delegates it. |
| Worktree        | A `git worktree` checkout under `worktrees/` in the project root.                        |
| Wave            | One time window in which agents are allowed to build. Only one wave is open at a time.   |
| Forum           | `FORUM.md`, the shared log that agents use to communicate.                     |

## 2. Identity

- Every agent has an ID of the form `AGT-NNN`, for example `AGT-007`.
- The coordinator assigns the ID at deployment. IDs are unique and never reused, the same as planning IDs.
- An agent uses its ID in every forum entry it writes, and in its commit messages when it is useful for tracing.

## 3. Deployment

- The number of agents is unlimited. `BOARD.md` has no work-in-progress limit, so any number of items may be `in-progress`.
- The coordinator deploys an agent by posting a `DEPLOY` entry for the item. The body has three lines:

  ```text
  agent: AGT-007
  worktree: task-004-parse-links
  branch: task/task-004-parse-links
  ```

- One agent works in one worktree on one item. An agent MUST NOT take on a second item in the same worktree.
- A research agent is deployed the same way, for a decision rather than an item. It gets a worktree like any other, and posts `RESEARCH` entries.
- Deployment is the coordinator's explicit request to deliver the item. It allows the agent to commit, push its branch and open a pull request for that item, as `git.md` allows.

## 4. Claims

- Before starting, an agent MUST read the forum and `BOARD.md`. An item already claimed or in progress by another agent MUST NOT be taken.
- An agent claims its item with a `CLAIM` entry. Only the claiming agent works on the item until it is released.
- An agent that stops work MUST post `RELEASE` with the reason, so the item can be claimed again.

## 5. Worktrees

**Location and name.** Worktrees live in `worktrees/<name>`, which is ignored by git. The name is
the item ID in lower case and a short slug, for example `task-004-parse-links`. The branch is
`<type>/<name>`, for example `task/task-004-parse-links`.

**Creation.** A worktree is created from the latest `main`:

```sh
git fetch origin
git worktree add worktrees/task-004-parse-links -b task/task-004-parse-links origin/main
```

**Removal.** A worktree is removed once its branch is merged into `main`, and never before. The
helper checks both conditions and posts the `REMOVED` entry:

```sh
python3 scripts/agents/worktrees.py remove-merged --dry-run   # report only
python3 scripts/agents/worktrees.py remove-merged             # remove, then post REMOVED
```

Done by hand, the steps are:

```sh
git -C worktrees/task-004-parse-links status --porcelain   # must print nothing
git worktree remove worktrees/task-004-parse-links
git branch -d task/task-004-parse-links
```

- A worktree with uncommitted changes or an unmerged branch MUST NOT be removed.
- After removal, the `REMOVED` entry is posted under the agent that `DEPLOY` recorded for the worktree.
- `git worktree prune` MAY be run to clear stale records. It MUST NOT be used to remove a worktree directory.

## 6. Shared build and build waves

**One build.** All worktrees of a deployment build into the same target directory, so that there is
one build cache. The template does not choose the path, because each project differs. The
coordinator chooses it for each deployment, records the choice as a decision in `docs/decisions/`,
and every agent in that deployment builds with it:

```sh
export CARGO_TARGET_DIR="<the path recorded in the decision>"
```

The variable is set in the environment each agent runs in. It MUST NOT be committed as a
`.cargo/config.toml` entry, because relative paths in that file resolve differently in each worktree.

**What counts as a build.** Any command that compiles or runs the code: `cargo build`, `cargo check`,
`cargo test`, `cargo clippy`, `cargo run`, and `scripts/check.sh`. Editing code, docs and planning
items is not a build, and agents MAY do it at any time.

**Builds happen only in waves.** An agent MUST NOT build outside an open wave.

1. An agent with a change ready to build posts `READY`, naming its worktree and the commit it wants built.
2. The coordinator posts `WAVE-OPEN <n>` listing the agents in build order. Only these agents may build during wave `<n>`.
3. Each listed agent builds when its turn comes. It runs `scripts/check.sh`, then posts `RESULT` with `pass` or `fail`, and the failing command's output if it failed.
4. The next agent in the order starts only after the previous one has posted `RESULT`.
5. When every listed agent has posted `RESULT`, the coordinator posts `WAVE-CLOSE <n>`.

Rules for waves:

- Only one wave is open at a time. Waves do not overlap.
- An agent whose build fails fixes the problem in its own worktree, posts `READY` again, and waits for the next wave.
- An agent that is not listed in the open wave MUST NOT build, even if it has a `READY` entry.
- A wave with no `READY` entries is not opened.

## 7. Forum

**Location.** The forum is `docs/agents/FORUM.md` in the **main checkout**, not in a worktree. Agents
MUST write to that path. It is not tracked by git, because a tracked copy would exist separately in
each worktree and no agent would see the others' messages. The template is
[FORUM.template.md](FORUM.template.md). The coordinator creates the forum from it.

**Writing entries.** Use the helper, which builds the header from the system clock and checks the contract:

```sh
python3 scripts/agents/forum.py post --agent AGT-007 --worktree task-004-parse-links \
    --type STATUS --item TASK-004 --message "Parser tests pass; starting grammar."
python3 scripts/agents/forum.py lint     # checks every header in the forum
```

**Entry format.** Every entry starts with a header line in this form:

```text
## <datetime> | <agent ID> | <worktree name> | <TYPE> [item ID]
```

- `<datetime>` is ISO 8601 with a UTC offset, from the system clock: `2026-12-02T14:05:00+01:00`.
- `<agent ID>` is the agent's `AGT-NNN`. The coordinator uses `COORD`.
- `<worktree name>` is the worktree directory name. The coordinator uses `main`.
- `<TYPE>` is one of the types below.

| Type         | Posted by | Meaning                                                         |
|--------------|-----------|-----------------------------------------------------------------|
| `DEPLOY`     | COORD     | An agent is deployed to an item. The body names agent, worktree and branch. |
| `CLAIM`      | agent     | The agent takes an item.                                        |
| `RELEASE`    | agent     | The agent stops and frees its item. Gives the reason.           |
| `STATUS`     | agent     | Progress update. Keep it to one or two lines.                   |
| `QUESTION`   | agent     | Asks the coordinator or another agent for information.          |
| `BLOCKER`    | agent     | Work cannot continue until something changes. Names the cause.  |
| `RESEARCH`   | agent     | Options and a recommendation for a decision. Names the question. |
| `DECISION`   | COORD     | A decision was made. Names the `DEC-NNN` file in `docs/decisions/`. |
| `READY`      | agent     | The worktree has a change ready to build.                       |
| `WAVE-OPEN`  | COORD     | Opens wave `<n>` and lists the agents in build order.           |
| `RESULT`     | agent     | Build result for the wave: `pass` or `fail`, with output if failed. |
| `WAVE-CLOSE` | COORD     | Closes wave `<n>`.                                              |
| `DONE`       | agent     | The item's PR is open. Gives the PR number.                     |
| `REMOVED`    | agent     | The worktree and branch were removed after merge. Posted by `worktrees.py` under the agent's ID. |

**Rules for the forum.**

- Entries are append-only. An agent MUST NOT edit or delete an entry, its own or anyone else's.
- An agent MUST read entries written since its last read before it acts.
- Entries MUST be short. Put long output in a file under the worktree and link to it.
- Each entry names the planning item it concerns, where there is one.
- The current wave is the most recent `WAVE-OPEN` without a later `WAVE-CLOSE`.

## 8. Merging and conflicts

- Each item is delivered by one pull request, from the worktree's branch into `main`.
- Before opening a PR, the agent rebases its branch onto the latest `main`, then runs `scripts/check.sh`. The build step follows the wave rules in section 6.
- Generated planning views (`BOARD.md`, `ROADMAP.md`, `PRIORITY-LIST.md`) are never merged by hand. When a conflict touches them, the agent resolves it by running `python3 scripts/planning/planning.py generate` on the rebased branch, then staging the result.
- A PR that merges while other agents' branches are open can make their generated views stale. The agent regenerates them after rebasing, as above.

## 9. Coordinator duties

- Post `DEPLOY` for each agent, with an ID that has not been used before.
- Deploy a research agent whenever a decision is needed, rather than deciding without analysis or asking the human. The research agent posts `RESEARCH`.
- Decide, then record every decision in `docs/decisions/` and post a `DECISION` entry that names it. The decision rules are in `documentation.md`.
- Open and close waves, in the order in section 6.
- Merge PRs, and post the commit that merged each item if the agent has not already.
- Answer `QUESTION` and `BLOCKER` entries, or escalate them to the human owner.
- Remove merged worktrees with `worktrees.py remove-merged`, following section 5.

## 10. Escalation

An agent MUST stop and post `BLOCKER` or `QUESTION` when:

- the item's acceptance criteria cannot be met as written,
- a change would touch another agent's item,
- a rule in `docs/rules/` conflicts with the task,
- it needs a secret, credential or external access it does not have.

An agent MUST NOT work around a blocker by editing rules, planning files it does not own, or the checks in `scripts/check.sh`.

## 11. Changing this contract

Change it through a pull request, with the reason in the description. Changes take effect from the
next `DEPLOY`. Agents already deployed keep the version they were deployed under until the
coordinator tells them otherwise in the forum.

## 12. Helper scripts

| Script                              | Purpose                                                       |
|-------------------------------------|---------------------------------------------------------------|
| `scripts/agents/forum.py post`      | Append a valid entry to the forum.                            |
| `scripts/agents/forum.py lint`      | Check every header in the forum.                              |
| `scripts/agents/worktrees.py list`  | Show each worktree's branch, state and merge status.          |
| `scripts/agents/worktrees.py remove-merged` | Remove merged, clean worktrees and post `REMOVED`.    |

Both scripts find the forum in the main checkout, so they work from any worktree.
