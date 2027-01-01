---
id: OPTS-259
type: bug
title: "The Windows check fails because NativePackError is too large"
status: done
resolution: completed
priority: high
severity: minor
milestone: M-0207
blocked_by: []
relates_to: []
commits: [384821bd]
labels: []
created: 2026-12-31
updated: 2026-12-31
---

# OPTS-259: The Windows check fails because NativePackError is too large

## Description

The module `65-other-os` of `local_ci.py` failed on 2026-12-31: Clippy for `x86_64-pc-windows-msvc` refuses error types
of 128 bytes and more. `NativePackError` in `opts-catalogue` has 120 bytes on Linux and 128 on Windows, because a path
is 8 bytes larger there. The type is on `master` since the native pack discovery was added, so the check fails there
too. Nothing was wrong at run time.

## Done when

- [x] The error is smaller, and a test that runs on every system notices if it grows again.
