---
id: OPTS-027
type: task
title: "M-0124 marked complete with an open item"
status: done
resolution: completed
priority: low
severity: minor
milestone: M-0124
epic: null
blocked_by: []
relates_to: []
commits: [73d3b82a, b82387a8, 93421ed0]
labels: []
created: 2026-11-22
updated: 2027-01-02
---

# OPTS-027: M-0124 marked complete with an open item

| Field | Value |
| :--- | :--- |
| **Issue** | OPTS-027 (local register: [issues-2026-11-18](../../../audit/issues-2026-11-18.md)) |
| **Severity** | minor (records) |
| **Milestone** | [M-0124](../../../src/roadmap/phase-12/M-0124.md) Passenger Load Physics |
| **Status** | done: M-0124 closed after a green run (`93421ed0`); M-0101 stays its own open item. |

## Problem

M-0124 was closed on 2026-11-16. Its dynamic-mass item (acceleration, braking, steering effort and ride height from the passenger count) was not evidenced for its acceptance criteria, and it was reopened on 2026-11-18. M-0101's criteria 2 and 3 have no evidence either (not covered here).

## Decision (2026-11-22): reopened, with the evidence stated

The card's status and note (2026-11-22), the phase README row, the board line and the ROADMAP entry now say the same thing: the item is open, and the acceleration and braking margins are not evidenced.

| Part of the item | State | Evidence |
| :--- | :--- | :--- |
| Ride height from the passengers' weight | tested | `passenger_mass.rs`: the head body sinks by weight over the spring rate, within 15 % |
| Steering effort | tested | `steer_axle_load.rs`: the steered-axle share rises with the count |
| Acceleration | direction only | `passenger_mass.rs`: a full bus reaches under 0.92 of the empty speed after 6 s; no 10 s distance, no margin from the mass ratio (criterion 2) |
| Braking | direction only | `passenger_mass.rs`: a full bus stops further than an empty one from 50 km/h; no margin, no mass-ratio bound (criterion 3) |

Closure needs the two missing checks with their documented margins, green on master. Criterion 4's rear-axle clause stays with [M-0073](../../../src/roadmap/phase-10/M-0073.md), as recorded on 2026-11-16. The tests were not run on 2026-11-22; the claims above come from reading them.

## Done when

- M-0124's acceleration and braking checks (criteria 2 and 3) run green on master with their margins, and the card, README, board and ROADMAP say closed in the same commit.
- M-0101's criteria 2 and 3 are evidenced or reopened (separate work).

## M-0124 acceleration and braking (2026-11-23, `agent/m0124-mass`)

`opts-sim/tests/passenger_mass_acceleration.rs` and `passenger_mass_braking.rs` (5 tests, green): the first step from rest against the expected a0 from the mass, drivetrain and rolling resistance (within 1 %); 10 s distance against a reference integrator (within 1 %; loaded 65.61 m against empty 89.44 m); the steady decel after the brake has built up, per axle, against the expected value (within 2 %); the 50 km/h stop (loaded 17.08 m, empty 13.77 m; ratio 1.24, within the mass ratio 1.55); the setting-off bus equal to the curb bus. Removal check (passenger term dropped from the longitudinal mass): 4 of 5 new tests fail. The criteria 2 and 3 margins (minimum extra distance, tolerance) are still an owner decision, so the item stays reopened; see the card's note of 2026-11-23.

## M-0101 half (2026-11-22, `agent/records-2`)

The M-0101 card was read against the tests by their names and bodies; the tests were not run. The card now carries the full check ("Evidence check (OPTS-027, 2026-11-22)"). Result:

- Evidenced: door-gated boarding, `PAX_*_Req` in the sim and the scripts, alighting at stops, `[busstop]` stops, places beyond a cut and behind the joint, the `.otp` parser, the ticket callbacks, the free-drive boarding (M-0152).
- Not evidenced: acceptance 2 (the HH109 change; `GivenTicket` has no test), acceptance 3 (`GetHumanCountOn*` is tested from fixture counts, not from placed passengers), the hips on the `[passpos]` point, places weighted by walking distance, `humans_count` by name, and "no passenger inside a closed door" as a state.

