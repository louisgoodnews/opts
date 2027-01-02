---
id: OPTS-366
type: task
title: "Validate canonical traffic event vertical slice"
status: done
resolution: completed
priority: high
severity: null
milestone: M-0211
epic: null
blocked_by: []
relates_to: []
commits: [318f4a42, cf6b8ace, 5874aaf1, 23db5f32, 71cdfafd]
labels: []
created: 2027-01-02
updated: 2027-01-02
---

# OPTS-366: Validate canonical traffic event vertical slice

## Description

Coordinate M-0118 and existing event consumers. Evaluate TrafficEvent::ArrivedAtStop as the first slice; retain existing behavior and use a Bevy-independent public event contract.

Coordination: [GitHub #62](https://github.com/louisgoodnews/opts/issues/62), [platform reports PR #60](https://github.com/louisgoodnews/opts/pull/60). Milestone M-0211 assigned; all-branch ID check done 2027-01-02 (P-003 review: ADR GO WITH CHANGES, applied).

## Done when

- [x] One `ArrivedAtStop` per stop occurrence; zero dwell keeps arrival before departure across substeps
- [x] Identical inputs produce identical ordered records; `dt <= 0` produces none
- [x] Two independent readers see the same records; a lagging reader gets `Gap`; late readers start at the tail
- [x] A reset or `replace_graph` starts a new epoch; identities never repeat
- [x] No reentrant publication; a no-op transition publishes nothing
- [x] Headless producer and Bevy adapter observe the same records
- [x] Scheduled, incident (sentinel), foreign-agent and early-return behaviour unchanged
- [x] Regression test fails on the parent commit; local CI and planning checks pass
- [x] Starts only after ADR-0062 is accepted by the owner and OPTS-365 is done (GO/NO-GO: NO-GO until then)

## Resolution

Completed 2027-01-02 in `cf6b8ace` (regression test first: `318f4a42`). `opts_traffic::event_log` holds the record, the ring and its readers; `TrafficState::event_log()` is the read-only host adapter.

| Criterion | Test |
| :--- | :--- |
| One arrival per stop occurrence, zero dwell, several substeps | `records::facts::every_stop_of_the_running_order_gives_one_arrival_with_its_ordinal`, `a_zero_dwell_stop_arrives_before_it_departs` |
| Identical records, `dt <= 0` | `records::identity::equal_inputs_give_equal_records_and_the_clock_is_not_the_simulation_time`, `a_call_without_time_is_no_substep` |
| Independent readers, `Gap`, late readers, overflow | `records::a_second_reader_sees_the_same_arrival_as_the_first`, `a_reader_behind_the_ring_is_told_and_a_late_one_starts_at_the_tail`, `event_log::tests` |
| Epochs, clones, identities never repeat | `records::identity::a_reset_or_a_new_graph_or_a_clone_never_repeats_an_identity`, `traffic::motion::tests::a_new_session_keeps_the_world_and_the_readers_place` |
| No reentrant publication, no-op publishes nothing | `compile_fail` doc test of `event_log`, `records::facts::nothing_is_published_without_an_arrival` |
| Headless producer and Bevy adapter | `traffic::motion::tests::a_bevy_system_reads_the_records_of_a_headless_run` |
| Scheduled, incident, foreign agents, early return | `traffic::motion::tests::an_arrival_at_an_incident_is_published_with_its_sentinel_station`, `records::facts::a_stuck_vehicle_ends_its_substep_without_losing_the_arrival`, `a_vehicle_outside_the_traffic_publishes_nothing`; the existing tests of these consumers and the golden hash of `determinism_baseline.rs` pass unchanged |
| Fails on the parent | On `5341561d`: `assertion left == right failed: the first reader took the arrival away, left: [], right: [7]`. The log's API does not exist there, so the test read through `drain_events`; `cf6b8ace` changed its readers, not its scenario or assertions |

Checks on 2027-01-02: `cargo test -p opts-traffic` 128 passed; clippy with `-D warnings`, format and structure audit pass; `local_ci.py --fast --strict` and `--changed --strict` (on `d1e2d272`) passed with 0 failed and 0 skipped modules.

Not covered: no game system reads the log yet; its first consumer comes with its own ticket. Commands are outside this slice, so a rejected command has no test (ADR-0062, point 7). The last-stop retirement keeps the known defect that ADR-0062 lists.

## Proposed implementation contract (2027-01-02)

Based on OPTS-365 evidence at master `badde6d11a747cca9d47f901e21775a40adca080`. M-0118 is research/design only; do not assign implementation to it. Coordinate M-0102/M-0098/M-0115 and obtain implementation milestone before Ready. Existing event-system.md is an unapproved proposal: retain fan-out and diagnostics, reconcile frame-based Bevy ownership with headless tick-based contract through reviewed design/ADR if boundary changes.

### Scope

Reuse TrafficWorld arrival detection and existing TrafficEvent. Introduce the smallest typed immutable arrival record and single-owner publication/fan-out boundary; preserve scheduled traffic and incident consumers and their batch timing. Capture substep provenance at emission or completed substep, never reconstruct from presentation or time-of-day. Specify stable identity scope and deterministic ordering for identical input/substep streams; do not claim render-cadence independence before scheduler migration. No new crate without boundary approval. No full scheduler, persistence, Anima syntax, OMSI trigger migration or global identity overhaul in this slice.

### Additional acceptance criteria (proposed)

- [x] Synthetic fixture proves one arrival per stop occurrence and arrival before departure at zero dwell, including multiple substeps.
- [x] Identical initial state and inputs/substep sequence produce identical ordered records; distinguish local substep order from future global tick.
- [x] Two independent readers receive the same immutable record; neither drains the other's view. Explicit bounded retention/overflow behavior; no silent loss.
- [x] Existing scheduled and incident consumers retain behavior, including sentinel destinations and foreign agents; early return preserves buffered events.
- [x] Headless test uses same producer/record contract as Bevy adapter; no graphics dependency in public contract.
- [x] Rejected or uncommitted changes do not publish success facts; if command handling is outside slice, test relevant arrival transition and document deferred command test rather than claim coverage.
- [x] Regression test fails on parent for newly introduced behavior, passes on implementation; local CI and planning checks pass.

Keep blocked until OPTS-365 review, milestone intake and ID uniqueness checks. No implementation or test execution in this documentation change.

## Owner confirmation 2027-01-02

The owner confirmed the session-start behaviour of `configure_traffic` (same world reset, new session id and epoch, readers keep their place). Recorded as an addendum to [ADR-0062](../../../src/adr/0062-canonical-simulation-event-contract.md).

## Follow-up 2027-01-02: readers detect epoch changes

The owner confirmed the reset under four conditions. Three held already: the world id stays, the session id changes only when a drive starts, and a reset starts a new epoch. The fourth did not: a reader got the records of a new epoch without a signal.

| Change | Commit | Test |
| :--- | :--- | :--- |
| Regression test, fails on the code of `eb388fef`: `left: "Ok([2])"`, `right: "Err(EpochChanged { from: 0, to: 1 })"` | `5874aaf1` | `event_log::tests::epochs::a_reader_is_told_that_the_world_was_reset_before_it_gets_the_new_records` |
| `EventReader` holds its epoch; `read` returns `ReadError::EpochChanged { from, to }` between the records of two epochs, after a `Gap` | `23db5f32` | `event_log::tests::epochs` (8 tests) |
| Binding lifecycle section in [ADR-0062](../../../src/adr/0062-canonical-simulation-event-contract.md); command rejection recorded there as a later requirement | `23db5f32` | none (document) |
| Last-stop retirement: removed 8 s after the arrival at the last stop, not at an earlier stop; the same before and after the change | `71cdfafd` | `traffic::motion::tests::retire` (3 tests) |

Checks: `cargo test -p opts-traffic` and `-p opts-world-load`, clippy with `-D warnings`, format and structure audit pass; `local_ci.py --changed --strict` passed on `f42ca1ad` with 0 failed and 0 skipped modules.
