---
id: ISS-320
type: epic
title: "Epic: Anima compile speed (parse, check, startup)"
status: backlog
resolution: null
priority: medium
severity: null
milestone: null
epic: null
blocked_by: [ISS-260]
relates_to: [ISS-261, ISS-262, ISS-263, ISS-323]
commits: []
labels: [docs, research]
created: 2026-12-31
updated: 2026-12-31
---

# ISS-320: Epic: Anima compile speed (parse, check, startup)

## Description

Make Anima fast to parse, check and load. Proposals P1, P2, P3, P10 of the report
[anima-runtime-proposals-2026-12-31.md](../../../dev/research/anima-runtime-proposals-2026-12-31.md).

Planned child tasks (no files yet):

- Intern names at lexing and span as byte offsets (P1), in [ISS-260](../tasks/ISS-260-anima-lexer.md).
- Recheck by signature hash (P2), after [ISS-263](../tasks/ISS-263-anima-type-checker.md).
- Generate code only for reached types (P3), after decision D1 in [ISS-323](../tasks/ISS-323-anima-performance-spec-decisions.md).
- Persistent bytecode cache keyed by source, compiler and host interface hashes (P10).
- Measurement: parse MB/s, check ms, compile ms and cold and warm start on a vehicle pack.

## Done when

- [ ] A parse, check and cold-start baseline is measured and recorded in the report.
- [ ] Each child task above is filed, or dropped with a reason.