M-0101 criteria 2 and 3 are therefore not evidenced, so this issue stays in progress. The M-0101 status and board line say so. The M-0124 card, its README row, its ROADMAP entry and the board line were compared and agree (reopened; ride height and steering tested; acceleration and braking margins not evidenced). Two stale sentences on the M-0124 card were corrected: M-0101 "not started" and steering "not built" (both contradicted the card's own status).

Still open for closure: the M-0124 acceleration check (10 s distance, margin from the mass ratio) and braking check (margin, mass-ratio bound), and M-0101 acceptance 2 and 3 tests.

## Research (2026-12-24)

See the [research note](../../../dev/research/iss027-2026-12-24.md). Master has the owner thresholds for criteria 2 and 3 and the card records them; the board line and this file still show the older open state, and the tests were not run here.

## Decision brief (2026-12-31)

### Q1. Close the M-0124 acceleration and braking items now, or keep them reopened until M-0101 is evidenced?

The ticket contradicts itself on whether the margins are still open. Line 52 says "The criteria 2 and 3 margins ... are still an owner decision". Line 67 says master "has the owner thresholds for criteria 2 and 3". The board line still shows the older state (line 67).

Options:
- (a) Close M-0124 criteria 2 and 3 on the recorded thresholds, after a green run on master. Benefit: the card, board and ROADMAP agree. Cost: one test run, and the owner confirms the thresholds in the tests. Risk: if the thresholds were never approved, a closure rests on an unconfirmed margin.
- (b) Keep M-0124 reopened until M-0101 criteria 2 and 3 are also evidenced. Benefit: one closure. Cost: M-0124 stays open for work that is not its own. Risk: the board keeps showing a closed-looking item as open.
- (c) Split: close M-0124 on (a), and keep M-0101 open as its own item. Benefit: each card says one thing. Cost: two edits to the cards. Risk: low.

Recommendation: (c). The M-0124 tests exist: `crates/opts-sim/tests/passenger_mass_acceleration.rs`, `crates/opts-sim/tests/passenger_mass_braking.rs`. The ticket itself records them as green on master (line 26). I did not run them (no cargo in this brief), and I did not verify the threshold values in the test bodies (unverified).

If the owner defers: M-0124 stays reopened, and the board and ticket disagree until the next status sync.

Owner provides: confirmation that the thresholds in the two test files are the approved margins, and a go-ahead for one test run on master under the build lock.

### Q2. Who runs the green run, and when?

Options: (a) an agent run under the build lock (benefit: fast; cost: build time on a shared machine); (b) the owner runs it on their machine. Recommendation: (a) when Q1 is answered, as CLAUDE.md §4 requires one build at a time.

Owner provides: a slot for the build, or a decision to accept the run on the agent's machine.

### Evidence read
- `docs/planning/issues/tasks/OPTS-027-m0124-evidence.md` lines 26, 43, 52, 63, 67.
- `docs/src/roadmap/phase-12/M-0124.md` exists. Its content was not compared in this brief (unverified).
- `crates/opts-sim/tests/passenger_mass*.rs` (five files) exist.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: Split: M-0124 closes on its recorded thresholds after a green run; M-0101 stays its own open item; see [0098](../../../decisions/0098-owner-decisions-2027-01-02-crates-gates-and-process.md).
- **Q2.** Decision 2027-01-02: An agent runs the tests, under the build lock; see [0098](../../../decisions/0098-owner-decisions-2027-01-02-crates-gates-and-process.md).

## Close-out (2027-01-02, swarm b01)

- [x] M-0124 criteria 2 and 3 run green on `master` with their margins: `cargo test -p opts-sim` at `f061d33e`, `passenger_mass_acceleration` 2/2, `passenger_mass_braking` 1/1, `passenger_mass_braking_pins` 3/3 (all test binaries of the crate passed). Card, phase page, board and ROADMAP say closed in one commit, `93421ed0` (decision [0098](../../../decisions/0098-owner-decisions-2027-01-02-crates-gates-and-process.md)).
- [x] M-0101 criteria 2 and 3 are evidenced or reopened: they have no test, and the M-0101 card is not complete and records them as open.
