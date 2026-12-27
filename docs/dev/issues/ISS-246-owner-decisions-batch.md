# ISS-246: Owner decisions open after the 2026-12-27 research

| Field | Value |
| :--- | :--- |
| **Priority** | P1 |
| **Milestone** | none |
| **Status** | open: research note docs/dev/research/open-points-2026-12-27.md, owner decision open. |
| **Area** | process and tooling |
| **Source** | docs/dev/research/owner-questions-2026-12-27.md |

## Summary

Four decisions block work: (1) integer to float widening in the checker (ISS-221), (2) the host surface for vehicles and persons (ISS-221, depends on ISS-223), (3) the counting allocator for benches (ISS-240, and ISS-182 cites a missing ADR 0071), (4) whether Chrono overlay tiles reuse the base parse (ISS-243). Each option and a recommendation is in the research note.

## Acceptance criteria

- Each decision recorded in its ticket and, where it changes a rule, in docs/decisions/.
- ISS-221 host surface split into the parts that can close now and the parts that wait for ISS-223.
- ISS-182 points at a real decision record.
