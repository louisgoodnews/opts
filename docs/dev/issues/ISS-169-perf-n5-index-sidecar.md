# ISS-169: N5: index sidecar gives zero-parse record views for OMSI text files

| Field | Value |
| :--- | :--- |
| **Priority** | P1 |
| **Milestone** | [M-0188](../../src/roadmap/phase-20/M-0188.md) (phase 20) |
| **Status** | approved: research spike first (owner, 2026-12-11) |
| **Audit** | [perf-paradigms-2026-12-11](../audits/perf-paradigms-2026-12-11.md) §5 N5; §6 C2 |

## Summary

First load writes byte offsets of records keyed by file content hash; later loads map or read the file and build typed views without parsing unused records. Estimate 2× to 5× on text-heavy tiles (not measured).


## Owner decision (2026-12-11)

N5 decided 2026-12-11: research spike first (measure the gain before any sidecar is built).
## Falsification

- Falsified if not at least 2× faster for used records, or if building the index costs more than it saves in the first run.
- Safe variant (reused buffer) first; mmap needs Q3.
