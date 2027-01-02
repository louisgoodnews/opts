# OPTS event system architecture proposal

Status: discussion draft, 2027-01-02. Owner-confirmed requirement: developers can await and react to events; louisgoodnews/Dispatcher is the reference. The reference README was inspected; implementation source was not verified. No accepted ADR or implementation yet.

## Reference

https://github.com/louisgoodnews/Dispatcher — Python Dispatcher documents immutable event metadata, namespace subscriptions with persistence toggle, builders/factories and dispatch notifications with results/errors. Await semantics are an OPTS requirement, not a verified Dispatcher feature. Adapt concepts to Rust and Anima rather than copying Python or assuming license compatibility.

## Proposed contracts

Typed, namespaced, versioned events with immutable payload, simulation tick, source and correlation identifiers. Support persistent subscriptions, one-shot waits, filters, cancellation, simulation-time timeout and explicit lifecycle ownership. Distinguish facts (events), requests to mutate state (commands), queries and delivery diagnostics. Event handler results must not implicitly mutate authoritative state. Anima should suspend and resume script continuations without blocking the simulation thread; define save/load behavior for pending waits. Example conceptual syntax: await event("opts.vehicle.door.opened", vehicle_id); syntax is not accepted Anima grammar.

## Delivery and safety

Propose deterministic delivery at explicit simulation phases, stable ordering, bounded queues and handler budgets, no uncontrolled recursive dispatch, documented error isolation and subscription cleanup on unload. Define atomic registration versus emission, whether past events can satisfy waits, and cancellation races. Use simulation time rather than wall time for authoritative waits. External inputs enter through authorized commands; host owns authoritative multiplayer events. Expose read-only subscriptions and scoped permissions to mods and Connect. Distinguish durable domain events from transient UI/render notifications and high-frequency state sampling. Avoid routing every physics update through a global bus.

## Integration and validation

Inventory existing Rust/Bevy messages, simulation events, Anima/VBL host interfaces, replay and event/disruption concepts before choosing crate placement or adapters. Prefer reuse over a competing event bus. First vertical slice: vehicle door state transition emits a typed event, an Anima continuation waits for the matching vehicle, resumes once and requests a permitted action. Test ordering, multiple subscribers, cancellation, timeout, errors, unload, queue limits, save/restore and headless replay. Benchmark overhead. No code or CI validation is claimed.

## Owner-confirmed single source of truth

All native systems expose relevant authoritative state transitions through one documented public event contract. No competing public event buses or bypasses for relevant changes. Commands request changes; owning systems validate and commit them; confirmed events describe committed facts. State and publication must remain consistent through failure and recovery. Anima, mods, Bevy adapters, Analytics and Connect consume the same authoritative facts. Internal parallel queues and transient presentation notifications may exist without becoming competing authorities.

## Owner-confirmed decision: hybrid event sourcing

Use durable event sourcing for discrete domain transitions and authoritative component state with checkpoints for continuous numerical simulation. Each state field has exactly one canonical authority; projections and caches are derived. All relevant transitions use the shared public event contract. The event store is canonical for event-sourced aggregates; numerical state is canonical for continuous components. Define explicit coupling, tick/phase ordering, atomic commit/publication and consistent checkpoint boundaries including event offsets, pending waits, random streams and content versions. Replay must restore both models consistently; do not claim event history alone reconstructs continuous state. Support branching from consistent checkpoints, schema migration and bounded retention with explicit replay guarantees. Avoid logging every numerical update as a durable event. Evaluate existing architecture, storage formats, concurrency and performance before an accepted ADR. Validate cross-model transitions, crash recovery, rejected commands, replay, branching and headless execution. No implementation or CI validation is claimed.
