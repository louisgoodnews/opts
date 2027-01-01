# Working rules for agents and humans

This file is read by Claude Code at the start of every session, and by people
before they touch the repository. Each rule gives its reason. The Definition of
Ready and Definition of Done live in [docs/planning/BOARD.md](docs/planning/BOARD.md);
[CONTRIBUTING.md](CONTRIBUTING.md) has the full setup. If a rule here and one of
those documents disagree, the disagreement is a defect: fix both in the same change.
Short rule pages by area are in [docs/rules/](docs/rules/README.md), the git steps in [WORKFLOW.md](WORKFLOW.md).

## 1. Work stations

- Work in your own worktree on an `agent/<topic>` branch:
  `scripts/agent-worktree.sh <topic> [base]`. Never edit or build in the main
  checkout, and never check out a branch another worktree holds.
  *Why:* on 2026-10-11 two sessions shared one tree and one committed the other's
  unfinished hunks (`7f24124`, which did not compile).
- **Never run `git stash`.** The stash list is shared by every worktree of the repo.
  Commit work in progress on your branch; if an old stash must be applied, use its
  commit hash, never `stash@{n}`.
  *Why:* on 2026-10-17 one agent's `git stash pop` took another agent's stash.
- Commit only the files your session changed. Check `git status` and
  `git diff --cached` before committing.
- When the work is done, hand the branch back. Remove the worktree afterwards
  (`git worktree remove ../opts-wt-<topic>`), then touch the crate sources of the
  remaining worktrees (see section 4).

## 2. Merge and push (worktree flow, decision 0074)

- Work happens in your worktree on `agent/<topic>` (section 1). When the work is done, the
  agent merges it itself. No pull request, no GitHub checks: the local gate decides.
  1. Commit on the agent branch. Commit only the files your session changed.
  2. Merge `origin/master` into the agent branch and resolve conflicts. Commit.
  3. If the commit changes code, record it: run `python3 scripts/queue/queue.py add` and commit the
     entry it writes in `docs/queue/entries/` as its own commit on the branch (OPTS-334). The entry is
     Markdown and needs no check. Nothing compiles at the merge; the batch run of section 4 is the
     gate. A commit without code changes skips this step (next bullet).
  4. Merge the commit, with its entry, into `master` (fast-forward or merge commit) and push `master`
     to origin: `git push origin master`.
  5. Remove your worktree (section 1), then touch the crate sources of the remaining
     worktrees (section 4).
- The owner fast-forwards the main checkout with `git -C <path> merge --ff-only origin/master`; agents do
  not touch it. `python3 scripts/checkout_status.py --main` reports whether it is behind and names that
  command; it never runs it.
- **A commit that changes no code is committed at once, with no check.** This holds on a worktree,
  on an agent branch and on `master` (owner request 2027-01-01). Documents, tickets, planning files and
  the generated views count as no code. A file that a build or test reads counts as code: a generated
  page that a test compares (`docs/src/reference/settings.md`) or a file behind `include_str!`.
  For such a file the fast check `python3 scripts/local_ci.py --fast --strict` (about a minute, compiles
  nothing) must pass before the push (decision 2026-12-31). A documentation commit that cites a code
  commit waits until that commit is on `master`.
- **A change that touches code is recorded, not compiled at once (owner request 2027-01-01, OPTS-334).**
  The change is documented in a new Markdown entry with its commit, files, crates and ticket ID. Compiling
  the whole program after each change is an exception: it costs far too much time. The batch run is:
  after 250 entries, `cargo check`, `cargo test` and a debug build of the changed crates and their
  dependents. A failing batch names, per error, the entry whose file or crate it belongs to (the `-->`
  lines of the compiler); the other entries stay queued. Worktrees may compile and test at any time on
  their own branch; only the batch run on `master` counts as the gate. A full workspace build runs only
  when the owner asks or a manifest, lockfile, `build.rs`, `.cargo/` or a shared crate changed.
  The queue rule, entry format and commands are in [docs/queue/README.md](docs/queue/README.md).
- Code merged before a batch run is checked by that batch run (section 4); a failing batch keeps its entries
  open until fixed. If `master` moved after the entry was made, merge the new `master` into the agent branch and
  record its code changes again. When `master` moved only by changes as in the point above, the fast check on
  the merged commit is enough.
- Owner approval is not needed for these steps. Section 11 says what to do instead of asking.
- `integration` is not a merge target; it stays where it is (an ancestor of `master`).
  The commit hook is not installed in this clone (decision 0077); the queue needs no hook (section 4).
  *Why:* merging through `integration` duplicated the merges and caused repeated conflicts in
  the board and roadmap files. Pull requests added a draft and ready step that GitHub did not
  always apply, and it blocked merges that the local gate had already passed.
  *Source:* [decision 0074](docs/decisions/0074-worktree-merge-flow.md) (replaces 0009 and the
  pull request flow in `scripts/prflow/README.md`).

