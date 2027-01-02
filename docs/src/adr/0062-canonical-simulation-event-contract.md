# ADR-0062: Canonical Simulation Event Contract

| Metadata | Value |
| :--- | :--- |
| **ADR ID** | 0062 |
| **Status** | 🟡 Proposed |
| **Date** | 2027-01-02 |
| **Deciders** | Owner (pending); independent adversarial review P-003 (pending) |
| **Supersedes** | None |
| **Superseded by** | None |

---

## 📌 Context

Native traffic already produces typed facts (`TrafficEvent`: arrival, departure, missed stop). The host drains them with a destructive `mem::take` once per batch, and two consumers (scheduled traffic and the incident queue) read them in that batch. Each substep of a batch is advanced in order, but no record carries its substep provenance, and no second reader can observe the facts without taking them away.

The design of [M-0118](../roadmap/phase-11/M-0118.md) proposes a per-world log ordered by Bevy frame. The platform vision requires that a headless run and a presentation layer observe the same facts, that several consumers read independently, and that no consumer depend on wall-clock time or on presentation state.

Evidence: `crates/opts-traffic/src/agent/{events,stops,step}.rs`, `crates/opts-traffic/src/agent/world/clock.rs`, `crates/opts-world-load/src/traffic/motion.rs` (batch drain and substeps), `crates/opts-world-load/src/traffic/response/events.rs`, `crates/opts-bevy/src/hot_reload/events/messages.rs`. The review is recorded in [OPTS-365](../../planning/issues/tasks/OPTS-365-platform-architecture-reconciliation.md).

The decision is needed now because OPTS-366 (first slice) and the Anima and replay work depend on which identity and ordering the facts carry.

## 🎯 Decision

1. **Domain systems own authoritative state.** A fact is published only after a completed transition. A rejected or no-op transition publishes nothing.
2. **One publication owner.** A single owner records facts in order and fans out immutable copies to readers. A reader cannot remove records for another reader.
3. **Typed envelope.** Each record carries its typed payload, a schema identity and version, the session and world scope, the source identity and its ordering provenance.
4. **Ordering scope of the first slice.** Ordering is a session-local sequence over completed substeps. It is not a global tick, and it is not a persistent identity. Identical initial state and identical substep inputs give identical ordered records. Render cadence does not change the substep inputs, but the claim of frame-rate independence waits for the scheduler migration.
5. **Retention.** Each reader has explicit bounded retention. Overflow is reported as a gap or an error. Authoritative facts are never dropped silently.
6. **Delivery is read-only in the first slice.** A handler cannot publish or mutate authoritative state during delivery. Commands are requests that enter an explicit phase and are not success facts.
7. **Compatibility.** The existing scheduled-traffic and incident consumers keep their timing and behaviour. Internal presentation channels may remain.
8. **Placement.** The contract lives in existing pure crates. No new crate is authorized by this record. The Bevy adapter is downstream and has no graphics dependency in the public contract. Placement is re-checked against [ADR-0005](0005-crate-architecture.md) before code lands.

## 🧭 Alternatives considered

- **Bevy-only event log.** Rejected: it couples the public contract to the frame loop and breaks headless runs.
- **Universal event sourcing.** Rejected: the continuous state (positions, physics) does not fit a log of discrete facts, and replay is a separate contract ([OPTS-368](../../planning/issues/tasks/OPTS-368-hybrid-replay-contract.md)).
- **Independent buses per domain.** Rejected: it creates competing public contracts for the same kind of fact.

## ⚠️ Consequences

- The first slice is session-local. It is not replay-safe; durable offsets wait for [OPTS-368](../../planning/issues/tasks/OPTS-368-hybrid-replay-contract.md).
- Anima event waits are not part of this record. They wait for [OPTS-367](../../planning/issues/tasks/OPTS-367-anima-event-await.md) and must respect the existing Anima semantics of [ADR-0061](0061-anima-language.md) (no await keyword, atomic turns, next-tick delivery).
- A later scheduler migration must define a monotonic phase and tick for each domain before any global order is claimed.
- Tests required before acceptance: one arrival per stop occurrence, arrival before departure at zero dwell across substeps, identical ordered records for identical inputs, two independent readers, a lagging reader at the retention boundary, no reentrant publication, and a regression test that fails on the parent commit.

## 🔓 Open points for the owner

- Accept or amend the ordering scope in point 4.
- Confirm that no new crate is needed for the first slice.
- Confirm the retention size and the overflow policy in point 5.

## 📎 Related

- [M-0211](../roadmap/phase-11/M-0211.md): implementation milestone (proposed).
- [M-0118](../roadmap/phase-11/M-0118.md), [M-0102](../roadmap/phase-4/M-0102.md), [M-0098](../roadmap/phase-4/M-0098.md), [M-0115](../roadmap/phase-11/M-0115.md): consumers and design input.
- Decisions [0070](../../decisions/0070-determinism-rules.md) and [0071](../../decisions/0071-replay-format.md): determinism and replay format; not changed here.
