---
id: OPTS-036
type: bug
title: "Free drive boards no passenger"
status: blocked
resolution: null
priority: high
severity: major
milestone: M-0152
epic: null
blocked_by: []
relates_to: []
commits: [7e465ce7, d834b520, 7960b323]
labels: []
created: 2026-11-22
updated: 2027-01-02
---

# OPTS-036: Free drive boards no passenger

| Field | Value |
| :--- | :--- |
| **Issue** | OPTS-036 (local register: [issues-2026-11-18](../../../audit/issues-2026-11-18.md)) |
| **Severity** | major (player) |
| **Milestone** | [M-0152](../../../src/roadmap/phase-16/M-0152.md) Free-drive boarding rule; builds on [M-0101](../../../src/roadmap/phase-4/M-0101.md) |
| **Feature audit** | FEAT-05 in [feature-audit-2026-11-18](../../../audit/feature-audit-2026-11-18.md) |
| **Status** | blocked: needs one in-game check of a free drive at a timetabled stop (decision 0099). |

## Problem

A free drive (the wizard default, "No trip") boards no passenger at any stop.

- `admits(dest, bus)` in `crates/opts-sim/src/passengers/destination.rs` (line 88) needs both destinations to be `Some` and equal.
- A bus without a timetable run has destination `None` (`crates/opts-game/src/passengers/destinations.rs`, lines 56-60), so nobody boards.
- The default mode is the first thing a new player meets.

## Decision (owner, 2026-11-22)

A free drive (no trip) boards any waiting person whose destination the stop serves. The line and destination of the bus are not matched. The rule is recorded in:

- [M-0101 card](../../../src/roadmap/phase-4/M-0101.md) (status line)
- [passengers.md](../../../src/simulation/passengers.md) (Destinations bullet)
- [M-0152](../../../src/roadmap/phase-16/M-0152.md)

## Work

1. Read how a waiting person's destination and a stop's served trips are represented (`destinations.rs`, `admits`). Write the rule as a spec line in `passengers.md` before code, if the spec and the decision differ.
2. Change `admits` (or the caller) so that a bus with destination `None` admits a person whose destination the stop serves. A bus with a trip keeps the current rule.
3. Add a boarding test with `bus = None`: a person whose destination the stop serves boards; one whose destination it does not serve stays. The test must fail when the new branch is removed.
4. Update the M-0152 card, the board line and the register row (status: code done) in the same commit.

## Done when

- A free drive takes passengers at a stop that serves their destination, shown by a test that drives the boarding path (not only `admits`): `passengers::system::board::tests::a_free_drive_boards_an_unseen_passenger_whose_destination_the_stop_serves` drives `board_unseen`, and `a_free_drive_boards_a_walking_passenger_whose_destination_the_stop_serves` drives `walk_to_doors`. Both use a `bus = None` and in-code fixtures: no installed game data is needed, and nothing skips. A person whose destination the stop does not serve stays behind in both tests. The two functions are driven without ECS. A third test, `passengers::system::board::system_tests::update_passengers_boards_a_free_drive_passenger_whose_destination_the_stop_serves`, runs the real `update_passengers` system through a Bevy `Schedule` with a `PlayerVehicle` bus (no route, so `bus = None`), a unit whose entry 0 is open through a `VehicleScripts` engine, and the same two waiting people. It shows the served person boards and the unserved one stays. It does not run the game: stop arrival (`arrive_at_stop`) does not run, because the test world has no bus stop markers, so the waiting people are set up by hand.
- The tests fail when the free-drive branch is removed. Checked 2026-11-22: with `(Some(_), None) => false` both fail (assertions `the served person boards`, `only the served person boards`), and the branch restored passes.
- Removal check for the `update_passengers` test (2026-11-22, `agent/passengers-system`): with `(Some(_), None) => false` it fails at `the served person boards through the open entry` (left 0, right 1); with the arm restored it passes.
- Open: the in-game check (M-0152 acceptance 3, a free drive at a timetabled stop). The game was not run.
- M-0152 and the board say what was built, with the commit hash.

## Decision brief (2026-12-31)

### Q1. Does the free-drive boarding rule need a game check before the ticket closes?

- **Options**
  - A. Close on the tests plus the owner decision (2026-11-22). Benefit: fast; three tests drive the real boarding path. Cost: the timetabled-stop case is not seen in the game. Risk: low, the rule is narrow.
  - B. Require one in-game check at a timetabled stop (M-0152 acceptance 3) before closing. Benefit: covers the negative half (a person whose destination the stop does not serve stays). Cost: one game session. Risk: low.
  - C. Also write the rule as a line in `passengers.md` first (work step 1), if spec and decision differ. Cost: a short doc edit. Risk: none.
- **Evidence**
  - `admits` in `crates/opts-sim-passengers/src/passengers/destination.rs:91`; the match arm `(Some(_), None) => true` is at line 95 (verified 2026-12-31). The ticket cites the old path `crates/opts-sim/...:88`, now moved.
  - Tests named in the ticket are in `crates/opts-sim-passengers`/`opts-game` (names not re-run here; **unverified**).
- **Recommendation: B, plus C if the spec line is missing.** The tests prove the branch; only the game proves the stop logic at a timetabled stop.
- **If the owner defers:** the ticket stays `in-progress`; the free drive already boards in code on master.
- **Owner provides:** one game run: a free drive with a bus at a stop that serves some waiting passengers. Report which board.

**Index hand-off:** Q1 (in-game check before close) is the single decision.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: One in-game check at a timetabled stop comes before closing; add the rule to `passengers.md` if it is missing; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).

## Blocked (2027-01-02)

2027-01-02 swarm b01: blocked, needs a game run. The rule and its three tests are on `master` (`7e465ce7`, `d834b520`, `7960b323`) and the rule is in `docs/src/simulation/passengers.md` (Destinations), so decision 0099's documentation point is met. Open: M-0152 acceptance 3, a free drive at a timetabled stop.
