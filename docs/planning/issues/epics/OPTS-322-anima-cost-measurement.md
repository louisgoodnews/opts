---
id: OPTS-322
type: epic
title: "Epic: Anima budget and cost measurement"
status: backlog
resolution: null
priority: high
severity: null
milestone: null
epic: null
blocked_by: []
relates_to: [OPTS-255, OPTS-258, OPTS-323]
commits: []
labels: [docs, research]
created: 2026-12-31
updated: 2026-12-31
---

# OPTS-322: Epic: Anima budget and cost measurement

## Description

Measure before building. ADR-0061 section 12 sets no number for "the VM is too slow". This epic gives the
baseline and the numbers that the other epics need. Proposals P9 and P12 of the report
[anima-runtime-proposals-2026-12-31.md](../../../dev/research/anima-runtime-proposals-2026-12-31.md).

Planned child tasks (no files yet):

- Measure the existing `.osc` VM on a bus tick: instructions and ns per tick (P12), as the baseline.
- Set the native-code threshold with the owner (decision D5 in [OPTS-323](../tasks/OPTS-323-anima-performance-spec-decisions.md)).
- Profile-pinned budget per type in `pack.toml` (P9), after decision D4.
- Measure the share of no-op ticks in proof 1 (input to P8).

## Done when

- [ ] The `.osc` baseline is recorded in the report, with the host and the command.
- [ ] D5 is decided and written into [ADR-0061](../../../src/adr/0061-anima-language.md) section 12.
