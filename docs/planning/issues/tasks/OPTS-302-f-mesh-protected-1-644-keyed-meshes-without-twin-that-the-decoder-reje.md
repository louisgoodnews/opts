---
id: OPTS-302
type: task
title: "F-MESH-PROTECTED (1,644): keyed meshes without twin that the decoder rejects"
status: backlog
resolution: null
priority: high
severity: null
milestone: M-0054
epic: null
blocked_by: []
relates_to: []
commits: []
labels: []
created: 2026-12-31
updated: 2027-01-02
---

# OPTS-302: F-MESH-PROTECTED (1,644): keyed meshes without twin that the decoder rejects
## Description

Research task for M-0054. 1,644 findings: keyed meshes without a twin that the decoder rejects. The decoder research was completed on 2026-10-16. The card says the findings need re-triage with the exact decoder.

## Done when

- [ ] The 1,644 findings are re-triaged with the exact decoder.
- [ ] The result is recorded in the issue.

## Decision brief (2026-12-31)

**Question 1. Re-triage the 1,644 `F-MESH-PROTECTED` findings with the exact decoder, or accept them as the known research limit?**

**Context.** The triage table gives 1,644 findings: keyed (scrambled) meshes without a plain twin that the decoder rejects; 1,276 "all meshes are scrambled", 340 "vertex positions are scrambled", 1,628 events "mesh extent is implausible" (`docs/src/meta/scenery-benchmark-triage-2026-10-12.md:33,60`). The triage calls it "a known research limit (M-0038, `o3d.md` addenda 5-7); not a harness error". The ticket says the findings need re-triage with the exact decoder.

**Options**
1. *Re-triage with the current decoder and record the counts per reason.* Benefit: the 1,644 figure becomes current; any decoder fix is visible. Cost: a run over the installation (compute time). Risk: low; read-only.
2. *Accept as the known limit, and close the re-triage.* Benefit: no work. Cost: the count may be stale (the decoder research was finished 2026-10-16). Risk: low, but the ticket stays unclosed.
3. *Drop the protected category from the benchmark.* Benefit: fewer misleading results. Cost: hides a real decode limit. Risk: medium.

**Recommendation: option 1**, run once, counts recorded in the issue. The categories stay as diagnostics; no change to the decoder is proposed here.

**Evidence:** `docs/src/architecture/scenery-benchmark.md:170` (how the category is defined); `docs/src/architecture/scenery-benchmark.md:189` (the sample's `F-MESH-PROTECTED` count of 26 of 1,018).

**If the owner defers:** the 1,644 figure stays from 2026-10-12; the limit remains documented.

**What the owner provides:** a path to the installation for the read-only run; approval to record the counts in the issue.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Open on 2027-01-02, not decided. Recommendation: Repeat the triage once with the present decoder and record the counts; see [0095](../../../decisions/0095-owner-decisions-2027-01-02-formats-and-evidence.md).
