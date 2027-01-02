---
id: OPTS-042
type: gap
title: "Electric bus state of charge is not read"
status: done
resolution: completed
priority: low
severity: minor
milestone: M-0123
epic: null
blocked_by: []
relates_to: []
commits: [8c0df16d, a48eb4dc, 82e14cfc]
labels: []
created: 2026-11-22
updated: 2027-01-02
---

# OPTS-042: Electric bus state of charge is not read

| Field | Value |
| :--- | :--- |
| **Issue** | OPTS-042. Research item RG-01 in the [feature report](../../../audit/feature-research-omsi-lotus-2026-11-22.md), section 4 |
| **Severity** | minor |
| **Milestone** | [M-0123](../../../src/roadmap/phase-12/M-0123.md) Fuel and Battery State (assigned 2026-11-25, owner decision) |
| **Status** | done: `electric_battery` is the source, documented and tested (`a48eb4dc`); `elec_battery_load` is not read. |

## Problem

Electric buses are in the installed OMSI content, but OPTS cannot show or act on their charge level.

- The fuel and battery page lists as open the variable that carries an electric vehicle's state of charge. It is not in the predefined-variable list ([fuel-battery](../../../src/simulation/fuel-battery.md), open items, line 35). M-0123 repeats the item in its open list.
- The fuel model in `crates/opts-sim/src/vehicle/fuel.rs` (M-0123) covers a fuel store, its level and its torque cut. The report found no charge variable read from the scripts for electric vehicles.
- The 2026-11-18 matrix (section I) records the electric-bus content. The report did not re-check those corpus counts.

## Scope limit

Clean-room rule ([ADR-0002](../../../src/adr/0002-clean-room-policy.md)). Reading vehicle `.osc` scripts is allowed to find which variable is used and what its unit is, in prose only. Do not copy script text into the repository or into this file. No OMSI binaries and no decompiled code.

## Work

1. Find, in prose, which variable the electric vehicles' scripts use for the charge level, and its unit and range. Check the variable list in [varnamelist](../../../src/formats/text/vehicles/varnamelist.md) first.
2. Decide whether this belongs in M-0123, as the report suggests, or in a new item. Record the decision in M-0123.
3. If it belongs in M-0123, add the variable and the host input to the fuel-battery page and close the open item there. The code change is a separate issue.

## Done when

- The open item in `fuel-battery.md` is closed with the variable name, or the page records that electric charge is out of M-0123 with the milestone that takes it.
- The decision is on the M-0123 card.

## Research (2026-12-23)

Desk research: [ABS, ASR and electric state of charge: open questions](../../../dev/research/iss042-043-abs-asr-soc-2026-12-23.md).

- Answered: the docs name `electric_battery` (absolute units over `electric_battery_capacity` = 250) and `elec_battery_load` (fraction) as the electric charge families (section 4.1, from the 2026-11-24 note; not re-read here).
- Answered: master reads the charge of one family. Commit `8c0df16d` (on master, gate skipped) reads `electric_battery` (`crates/opts-sim/src/vehicle/fuel/charge.rs:11-31`); family `elec_battery_load` is not read, and no test names the charge code (section 4.2).
- Not met: the open item in `fuel-battery.md:35` is still open, and the M-0123 card records no decision (section 4.4).
- Proposed: name both variables and units on the fuel page, and decide whether the wired family stays (section 4.5). Owner decision.
- Plausibility: fetched sources give 170 to 288 kWh for city-bus packs (the 250 constant fits; 135 is below it). Urban consumption about 1.1 to 3.05 kWh/km is from search snippets only (section 5).

## Decision brief (2026-12-31)

**Question 1: Which variable and unit carry an electric vehicle's charge?** The open item is in `docs/src/simulation/fuel-battery.md` (about line 35, verified text: the variable for an electric vehicle's state of charge is not in the predefined list). The ticket's research note names two families: `electric_battery` (absolute, over a capacity of 250) and `elec_battery_load` (a fraction). Master reads only `electric_battery` (commit `8c0df16d`; `crates/opts-sim/src/vehicle/fuel/charge.rs`, present, not opened). Both are cited from the research note, which I did not re-read (unverified).
- A. Keep `electric_battery` as the one source; document both families and their units; add a unit test. Benefit: matches the code now. Cost: small. Risk: if some vehicles use the fraction, those are read wrong.
- B. Switch to `elec_battery_load`. Benefit: a fraction is easy to show. Cost: code change and tests. Risk: high if the scripts use the absolute family.
- C. Read both and prefer the one the vehicle writes. Benefit: robust. Cost: more logic. Risk: ambiguity.

*Recommendation: A,* then confirm the names and units on an OMSI installation. *If deferred:* the fuel page keeps its open item; the gap stays minor.

**Question 2: Does this belong in M-0123 or in a new item?** The research suggests M-0123 (fuel and battery state).
- A. In M-0123, with a decision note on its card. Benefit: one place for fuel and charge. Cost: milestone grows.
- B. A new item. Benefit: clear scope. Cost: another card.
- C. Out of scope, with the milestone that takes it named. Benefit: clear. Cost: a gap for later.

*Recommendation: A.* *If deferred:* no card decision; the open item stays.

**Question 3: Is the 250 constant plausible?** Research quotes city-bus packs of 170 to 288 kWh from web pages (unverified; snippets only). Not needed for the decision.

**Owner needs:** a check on an OMSI installation of the variable name and unit, recorded in prose (clean-room rule, CLAUDE.md §8); one decision on the M-0123 card.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: `electric_battery` stays the one source; document both families and units, and add a test; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
- **Q2.** Decision 2027-01-02: The work belongs to M-0123, with a note on its card; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
- **Q3.** Decision 2027-01-02: Keep 250 and mark its plausibility unverified; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).

## Close-out (2027-01-02, swarm b01)

- [x] The open item in `fuel-battery.md` is closed with the variable name: section 5 of the page names `electric_battery` and `elec_battery_load` with their units and limits (`a48eb4dc`). Units come from the earlier script readings; that the absolute unit is kWh and that 250 is plausible stay unverified (decision 0099 Q3).
- [x] The decision is on the M-0123 card (`a48eb4dc`).
- [x] Test (decision 0099 Q1): `a_script_owned_battery_takes_the_charge_of_electric_battery_and_is_not_drained_twice`, green with `cargo test -p opts-sim`.
