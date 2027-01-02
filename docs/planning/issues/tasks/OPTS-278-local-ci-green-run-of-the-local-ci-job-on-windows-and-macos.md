---
id: OPTS-278
type: task
title: "Local CI: green run of the local-ci job on Windows and macOS"
status: in-progress
resolution: null
priority: medium
severity: null
milestone: null
epic: null
blocked_by: []
relates_to: [OPTS-198]
commits: []
labels: []
created: 2026-12-31
updated: 2027-01-02
---

# OPTS-278: Local CI: green run of the local-ci job on Windows and macOS
## Description

Owner request of 2026-12-23 (branch `agent/local-ci`): the modular runner, its modules, logs, `scripts/test_local_ci.py`, and the rules in CLAUDE.md and CONTRIBUTING.md. A full run on `198ca05e` passed.

The branch `agent/local-ci-any-os` adds a Python runner for Linux, macOS and Windows, and `--os` checks the workspace for the other systems.

Remaining: a green run of the `local-ci` job on Windows and on macOS.

## Done when

- [ ] The `local-ci` job is green on Windows.
- [ ] The `local-ci` job is green on macOS.

## Decision brief (2026-12-31)

**Question 1.** Must the `local-ci` job be green on Windows and macOS before this item closes, and who runs those runs?

**Options**
1. *Keep both OS targets.* A person runs the job on a real Windows and a real macOS machine, or the CI runners are used. Benefit: the `--os` claim is checked on the real systems. Cost: a macOS and a Windows machine (agents have neither here). Risk: the item stays open for as long as no one runs it.
2. *Keep both targets, run on GitHub runners.* Benefit: no owner machine needed. Cost: CI minutes; CLAUDE.md §2 says merges are decided by the local gate, not by GitHub checks, so a red or missing CI run must not block a merge. Risk: two sources of truth.
3. *Narrow the done-when to Linux and record Windows/macOS as "not verified".* Benefit: closes the item honestly. Cost: the cross-OS claim of OPTS-198 and the `--os` option stay unverified. Risk: low.

**Evidence**
- `docs/planning/issues/tasks/OPTS-278-*.md:12-17`: remaining work is one green run per OS.
- `docs/planning/BOARD.md:202`: describes the runner as `scripts/local-ci.sh`; `CLAUDE.md` section 4 names `scripts/local_ci.py`. Which file exists was not verified here.
- `.github/workflows/ci.yml` exists and mentions `local-ci` (grep hit); its job definitions were not read in full (unverified).
- `CLAUDE.md` section 2: the merge decision is local, not GitHub-based.

**Recommendation: option 1, with option 3 as the fallback.** The `--os` option is only worth having if it runs on the systems it claims. If no owner machine is available within the next milestone, take option 3 and state the gap in the ticket.

**If the owner defers:** the ticket stays `in-progress`; the Linux gate is unaffected. Nothing breaks, but the Windows/macOS claim stays unproven.

**What the owner provides:** a decision on OS scope; access to a Windows and a macOS machine (or approval to use GitHub runners); which of the two `local-ci` scripts is canonical, so `BOARD.md:202` can be corrected.

## Verification note (2027-01-02, branch `agent/verify-wave6`, origin/master `7865a60a`)

Still in-progress. Checked on master: `.github/workflows/ci.yml` has a `local-ci` job on `windows-latest` and `macos-latest`, and the Windows failure was recorded as ISS-259 (`24c095c6`, fix `384821bd`). No green run on Windows or macOS is recorded anywhere in the repository. The owner has dropped GitHub CI for gates, and this environment has no Windows or macOS machine, so the done-when items cannot be met here. Open: the owner's OS-scope decision (options 1, 2, 3 in the decision brief) and a green run on each OS.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: Linux, Windows and macOS all count. Each needs one green run of `local_ci.py` on a real machine or a manually started runner. GitHub CI never decides a merge. If no machine is found by the next milestone, the ticket says "not verified" for the missing system; see [0098](../../../decisions/0098-owner-decisions-2027-01-02-crates-gates-and-process.md).
