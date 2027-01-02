---
id: OPTS-265
type: epic
title: "Epic: references and facts for a rebuild"
status: backlog
resolution: null
priority: low
severity: null
milestone: M-0210
epic: OPTS-264
blocked_by: []
relates_to: [OPTS-271]
commits: []
labels: []
created: 2026-12-31
updated: 2027-01-02
---

# OPTS-265: Epic: references and facts for a rebuild

## Description

The agent collects what it needs to know about a vehicle: dimensions, axle positions, door layout, build variants and pictures from several sides, for example from Wikipedia and Wikimedia Commons.

The result is a **reference sheet** per vehicle. Each fact names its source, each picture its author and licence, and contradictions between sources stay visible. What is not known is marked as estimated, never as fact.

## Done when

- [ ] The format of the reference sheet is specified.
- [ ] An agent fills one for a real bus, and a person can check every number by its source.
- [ ] A picture without a known licence is rejected by a check.

## Decision brief (2026-12-31)

**Question 1: What format is the reference sheet?** The ticket requires a format spec (Done-when 1), per-fact sources, per-picture licence, and estimates marked as estimates.
- A. One structured file per vehicle (for example TOML) with value, unit, source, estimate flag and licence per picture. Benefit: a check can reject a missing licence and a person can trace each number. Cost: a small schema and its tests. Risk: schema changes later.
- B. A Markdown page per vehicle. Benefit: easy to read. Cost: no machine check. Risk: numbers drift from their sources.
- C. A database or JSON schema with tooling. Benefit: strongest checks. Cost: highest; more than one bus needs. Risk: over-build.

*Recommendation: A,* because Done-when 3 (the licence check) needs fields a machine can read. *If deferred:* no sheet exists; the licence check cannot be written.

**Question 2: Which picture licences count as known?** Done-when 3 rejects pictures without a known licence. Which licences are accepted is a legal question. OPTS-271 (backlog) asks whether a CC BY-SA picture that was only measured passes its licence to the model.
- A. Accept only licences the owner lists (for example CC BY, CC BY-SA, public domain). Benefit: clear rule. Cost: owner review. Risk: low.
- B. Accept any licence with an author and a link. Benefit: more pictures. Cost: attribution rules for every picture. Risk: medium.
- C. Owner's own photos only. Benefit: no licence risk. Cost: few pictures. Risk: low.

*Recommendation: A,* with the list taken from the OPTS-271 report. Legal reading is not part of this brief (unverified). *If deferred:* the check stays unwritten.

**Evidence read:** `OPTS-265` Description and Done-when; `OPTS-271` Description (scope of the licence question). Not verified: the OPTS-271 report, which does not yet exist as a written answer.

**Owner needs:** choose the format (A, B or C); supply the accepted licence list after OPTS-271.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: One TOML file per vehicle: value, unit, source, estimate flag, and licence per picture; see [0097](../../../decisions/0097-owner-decisions-2027-01-02-anima-editor-and-assets.md).
- **Q2.** Open on 2027-01-02, not decided. Recommendation: Accept only licences on a list taken from OPTS-271; see [0097](../../../decisions/0097-owner-decisions-2027-01-02-anima-editor-and-assets.md).
