---
id: OPTS-269
type: epic
title: "Epic: scripting rebuilt objects with Anima"
status: backlog
resolution: null
priority: low
severity: null
milestone: M-0210
epic: OPTS-264
blocked_by: []
relates_to: [OPTS-252]
commits: []
labels: []
created: 2026-12-31
updated: 2027-01-02
---

# OPTS-269: Epic: scripting rebuilt objects with Anima

## Description

After building comes behaviour. A part of the modular system brings its Anima type with it, for example a swing door with its leaves, drive and safety edge. The agent, or a person, then writes only what is special about this vehicle, down to a single car with its quirks.

It depends on the Anima runtime (epic [OPTS-252](OPTS-252-epic-vbl-as-a-complete-language.md)) and on the way scripts say where a part sits.

## Done when

- [ ] A rebuilt bus gets working doors and lamps without a script written by hand.
- [ ] Names of parts in the model and in the script are checked against each other.

## Decision brief (2026-12-31)

**Question 1: How does a script say where a part sits?** Description says the way scripts say where a part sits is open (it depends on it). Done-when 2 requires that part names in the model and in the script are checked against each other.
- A. By joint or part name from the part specification of OPTS-266. Benefit: the same names in model and script, so the check in Done-when 2 is simple. Cost: joints must be named well. Risk: renaming breaks scripts; the check catches it.
- B. By numeric index in the part list. Benefit: simple. Cost: fragile when parts change. Risk: silent mismatch, which the check cannot catch.
- C. By a path such as `body/door_left`. Benefit: readable. Cost: a path grammar to design and test. Risk: more syntax for the Anima spec.

*Recommendation: A,* matching OPTS-266. *If deferred:* the epic stays in backlog; bus doors and lamps are scripted by hand, as today.

**Dependency:** OPTS-252 (Anima epic, `in-progress`) and its specification parts OPTS-255 to OPTS-258 (task files present, status not checked here). Part 2 (instances) is the natural place to fix the addressing rule.

**Evidence read:** `OPTS-269` Description and Done-when.

**Owner needs:** choose A, B or C for the addressing rule; it can wait for Anima specification part 2.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: By joint or part name from OPTS-266; see [0097](../../../decisions/0097-owner-decisions-2027-01-02-anima-editor-and-assets.md).
