# 0053: Shared build directory for the batch deployment

- **Status:** accepted
- **Date:** 2026-12-05
- **Decided by:** the project owner (chose the nvme scratch directory); recorded by the coordinator
- **Research:** none; the choice came from the owner after the pre-deployment checks
- **Supersedes:** none. This is a deployment setting, not a change to the build itself.

## Context

The starter's contract (`docs/agents/CONTRACT.md`, section 6) requires every agent of a deployment
to build into one shared target directory, so that the build cache is shared and one wave builds at
a time. The directory is set in each agent's environment, never committed.

## Decision

Every agent of the batch deployment runs builds with:

    export CARGO_TARGET_DIR=/home/louisgoodnews/nvme2n1/Dokumente/opts-scratch/shared-target

The directory is outside the repository, on the nvme scratch disk, not in `/tmp` (CLAUDE.md section 3).

## Consequences

- Worktrees of the deployment do not get their own `target/`. Before a test run in a worktree that
  was created after another worktree built, its crate sources are touched, because test binaries
  keep the old manifest paths (CLAUDE.md section 4).
- The pre-commit hook inherits the variable, so commits made by the batch also build there.
- The directory grows with the deployment. It is cleared by hand when the batch is done.
