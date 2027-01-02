---
id: OPTS-299
type: bug
title: "[matl_alpha] 0 must ignore texture alpha (F-GEOM-PARTIAL, F-RENDER-EMPTY)"
status: in-progress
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

# OPTS-299: [matl_alpha] 0 must ignore texture alpha (F-GEOM-PARTIAL, F-RENDER-EMPTY)
## Observed behaviour

With `[matl_alpha] 0`, the texture alpha is used. The findings F-GEOM-PARTIAL and F-RENDER-EMPTY (236) and the silent `unknown` ones are the evidence named on the card.

## Expected behaviour

`[matl_alpha] 0` ignores the texture alpha.

Status on the card: implemented (`9a57c94e`), not corpus-verified.

## Done when

- [ ] The corpus check is run on the affected objects.
- [ ] The findings F-GEOM-PARTIAL and F-RENDER-EMPTY are re-triaged on the corpus result.

## Decision brief (2026-12-31)

**Number of open questions: 1.**

### Q1. Is the `[matl_alpha] 0` change (commit `9a57c94e`) accepted before the corpus check runs?

- **A. Close on code review and the unit tests.** Benefit: no owner time. Cost: none now. Risk: the commit subject itself says "untested at corpus level"; a wrong geometry or render result would reach the corpus unseen.
- **B. Owner runs the corpus check on the affected objects, then the two findings are re-triaged.** Benefit: evidence before the findings (F-GEOM-PARTIAL, F-RENDER-EMPTY, the silent `unknown` ones) are reclassified. Cost: one run on a machine with the OMSI install. Risk: the ticket stays `in-progress` for longer.
- **C. Revert `9a57c94e` until the corpus check passes.** Benefit: no unchecked behaviour on `master`. Cost: the known alpha bug returns. Risk: churn in the texture path.

**Evidence.**
- `git merge-base --is-ancestor 9a57c94e origin/master` succeeds: the commit is on `master`, so reverting is a real option.
- Commit subject: `wip: [matl_alpha] 0 is opaque (E2, untested at corpus level)`.
- `crates/opts-benchmark/src/scenery/verdict/rules.rs:23-30`: an alpha-tested object that renders nothing is reported as "coverage not verifiable", not as F-RENDER-EMPTY, when every judged view is alpha-tested. So the F-RENDER-EMPTY count depends on this rule as well as on the fix.
- The list of affected objects is not in the repository (unverified).

**Recommendation: B.** The change is cheap to check once the install is available, and the findings cannot be re-triaged without the run. Also note for the owner: `CLAUDE.md` section 2 says not to merge code that was not checked. This change was merged to `master` as `wip`, so the owner may want to decide whether that is acceptable, or whether B should happen before the next merge of this area.

**If the owner defers:** the change stays on `master` unverified at corpus level; the two findings keep their current verdicts.

**Owner needs:** an OMSI install on the build machine, and a run of the corpus check on the objects named in the ticket's evidence (the list is not in the repository).

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: The corpus check comes before acceptance and before the next merge in this area; see [0095](../../../decisions/0095-owner-decisions-2027-01-02-formats-and-evidence.md).
