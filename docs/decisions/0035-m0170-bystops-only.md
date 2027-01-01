# 0035: M-0170 builds stop-dependent fares by stops only; zone fares are not built

| Field | Value |
| :--- | :--- |
| **Status** | decided |
| **Date** | 2026-12-02 |
| **Decided by** | coordinator, on the research recommendation (option A) |
| **Scope** | M-0170; OPTS-053; `crates/opts-sim-passengers/src/passengers/fare.rs` |

## Context
ByZones has no data source: no ticket pack, Busstops.cfg entry or map carries a zone field. The zone table in fare.rs is a placeholder (`ZONE_TICKET_INDEX = [0,1,2]`) and is live code, not dormant. Price changes come from chrono folders switching packs. The Urbino fare script counts stops.

## Options
A. ByStops only, with the fare table from the active pack's `[ticket]` values and `max_stations`. Chosen.
B. ByZones from map data. Rejected: no zone field exists to read.
C. ByZones from an OPTS-authored table. Rejected: invented zone numbers would ship as rules (the risk 0011 rejected).

## Decision
Option A. `FareRule::ByZones` and `ZONE_TICKET_INDEX` are removed from any rule or gated behind an explicit not-built error. `FareStop.zone` is left out until a zone source exists. Acceptance: a test computes the price for two stops on one trip (the Berlin_1 pack), and a day-ticket exclusion test.

## Consequences
Unknown until a game run: whether OMSI picks the cheapest covering ticket, and whether `max_stations` counts stops or segments. The Busstops.cfg fourth numeric field is unexplained.

## Notes
- Implemented in `bf4401a4` (`crates/opts-sim-passengers/src/passengers/fare.rs`, `tests/fare.rs`): `fare_for_ride` returns `Result<Fare, FareError>`; `FareRule::ByZones` returns `FareError::ZonesNotBuilt`; `ZONE_TICKET_INDEX`, `COUNT_DAY_TICKETS` and `FareStop.zone` are removed. A day ticket is a `[ticket_2]` with `dayticket` set (`Ticket.day_ticket`); it never prices a single ride.
- Tests: six in `tests/fare.rs`, all pass on the branch. The first run on the parent code failed on the ByZones assertion (`left: Some(..)`, expected `None`); the ByStops tests already passed there because the rule existed.
