---
id: OPTS-301
type: bug
title: "F-GEOM-OUTSIDE and F-XFORM-SCALE (104): harness false verdicts"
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

# OPTS-301: F-GEOM-OUTSIDE and F-XFORM-SCALE (104): harness false verdicts
## Observed behaviour

The harness gives false verdicts on thin silhouettes and glass (F-GEOM-OUTSIDE, F-XFORM-SCALE, 104).

## Expected behaviour

The harness gives the right verdict on thin silhouettes and glass. Owner: E4 in M-0054 phase E.

## Done when

- [ ] The false verdicts on the 104 objects are listed, with their cause.
- [ ] The harness gives the right verdict on thin silhouettes and glass, and a test covers it.

## Decision brief (2026-12-31)

**Number of open questions: 1.**

### Q1. How should the harness treat thin silhouettes and glass, where it gives false F-GEOM-OUTSIDE and F-XFORM-SCALE verdicts?

- **A. Per-category thresholds.** Benefit: the rule fits the categories it gets wrong. Cost: thresholds are tuned on the 104 objects, so they may not generalise. Risk: overfitting; a real defect in a thin object may pass.
- **B. A verdict of "unknown" for thin silhouettes and glass, with a reason.** Benefit: no false failures; the report says what could not be judged. Cost: less coverage per run. Risk: real defects in these categories are hidden as "unknown".
- **C. A per-object override list with a reason for each.** Benefit: explicit and auditable. Cost: a list to maintain. Risk: stale overrides after asset changes.

**Evidence.**
- `crates/opts-benchmark/src/scenery/verdict/rules.rs:15-30`: the existing "coverage not verifiable" result for alpha-tested objects is already an "unknown"-style outcome, so option B has a precedent in the same file.
- `crates/opts-benchmark/src/scenery/verdict/thresholds.rs` and `crates/opts-benchmark/tests/seeded_faults.rs` exist; the test file can show that a seeded real defect still fails under the chosen rule. I did not read the F-GEOM-OUTSIDE or F-XFORM-SCALE rule itself (unverified).
- The list of the 104 objects and their current verdicts is not in the repository (unverified).

**Recommendation: B now for thin silhouettes and glass, with a seeded-fault test that keeps a real defect failing; then A for any category that B leaves too wide.** If the owner defers, the 104 verdicts remain false in the report.

**Owner needs:** a benchmark run that lists the 104 verdicts; a visual check of a sample of five or so objects to confirm that the "false" verdicts really are false.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: "Unknown" with a reason for thin shapes and glass, plus a seeded fault that must still fail; see [0095](../../../decisions/0095-owner-decisions-2027-01-02-formats-and-evidence.md).
