---
id: OPTS-266
type: epic
title: "Epic: a modular system of vehicle parts"
status: backlog
resolution: null
priority: low
severity: null
milestone: M-0210
epic: OPTS-264
blocked_by: []
relates_to: [OPTS-272]
commits: []
labels: []
created: 2026-12-31
updated: 2027-01-02
---

# OPTS-266: Epic: a modular system of vehicle parts

## Description

Adjustable parts for vehicles: body sections, window rows, doors, wheels, axles, lamps, mirrors, seats, handrails, driver's desk. Each part has named dimensions and fixed joints to its neighbours. The agent changes numbers and combines parts; the geometry comes from the part.

One part serves many vehicles, and an improved part improves all of them. This is approach A1 of the [earlier research](../../../dev/research/blender-toolkit/205-novel-approaches.md), extended from one bench to whole vehicles.

## Done when

- [ ] A specification says what a part is: dimensions, joints, materials, moving pieces and limits.
- [ ] A first set is enough for one simple solo bus.
- [ ] Parts that do not fit together are reported with the names of both joints.

## Decision brief (2026-12-31)

**Question 1: What does a part specification contain, and how are joints modelled?** Done-when 1 asks for dimensions, joints, materials, moving pieces and limits. The joint model decides whether "parts that do not fit" (Done-when 3) can be detected.
- A. Named joints with fixed frame transforms, and numeric ranges for moving pieces. Benefit: a mismatch can be reported with both joint names. Cost: more work at the start. Risk: low.
- B. Geometry only, with a list of joint names. Benefit: simpler. Cost: no range or fit check. Risk: mismatches found late.
- C. Parametric formulas per part. Benefit: flexible. Cost: hard to check. Risk: hard to debug.

*Recommendation: A.* It gives Done-when 3 directly. *If deferred:* the part specification cannot be written; OPTS-269 cannot name parts.

**Question 2: Which real bus is the first set for?** Done-when 2 asks for a first set that is "enough for one simple solo bus", but no bus is named. ADR-0002 and OPTS-271 forbid OMSI models as a reference, so the bus must be one with public dimensions that OPTS-265 can source.
- A. One public bus, chosen by the owner. Benefit: a real test of the system. Cost: OPTS-265 sourcing work first. Risk: dimensions disagree between sources.
- B. A fictional bus that only exercises the specification. Benefit: no sourcing needed. Cost: does not prove the fit to a real vehicle. Risk: low.

*Recommendation: B first, then A* once OPTS-265 has a reference sheet. *If deferred:* the first part set stays unspecified.

**Evidence read:** `OPTS-266` Description and Done-when. Not opened: `docs/dev/research/blender-toolkit/205-novel-approaches.md` (cited for approach A1; unverified).

**Owner needs:** choose the first bus (or accept B); approve the joint model (A).

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: Named joints with fixed frames, and number ranges for moving parts; see [0097](../../../decisions/0097-owner-decisions-2027-01-02-anima-editor-and-assets.md).
- **Q2.** Decision 2027-01-02: A fictional bus first, then a real one once OPTS-265 has a sheet; see [0097](../../../decisions/0097-owner-decisions-2027-01-02-anima-editor-and-assets.md).
