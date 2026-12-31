# Builds on a shared machine

Several sessions share one machine: deployed agents, single sessions, and sessions of another project (rustrim).
Two Rust builds at once can exhaust it. On 2026-10-26 five parallel builds powered the machine off. The rules are
CLAUDE.md section 4; this page shows how to follow them.

## What counts as a build

`cargo build`, `check`, `test`, `clippy`, `doc` and `run`, `scripts/local_ci.py` without `--fast`, and anything else that
compiles. Editing files and `python scripts/local_ci.py --fast` are not builds.

## Holding the lock

| You run | The lock |
| :--- | :--- |
| `python scripts/local_ci.py ...` | The runner takes it itself for the modules that build, and waits while another run holds it |
| a single `cargo` call | `cargo-seq.sh <arguments>`; find it with `command -v cargo-seq.sh` (not tracked in git) |
| another build tool | `seq-run.sh <command>` |
| `local_ci.py` from a script that already holds the lock | set `OPTS_BUILD_LOCK_HELD=1`, or it waits for you |

- Never start a second build to get around a wait, and never remove a lock that you did not take.
- When the rustrim project is active, also use `cargo-lowmem.sh`, `heavy.lock` for builds and `game.lock` for game runs,
  and message that session before and after.
- Bringing the lock wrappers into the repository is open:
  [ISS-247](../planning/issues/tasks/ISS-247-lock-wrappers-into-repo.md).

## Before a long build

Look at what is running and what is free:

```sh
ps -eo pid,etime,pcpu,pmem,args | grep -E 'cargo|rustc|clippy|local_ci' | grep -v grep
uptime; free -m; df -h .
```

Do not stop a process that another session started. Ask that session or the owner.

## Target directories

- A worktree has its own `target/` by default. Sharing one with `CARGO_TARGET_DIR` saves space and time; see the
  *Disk* note in [CONTRIBUTING.md](../../CONTRIBUTING.md) and decision
  [0053](../decisions/0053-shared-build-directory-on-nvme-scratch.md).
- A shared directory holds test binaries that carry the path of the worktree that built them. After a worktree is removed,
  run `find crates -name '*.rs' -exec touch {} +` in the others, or tests fail with NotFound.
- Never run `cargo clean` on a directory that another session may be using.
- Logs and other scratch files never go to `/tmp`: it is a memory disk, and the session dies when it is full.

## After the build

Report the result as it was: the command, the exit code, and every `SKIP` line of the summary. The logs are in
`target/local-ci/`. If a build was killed or the machine ran out of memory, tell the other sessions and the owner.
