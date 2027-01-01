---
id: OPTS-254
type: bug
title: "local_ci prints lines of two parallel modules into one line"
status: done
resolution: completed
priority: medium
severity: minor
milestone: M-0052
blocked_by: []
relates_to: [OPTS-231]
commits: [803a6204]
labels: []
created: 2026-12-31
updated: 2026-12-31
---

# OPTS-254: local_ci prints lines of two parallel modules into one line

## Description

`print` writes a line and its line end in two steps. `scripts/ci/runner.py` calls it from two threads, so a line of one
module can land between them. Seen on 2026-12-31: `65-o | targets ...,x86_64-unknown-freebsd10-a | ran-a`. The test that
reads this output (`scripts/test_local_ci.py`, module `30-script-tests`) then fails now and then on unchanged code.

The module logs are not affected, only the console output.

## Done when

- [x] A line is written whole; a test that forces the thread change fails without the fix.
