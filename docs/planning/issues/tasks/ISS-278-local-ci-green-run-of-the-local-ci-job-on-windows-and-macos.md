---
id: ISS-278
type: task
title: "Local CI: green run of the local-ci job on Windows and macOS"
status: in-progress
resolution: null
priority: medium
severity: null
milestone: null
epic: null
blocked_by: []
relates_to: [ISS-198]
commits: []
labels: []
created: 2026-12-31
updated: 2026-12-31
---

# ISS-278: Local CI: green run of the local-ci job on Windows and macOS
## Description

Owner request of 2026-12-23 (branch `agent/local-ci`): the modular runner, its modules, logs, `scripts/test_local_ci.py`, and the rules in CLAUDE.md and CONTRIBUTING.md. A full run on `198ca05e` passed.

The branch `agent/local-ci-any-os` adds a Python runner for Linux, macOS and Windows, and `--os` checks the workspace for the other systems.

Remaining: a green run of the `local-ci` job on Windows and on macOS.

## Done when

- [ ] The `local-ci` job is green on Windows.
- [ ] The `local-ci` job is green on macOS.
