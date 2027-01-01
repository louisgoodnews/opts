---
id: OPTS-218
type: task
title: "Research: built-in IDE-like editor for the scripting language"
status: done
resolution: completed
priority: medium
severity: null
milestone: M-0202
epic: null
blocked_by: []
relates_to: []
commits: [b3cde8b3]
labels: []
created: 2026-12-25
updated: 2026-12-25
---

# OPTS-218: Research: built-in IDE-like editor for the scripting language

| Field | Value |
| :--- | :--- |
| **Priority** | P2 |
| **Milestone** | [M-0202](../../../src/roadmap/phase-22/M-0202.md) |
| **Status** | done: report `b3cde8b3` in [218-editor.md](../../../dev/research/opts-scripting/218-editor.md). |
| **Area** | scripting language, runtime, editor (no code yet) |
| **Kind** | research |

## Summary

Decide the editor: how it is built into OPTS (native widgets in opts-gui or an embedded web view), the features an IDE needs for a new language (syntax highlighting, diagnostics, completion, go-to-definition, run and inspect in the game), and the cost of each.

## Acceptance criteria

- A report compares at least three editor approaches with cost and risk.
- The minimum feature set for the first release is listed, and the rest is deferred with reasons.
- The editor's use of the game (run a script, see its output) is specified.
