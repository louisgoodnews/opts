# 0022: The logger accepts per-target directive lists; the OPTS-002 check asserts its level took effect

| Field | Value |
| :--- | :--- |
| **Status** | decided |
| **Date** | 2026-12-01 |
| **Decided by** | coordinator, on the research recommendation (option c) |
| **Scope** | `crates/opts-logging` (level parsing); `scripts/ui-checks/iss002-browser-drive-by.sh`; OPTS-002 |

## Context
The OPTS-002 browser check set `OPTS_LOG_LEVEL="info,opts_bevy::control=debug"`. The logger treats the whole string as one level, fails to parse it, and silently falls back to INFO (`router.rs:55`). The DEBUG refusal line never prints, so the check's expectation cannot be seen. The request is not parsed differently: the body line reaches the auth gate and returns 1003.

## Options
a. Add a DEBUG line for unparseable lines. Does not fix the level bug, so does not help check 5.
b. Change the check to expect the -32700 reply. Weakens the acceptance: it no longer shows the auth gate was reached.
c. Make the logger accept directive lists (or reject them loudly at start), add a test for the directive list, and make the check assert that the level took effect. No wire change. Chosen.

## Decision
Option c. The check keeps its acceptance. Until the fix lands, the check may run with `OPTS_LOG_LEVEL=debug`.

## Consequences
A logger that silently falls back is a defect; a bad filter now fails at start. The rerun of the check is scheduled after the fix, under game.lock.
