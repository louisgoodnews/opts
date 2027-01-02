---
id: OPTS-313
type: task
title: "Blocking paths for specific vehicle types"
status: in-progress
resolution: null
priority: high
severity: null
milestone: M-0049
epic: null
blocked_by: []
relates_to: []
commits: []
labels: []
created: 2026-12-31
updated: 2027-01-02
---

# OPTS-313: Blocking paths for specific vehicle types
## Description

Blocking paths for specific vehicle types (M-0049, code and spec). Checked on 2026-10-19: the map tile holds `[rule]` records for `trucks`, `bus` and `no_cars` (counts 225, 89 and 82 in 500 sampled tiles) on a `[path]`. `LaneRules::allows(class)` already applies them to AI lane choice, spawning and lane changes.

Open: whether a rule stops the player (not found in OMSI's behaviour), a `taxi` type, and the meaning of the values and flags per type (the tiles page, marked as an open question).

## Done when

- [ ] It is decided, and tested, whether a rule stops the player.
- [ ] The `taxi` type is added, or the card's question is answered and recorded.
- [ ] The meaning of the values and flags per type is recorded on the tiles page.

## Decision brief (2026-12-31)

**Question 1. Does a `[rule]` vehicle-type block stop the player, or only AI vehicles?**

**Facts.** The `[rule]` records for `trucks`, `bus` and `no_cars` sit on a `[path]` in the map tile (checked 2026-10-19; `docs/planning/BOARD.md:265`). `LaneRules::allows(class)` applies them to AI lane choice, spawning and lane changes (`crates/opts-traffic-lanes/src/graph/lane_rules.rs:27`). The editor lists vehicle-type restrictions for cars, trucks, buses and taxis (`docs/src/formats/map/tiles.md:287`). Whether a rule stops the player was not found in OMSI's behaviour (ticket text).

**Options**
1. *The player is not stopped; AI only (status quo).* Benefit: matches what is known; no guesswork. Cost: a player driving a prohibited type is not restricted. Risk: low.
2. *The player is stopped at the rule (hard block).* Benefit: rule-abiding. Cost: no evidence it matches OMSI. Risk: high for a sim.
3. *The player gets a warning only.* Benefit: informs without blocking. Cost: a new message. Risk: low.

**Recommendation: option 1**, with a test that pins it; revisit when an OMSI observation exists. Option 3 is a cheap addition if wanted.

**Question 2. Add a `taxi` type?** The editor lists taxis (`tiles.md:287`), but no `taxi` rule record was found in the sampled tiles (not verified against the full corpus). **Recommendation:** add it only when a tile with that type is found; otherwise record in the tiles page that it is not in the files.

**Question 3. Meaning of values and flags per type.** The tiles page marks the type mapping as an inference (`tiles.md:287`). **Recommendation:** leave it marked as an inference until an in-game check shows what a rule does to a truck or bus.

**If the owner defers:** the status quo holds (AI only); the `taxi` and flag questions stay marked on the tiles page.

**What the owner provides:** a decision for Q1 (and whether option 3 is wanted); a test drive with a truck on a `trucks` path if an observation is wanted; a tile with a `taxi` rule if one is known.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: The rule applies to AI only; a test pins it; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
- **Q2.** Decision 2027-01-02: Add `taxi` only when a tile uses it; record that none was found in the sample; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
- **Q3.** Decision 2027-01-02: The mapping stays marked as an inference; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
