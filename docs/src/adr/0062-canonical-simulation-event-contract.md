# ADR-0062: Canonical Simulation Event Contract

| Metadata | Value |
| :--- | :--- |
| **ADR ID** | 0062 |
| **Status** | ✅ Accepted 2027-01-02 by the owner, with the conditions below (P-003 review: GO WITH CHANGES, applied) |
| **Date** | 2027-01-02 |
| **Deciders** | Owner |
| **Supersedes** | None |
| **Superseded by** | None |

---

## 📌 Context

Native traffic already produces typed facts (`TrafficEvent`: `ArrivedAtStop`, `DepartedFromStop`, `MissedStop`, `ReachedDeadEnd`, `LaneChanged`, `Stuck`). The host drains them with a destructive `mem::take` (`crates/opts-traffic/src/agent/access.rs`) once per batch (`crates/opts-world-load/src/traffic/motion.rs`), and two consumers (scheduled traffic and the incident queue) read them in that batch. Substeps are advanced in order, but no record carries its substep provenance, and no second reader can observe the facts without taking them away.

The existing design page [event-system.md](../architecture/event-system.md) is unapproved. It proposes a per-world log owned by `opts-bevy`, ordered by `(frame, seq)`. The platform vision requires that a headless run and a presentation layer observe the same facts, that several consumers read independently, and that no consumer depend on wall-clock time or on presentation state.

Evidence: `crates/opts-traffic/src/agent/{events,stops,step}.rs`, `crates/opts-traffic/src/agent/world/clock.rs`, `crates/opts-world-load/src/traffic/motion.rs`, `crates/opts-world-load/src/traffic/response/events.rs`, `crates/opts-bevy/src/hot_reload/events/messages.rs`. The intake record is [OPTS-365](../../planning/issues/tasks/OPTS-365-platform-architecture-reconciliation.md).

## 🎯 Decision

1. **Domain systems own authoritative state.** A fact is published only after a completed transition. A rejected or no-op transition publishes nothing. An agent that is already standing at a stop emits no second arrival.
2. **One publication owner, one log.** The traffic world owns one append-only log of records. Each reader holds its own cursor. A reader never removes records for another reader. The log is read-only to readers.
3. **Bounded retention (proposal, owner to confirm).** The log has a fixed capacity of N records per world. Proposed N = 1024, because one traffic batch produces a few dozen arrivals at most, so a reader that polls every batch never falls behind. When a reader falls behind, it receives `Gap { first_missing, next_available }` and continues from `next_available`. Late readers start at the tail. Records are freed when the ring wraps. Authoritative facts are never dropped silently: a gap is always reported.
4. **Typed envelope and identity.** Each record carries:
   - `event_type`: the typed kind of fact (first slice: `traffic.arrived_at_stop`);
   - `schema_version`: version of the payload schema, set by the producer;
   - `sim_time`: simulation-time reference in seconds, the sum of the applied substep `dt` since the epoch started. It is never wall-clock or civil time;
   - `session_id: u64`: assigned by the host when a session's traffic is configured;
   - `world_id: u64`: assigned by the host when a `TrafficWorld` is created; a clone of a world receives a new `world_id`;
   - `epoch: u32`: incremented by every reset, `configure_traffic` and `replace_graph`, so a reset world never repeats an identity;
   - `seq: u64`: sequence of completed substeps within one `(world_id, epoch)`;
   - `source`: the `AgentId` and, for arrivals, the stop ordinal of that agent (its n-th stop in its route), which gives an occurrence identity.
   Records from one `(session_id, world_id, epoch)` have a total order by `seq`. No global tick is claimed.
