---
id: OPTS-328
type: epic
title: "Epic: fixtures at run time, so the post-restore touch of all crate sources is not needed (P2)"
status: blocked
resolution: null
priority: medium
severity: null
milestone: null
epic: null
blocked_by: [OPTS-331]
relates_to: []
commits: []
labels: [research, build, tests]
created: 2026-12-31
updated: 2026-12-31
---

# OPTS-328: Epic: fixtures at run time, so the post-restore touch of all crate sources is not needed (P2)
## Description

CLAUDE.md §1 and §4 require `find crates -name '*.rs' -exec touch {} +` after a worktree is removed, because 24 files read fixtures through `env!("CARGO_MANIFEST_DIR")`, which is fixed at compile time. The touch forces a recompile of the workspace. Proposal P2 in [cross-runtime-proposals-2026-12-31.md](../../../dev/research/cross-runtime-proposals-2026-12-31.md). Changing the rule is an owner decision (OPTS-331).

## Planned child tasks (not yet filed)

- Check that Cargo sets `CARGO_MANIFEST_DIR` for test binaries on the toolchain in use.
- Move the fixture lookup of the 24 files to a run-time lookup, with one shared helper.
- Measure crates recompiled after a worktree removal, before and after.

## Done when

- [ ] No test fails with NotFound after a worktree removal without the touch.
- [ ] The recompile count and the wall time of the next test run are recorded.
- [ ] CLAUDE.md §1 and §4 are changed only after the owner decision in OPTS-331.
