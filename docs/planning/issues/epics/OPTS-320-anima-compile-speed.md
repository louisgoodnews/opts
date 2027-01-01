---
id: OPTS-320
type: epic
title: "Epic: Anima compile speed (parse, check, startup)"
status: blocked
resolution: null
priority: medium
severity: null
milestone: null
epic: null
blocked_by: [OPTS-260]
relates_to: [OPTS-261, OPTS-262, OPTS-263, OPTS-323]
commits: []
labels: [docs, research]
created: 2026-12-31
updated: 2026-12-31
---

# OPTS-320: Epic: Anima compile speed (parse, check, startup)

## Description

Make Anima fast to parse, check and load. Proposals P1, P2, P3, P10 of the report
[anima-runtime-proposals-2026-12-31.md](../../../dev/research/anima-runtime-proposals-2026-12-31.md).

Planned child tasks (no files yet):

- Intern names at lexing and span as byte offsets (P1), in [OPTS-260](../tasks/OPTS-260-anima-lexer.md).
- Recheck by signature hash (P2), after [OPTS-263](../tasks/OPTS-263-anima-type-checker.md).
- Generate code only for reached types (P3), after decision D1 in [OPTS-323](../tasks/OPTS-323-anima-performance-spec-decisions.md).
- Persistent bytecode cache keyed by source, compiler and host interface hashes (P10).
- Measurement: parse MB/s, check ms, compile ms and cold and warm start on a vehicle pack.

## Done when

- [ ] A parse, check and cold-start baseline is measured and recorded in the report.
- [ ] Each child task above is filed, or dropped with a reason.
