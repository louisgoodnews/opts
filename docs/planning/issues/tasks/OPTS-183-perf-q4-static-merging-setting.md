---
id: OPTS-183
type: task
title: "Owner decision Q4: productise static merging as a setting now?"
status: done
resolution: completed
priority: high
severity: null
milestone: M-0189
epic: null
blocked_by: []
relates_to: []
commits: [87bf1ea6]
labels: []
created: 2026-12-11
updated: 2026-12-26
---

# OPTS-183: Owner decision Q4: productise static merging as a setting now?

| Field | Value |
| :--- | :--- |
| **Priority** | P1 |
| **Milestone** | [M-0189](../../../src/roadmap/phase-20/M-0189.md) (phase 20) |
| **Status** | done (code): `87bf1ea6`; game check open |
| **Audit** | [perf-paradigms-2026-12-11](../../../dev/audits/perf-paradigms-2026-12-11.md) §9 question 4 |

## Summary

Should static merging (instancing layer c) be productised as a setting now, given its culling risks (P1 item 5)?

## Decision (owner, 2026-12-11)

Static merging is productised now, behind a user setting.

The options list from the audit is kept below for the record.


## Research (2026-12-24)

Note: [iss183-2026-12-24.md](../../../dev/research/iss183-2026-12-24.md). Not carried out: merging is still the `OPTS_INSTANCING=merge` environment variable (`crates/opts-bevy-instancing/src/lib.rs:27-35`), with no settings key. Open: default value and scope.

Update 2026-12-25: the setting `graphics.static_merging` landed in `87bf1ea6` (PR #40), off by default; this paragraph describes the state before that change.

## Implementation

The setting is `graphics.static_merging` (graphics page, off by default, applies at the next map load), declared in `crates/opts-game/src/settings_registry/static_merging.rs` and read once per load in `loading_pipeline/init.rs`. On, it does what `OPTS_INSTANCING=merge` does (handle sharing and merging of all static scenery); off, the environment variable decides as before. `render.stats` (`instancing_mode`) still reports the environment variable only. Default off and one switch for all static scenery are the implementer's choice; the owner named neither. Game check open.