## 3. Scratch files, not `/tmp`

- Never write scratch files, logs, screenshots or build outputs to `/tmp`. It is a
  16 GB tmpfs; when it fills, the session dies.
  Use `/home/louisgoodnews/nvme2n1/Dokumente/opts-scratch/work` (create subfolders below it).
- Tests that need a temporary directory use `env!("CARGO_TARGET_TMPDIR")` with
  `tempfile::tempdir_in(...)`, never the system temp folder.
  *Source:* `crates/opts-benchmark/tests/*`, [crate-split-theme.md](docs/dev/crate-split-theme.md).

## 4. Builds and gates

- **Builds run one at a time.** Every `cargo` call holds the build lock. `scripts/local_ci.py` takes
  it itself for the modules that build (OPTS-229); a caller that already holds it sets
  `OPTS_BUILD_LOCK_HELD=1`. Outside the runner, run any command under the build lock with
  `python3 scripts/locked.py <command>` from your worktree, for example
  `python3 scripts/locked.py cargo test -p opts-l10n`. Never run two Rust builds in parallel.
  *Why:* on 2026-10-26 five parallel builds powered the machine off.
- When another session (the rustrim project) is active, also follow its locks:
  `cargo-lowmem.sh`, `heavy.lock` for builds and `game.lock` for game runs; message
  that session before and after a build or a game run.
- **Change-based gate (OPTS-232).** `python scripts/local_ci.py --changed --strict` runs what the diff
  against `origin/master` touches: the modules of the changed paths, and `cargo ... -p <crate>` for each
  changed crate and its dependents. A manifest, lockfile, `build.rs`, `.cargo/` change, a path outside
  every crate, or a shared crate (40 or more dependents, decision 0090) runs the whole workspace. `10-hygiene`,
  `45-deny`, `80-advisories` and `88-secrets` run on every gate. The rules and their fixtures:
  [scripts/ci/README.md](scripts/ci/README.md) and `scripts/test_local_ci.py`.
  *Why:* the full workspace gate took 1 000 to 3 000 s; owner decision 2026-12-27 is no full gate.
- **Commit tier (OPTS-235).** `python scripts/local_ci.py --changed --tier commit` runs for each commit
  that is going to be merged: modules 10 to 50 and 70, without running tests. `60-test` only compiles
  the test binaries of the selected packages (decision 0091). It never decides a merge: the batch run
  (section 4) runs every test of the selected packages.
