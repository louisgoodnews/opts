---
id: ISS-159
type: task
title: "Static merging (instancing layer c) is researched but not productised"
status: backlog
resolution: null
priority: high
severity: null
milestone: M-0189
epic: null
blocked_by: []
relates_to: [ISS-183]
commits: [87bf1ea6]
labels: []
created: 2026-12-11
updated: 2027-01-01
---

# ISS-159: Static merging (instancing layer c) is researched but not productised

| Field | Value |
| :--- | :--- |
| **Priority** | P1 |
| **Milestone** | [M-0189](../../../src/roadmap/phase-20/M-0189.md) (phase 20) |
| **Status** | open: the setting `graphics.static_merging` is in (ISS-183, `87bf1ea6`, off by default); bench and game check open, blocked by installed game data (see Status note) |
| **Decision memo** | decision memo: docs/dev/research/decision-memos-2026-12-27.md |
| **Audit** | [perf-paradigms-2026-12-11](../../../dev/audits/perf-paradigms-2026-12-11.md) §1.1 item 5; §3.1 |

## Summary

Measured in the research: 16 to 18 % less process CPU per frame in two of three scenes (`docs/src/architecture/instancing-research.md:16`); the research proposes the milestone at `:138`. Gating code: `crates/opts-bevy-instancing/src/lib.rs` (`OPTS_INSTANCING`).

## Owner decision (2026-12-11)

R5 approved: go ahead with static merging, behind a user setting (Q4).

## Acceptance

- Instancing bench on an idle machine, five repetitions, three scenes.
- Setting and default as decided in Q4 (ISS-183).
- Culling granularity and memory risks recorded in the setting's docs.

## Status note (2027-01-01, `agent/iss159`)

* Checked on the branch: the setting `graphics.static_merging` exists (`crates/opts-game/src/settings_registry/static_merging.rs`), default `false`, applies at the next map load. The default stays off until the bench below says otherwise (decision memo, `docs/dev/research/decision-memos-2026-12-27.md` line 74).
* **Blocked: bench (acceptance 1).** Five repetitions, three scenes (Berlin-Spandau, Grundorf, Gladbeck) on an idle machine need the installed OMSI 2 data. The worktree host has no OMSI install (`scripts/instancing-bench.sh` defaults to a path under `/home/louisgoodnews/...`). Not run.
* **Open: risk text in the setting docs (acceptance 3, partly met).** The row in `docs/src/reference/settings.md` and the `set-static-merging-desc` text in `messages_en.ftl` / `messages_de.ftl` say "more memory" and "coarser steps" only. They do not name the 64 m cell, the excluded objects (scripts, lights, animation, `[visible]`, LOD, driven light maps) or the per-placement memory cost. Changing the text needs `UPDATE_SETTINGS_DOC=1 cargo test -p opts-game settings_registry` (a full opts-game build), so it is left for a build-capable run.
* Game check (ISS-183) still open: not run, needs the installed game.
