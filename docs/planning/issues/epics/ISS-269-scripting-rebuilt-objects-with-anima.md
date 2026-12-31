---
id: ISS-269
type: epic
title: "Epic: scripting rebuilt objects with Anima"
status: backlog
resolution: null
priority: low
severity: null
milestone: M-0210
epic: ISS-264
blocked_by: []
relates_to: [ISS-252]
commits: []
labels: []
created: 2026-12-31
updated: 2026-12-31
---

# ISS-269: Epic: scripting rebuilt objects with Anima

## Description

After building comes behaviour. A part of the modular system brings its Anima type with it, for example a swing door with its leaves, drive and safety edge. The agent, or a person, then writes only what is special about this vehicle, down to a single car with its quirks.

It depends on the Anima runtime (epic [ISS-252](ISS-252-epic-vbl-as-a-complete-language.md)) and on the way scripts say where a part sits.

## Done when

- [ ] A rebuilt bus gets working doors and lamps without a script written by hand.
- [ ] Names of parts in the model and in the script are checked against each other.