- **Batch run (the gate, OPTS-334).** A merge of code is not checked per merge. Code changes are recorded
  (section 2, step 3) and `python3 scripts/queue/queue.py due` says when 250 entries are open. Then the batch
  runs, under the build lock: `python3 scripts/queue/queue.py batch` prints the crates and the commands
  (`cargo check`, `cargo test` and a debug build of the changed crates and their dependents; a full workspace
  build only on the owner's request or for a manifest, lockfile, `build.rs`, `.cargo/` or shared crate change).
  A failing batch is explained with `queue.py explain <output file>`: each error goes to the entry whose file
  or crate it belongs to, and its entries stay open until fixed. A passing batch is recorded with `queue.py seal`.
  `python scripts/local_ci.py --changed --strict` stays available as a check in a worktree; it is no per-merge
  step. Its logs are in `target/local-ci/`; read the summary and name every `SKIP`
  line in the hand-back, because a skipped module checked nothing. `--fast` compiles nothing: use it
  while working, never as the gate. A change to a `cfg` line that names an operating system (also inside
  `any`, `all` or `not`), or to a manifest or lockfile, also runs the other systems (`--os all`; the
  runner adds it; decision 0092).
  *Source:* owner instructions 2026-12-23 and 2026-12-27; modules in [scripts/ci/README.md](scripts/ci/README.md).
- **Hook evidence (OPTS-234).** A gate run (`--changed --strict`) reuses the result of `15-format`, `50-clippy` and
  `70-rustdoc` from a pre-commit hook run (`target/precommit-evidence/evidence.log`), but only when the
  tree hash of the merged commit equals the tree of that run. Any other tree runs the module. The hook
  is not installed in this clone (decision 0077), so no evidence exists yet.
- **Parallel strands (OPTS-231).** Modules that do not build run beside the build chain, which holds
  the build lock for its whole run. Each module keeps its own log. `--serial` runs them one after another.
- A check added to `.github/workflows/` also gets a module in `scripts/ci/checks/`, in the same
  change. `scripts/test_local_ci.py` fails when a workflow command has no module.
- A fix needs a test that fails on the parent commit of the fix; record the
  failure and its assertion text in the commit body or work item (BOARD DoD 10, OPTS-022).
- If a gate is skipped for a real reason, log the reason in the commit body and run
  the skipped gates by hand (BOARD DoD 11, OPTS-023).
- Shared target directories hold test binaries built in another worktree, with that
  worktree's `CARGO_MANIFEST_DIR`. After removing a worktree, run
  `find crates -name '*.rs' -exec touch {} +` in the remaining ones before the test run,
  or tests fail with NotFound on fixtures that exist.
  *Why:* the failures look random and are not in the code (2026-10-25).

## 5. Verify agent reports

- A report that says "tests pass" is not proof. Before merging an agent branch, check that its code
  changes have entries in `docs/queue/entries/`, run `python3 scripts/local_ci.py --fast --strict` in its
  worktree, and read the exit codes yourself. The batch run on `master` (section 4) is the compile gate;
  a failing batch is explained per entry, not per branch.
- An idle or "waiting on background work" notice is not progress. Check the
  worktree (`git -C <wt> status`); stop the agent if nothing changes.
- Merge committed work only.
  *Why:* on the M-0049 branch the test logs were empty and its tests had never run.

## 6. Board and roadmap

- Update the bookkeeping on the same branch **at the start** and **at completion**:
  - the ticket's `status` and table Status row, then `python3 scripts/planning/planning.py generate`:
    `docs/planning/BOARD.md`, `ISSUES.md` and `PRIORITY-LIST.md` are generated and are not edited by hand (OPTS-332);
  - the milestone file's `Status` line and checkboxes;
  - the phase page (`docs/src/roadmap/phase-N/README.md`);
  - `ROADMAP.md`, then `python3 scripts/gen_roadmap_copy.py` for the book copy;
  - the status column of the field report row, when the item traces to one.
- A done ticket lists the commit hashes that resolve it in its `commits` field.
  *Why:* drift between the board and the milestone files is a bug (2026-10-18, OPTS-025).

## 7. Attribution

- Commit messages and pull request descriptions carry **no AI attribution and no
  model names**: no `Co-Authored-By` lines for a model, no "Generated with" footers.
  *Source:* the project's team rule.
- Commit message format: `<type>(<scope>): <desc> (M-NNNN)` (BOARD DoD 8).

## 8. Clean-room OMSI

- The policy is [ADR-0002](docs/src/adr/0002-clean-room-policy.md). Do not decompile,
  disassemble or reverse-engineer `OMSI.exe` or any of its binaries, and do not run
  `strings` on the game executable.
- Do not copy code from GPL projects, OMSI text, or OMSI assets (`.o3d`, `.sco`,
  `.dds`, map files) into the repository or into pull requests.
- Docs first: when an OMSI format or behaviour is unclear, search `docs/src/`
  (specs, `formats/**`) before guessing or running experiments. Record new findings
  back into the docs.
- The vehicle `.osc` scripts and const files in an OMSI installation may be read to
  infer unit and logic. Report the result in your own words with file and line
  pointers; never paste script code into the repository.
  *Source:* CONTRIBUTING.md (legal section), memory notes of 2026-10-11 and 2026-10-19.

## 9. Layers and crate boundaries

- Dependencies follow the layers and the crate table in CONTRIBUTING.md (L0 logging,
  L1 types, L2 engine-agnostic crates, L3 executables). `opts-omsi` and
  `opts-model` never depend on each other.
- Bevy is a dependency only of `opts-bevy`, `opts-gui` and `opts-game`
  ([standards.md](docs/src/contributing/standards.md), crate rules).
- `opts-core` is a temporary facade with no code of its own. Do not add any.
- Source files are at most 150 lines of code and functions at most 80, checked by
  `scripts/structure_audit.py` (standards 3.7).

## 10. Docs are part of the change

- A wrong comment or a stale doc is a defect, not a cleanup for later.
- A moved or split code path must be grepped everywhere it is named before merging:
  help tables, `include_str!` in tests, allow-lists and the audit ratchets
  (`docs/dev/structure-known.txt`, `docs/dev/function-known.txt`).
  *Why:* the M-0151 splits left about 30 failing tests.
- Every public item has rustdoc, and each new module has `//!` documentation (BOARD DoD 4, 5).
- The Definition of Ready and Definition of Done are in
  [docs/planning/BOARD.md](docs/planning/BOARD.md). They are the completion bar for every work item.

## 11. Unclear work and questions

- A requirement is unclear, or a decision is missing: start a research agent. It writes its
  report into `docs/dev/research/` in the repository (never only in a scratch folder), commits
  it on its branch and merges it under section 2.
- A question for the owner, a problem outside the current task, or a new idea: open a new
  ticket in `docs/planning/issues/` (next free OPTS number, status `open`, a line on the board). Do
  not stop to wait for an answer.
- Reports go into `docs/`. Scratch files (logs, intermediate output) stay in the scratch folder.
- The owner is asked only for permanent deletion of data, changes to the vision, and changes to
  these rules.
