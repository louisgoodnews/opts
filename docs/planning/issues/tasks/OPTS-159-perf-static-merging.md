---
id: OPTS-159
type: task
title: "Static merging (instancing layer c) is researched but not productised"
status: backlog
resolution: null
priority: high
severity: null
milestone: M-0189
epic: null
blocked_by: []
relates_to: [OPTS-183]
commits: [87bf1ea6]
labels: []
created: 2026-12-11
updated: 2027-01-02
---

# OPTS-159: Static merging (instancing layer c) is researched but not productised

| Field | Value |
| :--- | :--- |
| **Priority** | P1 |
| **Milestone** | [M-0189](../../../src/roadmap/phase-20/M-0189.md) (phase 20) |
| **Status** | open: the setting `graphics.static_merging` is in (OPTS-183, `87bf1ea6`, off by default); bench and game check open, blocked by installed game data (see Status note) |
| **Decision memo** | decision memo: docs/dev/research/decision-memos-2026-12-27.md |
| **Audit** | [perf-paradigms-2026-12-11](../../../dev/audits/perf-paradigms-2026-12-11.md) §1.1 item 5; §3.1 |

## Summary

Measured in the research: 16 to 18 % less process CPU per frame in two of three scenes (`docs/src/architecture/instancing-research.md:16`); the research proposes the milestone at `:138`. Gating code: `crates/opts-bevy-instancing/src/lib.rs` (`OPTS_INSTANCING`).

## Owner decision (2026-12-11)

R5 approved: go ahead with static merging, behind a user setting (Q4).

## Acceptance

- Instancing bench on an idle machine, five repetitions, three scenes.
- Setting and default as decided in Q4 (OPTS-183).
- Culling granularity and memory risks recorded in the setting's docs.

## Status note (2027-01-01, `agent/iss159`)

* Checked on the branch: the setting `graphics.static_merging` exists (`crates/opts-game/src/settings_registry/static_merging.rs`), default `false`, applies at the next map load. The default stays off until the bench below says otherwise (decision memo, `docs/dev/research/decision-memos-2026-12-27.md` line 74).
* **Blocked: bench (acceptance 1).** Five repetitions, three scenes (Berlin-Spandau, Grundorf, Gladbeck) on an idle machine need the installed OMSI 2 data. The worktree host has no OMSI install (`scripts/instancing-bench.sh` defaults to a path under `/home/louisgoodnews/...`). Not run.
* **Open: risk text in the setting docs (acceptance 3, partly met).** The row in `docs/src/reference/settings.md` and the `set-static-merging-desc` text in `messages_en.ftl` / `messages_de.ftl` say "more memory" and "coarser steps" only. They do not name the 64 m cell, the excluded objects (scripts, lights, animation, `[visible]`, LOD, driven light maps) or the per-placement memory cost. Changing the text needs `UPDATE_SETTINGS_DOC=1 cargo test -p opts-game settings_registry` (a full opts-game build), so it is left for a build-capable run.
* Game check (OPTS-183) still open: not run, needs the installed game.

## Decision brief (2026-12-31)

Prepared by the decision-prep pass (group 04). Nothing here is decided. Priority P1. Evidence: Acceptance and Summary (read). `docs/src/architecture/instancing-research.md:16` (read): layer (c) static merging gives about 16 to 18 % less process CPU per frame in two of three scenes, with culling and memory risks. The setting `graphics.static_merging` exists (`crates/opts-world-load/src/job/options.rs:12-15`, read). Memo section B (read): "Standard erst nach Bench", no threshold in the ticket.

Open questions: 2.

### Q1. Default value of `graphics.static_merging`: off or on, after the bench?

- **(a) Default off until the bench on three scenes shows the gain, five repetitions on an idle machine.** Benefit: no risk for players on the default path. Cost: players must opt in. Risk: low.
- **(b) Default on now.** Benefit: gain for everyone. Cost: culling granularity and memory risk (recorded by the research) reach all players. Risk: medium.
- **Recommendation: (a).** **If deferred:** the setting exists and stays off by default (the current state, as far as the ticket says).
- **Owner needs to provide:** the choice after the bench.

### Q2. Run the instancing bench on an idle machine (five repetitions, three scenes).

- **Recommendation:** owner runs it, or the agent runs it on a machine the owner names as idle; the bench plan is the first step in the memo. **If deferred:** no number for the 16 to 18 % claim on this build.
- **Owner needs to provide:** an idle machine and the run.

### Decision order for this ticket
Q2 (the bench) first, then Q1.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: Off by default until the bench shows a gain on three scenes; see [0096](../../../decisions/0096-owner-decisions-2027-01-02-performance.md).
- **Q2.** Open on 2027-01-02, not decided. Recommendation: Five repetitions on an idle machine; see [0096](../../../decisions/0096-owner-decisions-2027-01-02-performance.md).