5. **Substep semantics.** A call with `dt <= 0` consumes no substep and emits no records. The `Stuck` path counts as a completed substep and keeps its events. Arrival and departure within one substep keep their order.
6. **Ordering and determinism scope.** Identical initial state and identical substep inputs produce identical records. The existing traffic step runs in `Update` with a frame delta capped at 0.2 s and split into steps of at most 0.1 s (`motion.rs`). That deviates from the fixed-step rule of [determinism-replays.md](../architecture/determinism-replays.md) section 1 and is recorded here as an existing deviation. Decision [0070](../../decisions/0070-determinism-rules.md) applies with its build and machine qualifier (section 7): records are reproducible on the same build and machine. The `determinism_baseline.rs` golden values must stay unchanged. If the new cursor and sequence state enters a save, it belongs in a keyframe as [0071](../../decisions/0071-replay-format.md) requires; otherwise it is derived from the log and is not saved.
7. **Delivery is read-only.** A handler cannot publish or mutate authoritative state during delivery. Commands are requests that enter an explicit phase and are not success facts. Commands are out of scope for the first slice.
8. **First slice scope.** Exactly one fact is published: `ArrivedAtStop`. The other five `TrafficEvent` variants keep their current drain and consumers. The existing consumers (scheduled traffic, incident queue, stuck warning, last-stop retirement) keep their timing and behaviour.
9. **Placement (traffic-local for this slice).** The record type and the log live in `opts-traffic`, which is L2, Bevy-free, and already a dependency of the host adapter (`opts-world-load`, `opts-bevy`). `opts-sim` does not depend on `opts-traffic`, so the slice cannot use it. A second domain that needs the same contract triggers a new boundary ADR (widen `opts-types`, or add a crate). No crate is added by this record. The Bevy adapter is downstream; the public contract has no graphics dependency. [ADR-0005](0005-crate-architecture.md) rules are re-checked before code lands.
10. **Relation to the existing design.** This record supersedes the log-ownership and ordering points of `event-system.md` for the traffic slice only: the log is owned by the pure crate, not `opts-bevy`, and ordering is the session sequence, not `(frame, seq)`. It keeps the per-world fan-out and the diagnostics of that page. Migration steps 1 to 4 of that page are re-checked in the follow-up ADR.

## 📋 Owner conditions (2027-01-02)

1. Capacity N = 1024 is the initial default and is configurable. The log exposes utilisation and overflow diagnostics. No event is lost silently. The ring buffer is not the persistent event history.
2. Placement in `opts-traffic` applies to the first implementation slice only. Long-term platform infrastructure must not depend on the traffic domain. When a second domain integrates, the placement is re-checked by a new ADR.
3. Identity fields `session_id`, `world_id`, `epoch`, `seq` and `source` are accepted. The event type, schema version and simulation-time reference are mandatory parts of the event contract.

## 📝 Addendum 2027-01-02: session start resets the world

