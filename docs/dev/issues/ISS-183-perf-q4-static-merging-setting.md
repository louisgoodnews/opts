# ISS-183: Owner decision Q4: productise static merging as a setting now?

| Field | Value |
| :--- | :--- |
| **Priority** | P1 |
| **Milestone** | [M-0189](../../src/roadmap/phase-20/M-0189.md) (phase 20) |
| **Status** | done: owner decided 2026-12-11: productise static merging behind a user setting; not yet in code (M-0189); recorded in `docs/src/roadmap/phase-20/M-0189.md` |
| **Audit** | [perf-paradigms-2026-12-11](../audits/perf-paradigms-2026-12-11.md) §9 question 4 |

## Summary

Should static merging (instancing layer c) be productised as a setting now, given its culling risks (P1 item 5)?

## Decision (owner, 2026-12-11)

Static merging is productised now, behind a user setting.

The options list from the audit is kept below for the record.


## Research (2026-12-24)

Note: [iss183-2026-12-24.md](../research/iss183-2026-12-24.md). Not carried out: merging is still the `OPTS_INSTANCING=merge` environment variable (`crates/opts-bevy-instancing/src/lib.rs:27-35`), with no settings key. Open: default value and scope.