Confirmed by the owner. `configure_traffic` resets the same traffic world instead of replacing it. The world id is kept, the session id increases by one, a new epoch starts, and readers keep their position and are told of the new epoch ([lifecycle](#-lifecycle-binding-owner-conditions-of-2027-01-02)). Session ids are unique within one process. World ids of 2^63 and above are reserved for clones and for worlds made with `TrafficWorld::new`. A clone gets an empty log at epoch 0, and a reader used on another world's log is refused (`ReadError::OtherWorld`).

## 🔄 Lifecycle (binding, owner conditions of 2027-01-02)

| Item | Starts | Changes | Stays the same |
| :--- | :--- | :--- | :--- |
| **World id** | Assigned when a `TrafficWorld` is constructed: by the host (`EventLogConfig::new`, below 2^63) or by the crate (`TrafficWorld::new`, 2^63 and above) | Never for a living world. A clone is another world and gets a new id from the reserved range | Across `configure_traffic`, `reset` and `replace_graph` |
| **Session id** | 0 before the first session | Plus one at each entry into `AppState::InGame`, through `configure_traffic`. The host has one traffic state, so the id is unique within the process | While a drive is paused and when `replace_graph` swaps the graph |
| **Epoch** | 0 | Plus one at each reset of the authoritative state (`configure_traffic`, `TrafficWorld::reset`) and at each `replace_graph` | Otherwise |
| **`seq`, `sim_time`** | `seq` 1 in the first completed substep of an epoch; `sim_time` is the sum of `dt` since the epoch started | With each completed substep | Not comparable between epochs |
| **Records** | At publication | Never; a new epoch does not delete them | Readable across epochs until the ring overwrites them |
| **Readers** | At the tail, in the log's current epoch: a reset before the reader existed is not reported to it | A read moves the position; `EpochChanged` moves the epoch | The position counts every record of the log and goes on across epochs |

`EventLog::read` answers in this order:

1. `OtherWorld` when the reader belongs to another world's log. The reader does not move.
2. `Gap` when the ring overwrote unread records. The reader moves to the oldest record that is left and keeps its epoch.
3. The unread records of the reader's epoch, oldest first. One read never returns records of two epochs.
4. `EpochChanged { from, to }` when no record of the reader's epoch is left and the log has a later epoch. The reader moves to epoch `to`; its position does not change, so no record is skipped.

`to` is the epoch of the next unread record, or the log's current epoch when there is none. Several resets without a record in between are therefore one `EpochChanged`. An epoch in between that has unread records is reported and read on its own.

On `EpochChanged` a reader must:

- drop no record: everything of the old epoch has been returned (or reported as a `Gap`), and the next read goes on with epoch `to`;
- treat `seq` and `sim_time` as relative to the new epoch, and not compare them with values of the old one;
- forget what it derived from the old epoch's live state. After a reset, agent ids start again, so an `AgentId` is only valid together with the epoch.

A reader that needs every pending record reads until it gets an empty result: a successful read that is not empty can be followed by `EpochChanged`.

## 🧭 Alternatives considered

- **Bevy-only event log.** Rejected: it couples the public contract to the frame loop and breaks headless runs.
- **Universal event sourcing.** Rejected: continuous state (positions, physics) does not fit a log of discrete facts. Hybrid replay is a separate contract ([OPTS-368](../../planning/issues/tasks/OPTS-368-hybrid-replay-contract.md)). [OPTS_EVENT_SYSTEM_ARCHITECTURE](../../planning/OPTS_EVENT_SYSTEM_ARCHITECTURE.md) names a vehicle door transition as its first slice; arrival comes first here because it is already a typed fact with consumers.
- **Independent buses per domain.** Rejected: it creates competing public contracts for the same kind of fact.

## ⚠️ Consequences

- The first slice is session-local and is not replay-safe; durable offsets wait for [OPTS-368](../../planning/issues/tasks/OPTS-368-hybrid-replay-contract.md).
- Anima event waits are not part of this record. They wait for [OPTS-367](../../planning/issues/tasks/OPTS-367-anima-event-await.md), after [OPTS-255](../../planning/issues/tasks/OPTS-255-anima-specification-part-1-types-and-objects.md) and [OPTS-258](../../planning/issues/tasks/OPTS-258-anima-specification-part-4-time-and-rules.md), and must respect [Anima part 4](../anima/04-time-and-rules.md) (no await keyword, atomic turns, next-tick event delivery) and [ADR-0061](0061-anima-language.md).
- Rollback: the log is additive in `opts-traffic`. If `drain_events` keeps its signature and the existing consumers stay on it, the slice reverts cleanly.
- Known existing defect, not fixed here: the retirement check `stops.len() == 1` reads live state after the batch and can misjudge an arrival and departure in one batch (`motion.rs`). Scheduled road dwell is at least 15 s, so it does not trigger today. It is tracked separately.
- Command rejection is a later requirement and not part of OPTS-366. Commands are outside the first slice (point 7); the ticket that adds them must specify that a rejected command publishes no success fact, and test it.
- A later scheduler migration must define a monotonic phase and tick per domain before any global order is claimed.

## ✅ Tests required before OPTS-366 is done

Order: P-003 review (done, GO WITH CHANGES) → owner accepts this ADR → OPTS-365 done → OPTS-366 ready → code and tests. The tests below are the acceptance list of OPTS-366; the ticket carries the same list.

- One `ArrivedAtStop` per stop occurrence; zero dwell keeps arrival before departure across substeps.
- Identical inputs produce identical ordered records; `dt <= 0` produces none.
- Two independent readers see the same records; a lagging reader at the capacity boundary gets `Gap`; late readers start at the tail.
- A reset or `replace_graph` starts a new epoch; two worlds, or one world before and after a reset, never produce equal identities.
- No reentrant publication; a no-op transition publishes nothing.
- Headless producer and Bevy adapter observe the same records.
- Scheduled, incident (sentinel destination), foreign-agent and early-return behaviour unchanged.
- The regression test fails on the parent commit.

## 🔓 Open points

- None for the owner. Follow-up: the Services and Modules contract inventory is tracked in OPTS-369.

## 📎 Related

- [M-0211](../roadmap/phase-11/M-0211.md): implementation milestone (proposed).
- [event-system.md](../architecture/event-system.md): existing unapproved design, partly superseded (point 10).
- [M-0118](../roadmap/phase-11/M-0118.md), [M-0102](../roadmap/phase-4/M-0102.md), [M-0098](../roadmap/phase-4/M-0098.md), [M-0115](../roadmap/phase-11/M-0115.md): consumers and design input.
- Decisions [0070](../../decisions/0070-determinism-rules.md) and [0071](../../decisions/0071-replay-format.md): determinism and replay format; not changed here.
