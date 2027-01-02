---
id: OPTS-365
type: task
title: "Reconcile platform architecture contracts with existing decisions"
status: done
resolution: completed
priority: critical
severity: null
milestone: M-0211
epic: null
blocked_by: []
relates_to: [OPTS-191]
commits: [62818b04, f53909e2, 236776eb]
labels: []
created: 2027-01-02
updated: 2027-01-02
---

# OPTS-365: Reconcile platform architecture contracts with existing decisions

## Description

Inventory all eleven contracts against a pinned master commit, current ADRs, source ownership, dependencies and tests. Reconcile M-0118, ADR-0005 and later boundary decisions, 0070/0071/0096 and existing OPTS tasks. Do not introduce new crates or change code.

Coordination: [GitHub #61](https://github.com/louisgoodnews/opts/issues/61), [platform reports PR #60](https://github.com/louisgoodnews/opts/pull/60). Milestone assignment and all-branch ID collision check pending before Ready.

## Done when

- [ ] Evidence matrix covers the eleven contracts and distinguishes verified code from design; Services and Modules rows are moved to a follow-up ticket (to be opened) and this criterion is narrowed to the rows with evidence
- [ ] Existing task overlaps and milestone assignments are resolved; proposed ADR changes are reviewed

## Resolution

Completed 2027-01-02. Evidence for the Events, Types, Scheduler, Entities, Spatial, Networks, Resources and Rules rows was checked against master. The Services and Modules rows moved to [OPTS-369](OPTS-369-platform-services-and-modules-inventory.md), as agreed in the P-003 review. ID and milestone checks passed; ADR-0062 was accepted by the owner with conditions.

## Evidence pass 2027-01-02

Master ref reported by tree endpoint: `8b971408931ba3d82f96701e1a5d0e184ce72e9a` (reports PR #60 merged). Inspected existing ticket bodies:

- OPTS-191 is done for the accepted replay format decision only; implementation belongs to M-0184. OPTS-368 must coordinate that milestone, not reopen the completed decision task.
- OPTS-217 is completed research under M-0202; reuse its runtime integration research.
- OPTS-255 and OPTS-258 are blocked specification tasks under M-0208, with deferred grammar/error-code review findings under decision 0097. Existing Anima types, events, sequences, rules and connections must be reconciled before public event await syntax or host bindings are changed. OPTS-367 must not bypass these blockers.
- OPTS-269 is backlog under M-0210; modular parts already carry Anima types, and decision 0097 chooses joint/part names for addressing. Reuse this contract for technical components.
- OPTS-285 is in progress under M-0063; decision 0099 specifies time scale 0–60 with a stability test. Scheduler work must preserve the existing control interface and not duplicate the settings task.

Candidate milestone alignment: OPTS-366 with M-0118 subject to research/implementation boundary review; OPTS-367 with M-0208; OPTS-368 with M-0184. Not yet assigned in frontmatter pending full intake review. No source changes, tests or complete inventory claimed. Ticket remains backlog pending PR #65 planning generation, all-branch ID verification and CI.

## Anima event contract review (2027-01-02)

Master tree endpoint ref `0340e24d62262406f695afaf2c5dada10fea0e61`; PR #65 verified merged. Evidence: [ADR-0061](../../../src/adr/0061-anima-language.md), [Anima part 4](../../../src/anima/04-time-and-rules.md), `crates/opts-script-lang/src/vm/runtime.rs`, `check/host.rs`, `vm/compile/host.rs`.

- Anima deliberately has no await keyword. Sequences, wait, wait until, Async.request and within are the existing language constructs. Do not introduce await syntax from the platform discussion examples. Direct event waiting needs a reviewed specification compatible with these constructs; condition polling is not necessarily equivalent to observing an event occurrence.
- Part 4 sections 4.1–4.5 specify atomic turns, simulation-time waits, deterministic sequence order, cancellation, save continuation, typed emit/on, next-tick delivery, and rollback of emitted events on faults. Ordinary reactions cannot wait (A431). Preserve these semantics; canonical event publication must occur only after a successful authoritative commit, with Anima delivery in the next tick. Questions remain distinct from facts.
- Runtime currently exposes spawn/tick, copies state before execution, commits buffered SetLit/Print commands on success, counts instructions and disables repeated faulty handlers. It does not expose a general event subscription or resumable sequence API in this file. Reuse this VM rather than introduce a second runtime (ADR-0061).
- Static checker host Item/Sig catalogue is explicitly a stand-in for OPTS-223 per-object manifest; VM compiler host supports context step/dt and object name/lit only, with vehicle/person host support deferred to OPTS-246. A public type registry should build on the existing manifest contract, not duplicate it.
- Proposed first slice: existing traffic arrival fact, immutable typed envelope, successful commit boundary, next-tick adapter, deterministic ordering test, no direct script await syntax in first slice. Follow with Anima host integration after OPTS-255/258 and host contract reconciliation. Specify event registration versus delivery races, timeout precedence, unload cleanup and checkpointed pending waits before implementing event waits.

No source changes or tests; this is a targeted evidence pass, not a complete architecture audit. Existing ticket status unchanged; generated views not edited.

## Traffic event evidence pass (2027-01-02)

Pinned master ref `badde6d11a747cca9d47f901e21775a40adca080`. Read `crates/opts-traffic/src/agent/{events,stops,step}.rs`, `agent/world/clock.rs`, `crates/opts-world-load/src/traffic/response/events.rs`, `crates/opts-game/src/passengers/system/events.rs`, `vehicle_sound/events.rs`, and `crates/opts-bevy/src/hot_reload/events/messages.rs`.

- TrafficWorld::update_stops owns arrival detection: for non-foreign agents it sets arrived_at before buffering ArrivedAtStop; subsequent iterations cannot repeat arrival for that stop. Departure and missed-stop events accompany removal from the stop queue. Zero dwell may yield arrival and departure in one update; preserve order. Station is a u32 legacy ID and clock is f64 seconds of day, not a canonical world identity or tick. Map these explicitly; do not infer identity from clock or station alone.
- IncidentQueue::on_event already consumes arrival/departure/missed-stop, using a reserved INCIDENT_STATION and removing responding entries on departure/miss. Preserve this consumer and distinguish incident destinations from ordinary stops. Do not reconstruct arrival from presentation state.
- TrafficWorld::step mutates agents and can return early after Stuck; publication must account for all successful step paths. The full call chain to update_stops and event drain, host scheduling and global ordering remain unverified. Local vector ordering is not proof of global determinism.
- Passenger presentation applies existing simulation events; AI audio drains name triggers via mem::take and is a presentation adapter candidate. Hot reload uses its own typed request/validated/failed/applied messages and sequence IDs; retain infrastructure channels outside durable simulation history. Rendering scheduling is separate.
- Proposed OPTS-366 tests: arrival exactly once per stop occurrence; arrival before departure even in same update; two agents deterministic order; incident sentinel compatibility; foreign agents do not emit this arrival; early-return event preservation; headless producer and host adapter see the same fact. Reuse existing TrafficEvent, do not introduce a second arrival detector. Add tick/sequence metadata at verified authoritative boundary, not from wall time.

No source changes or tests run. Targeted review only; scheduler and drain call sites still need inspection. Status and generated planning views unchanged.

## Scheduler and drain evidence (2027-01-02)

Same pinned master `badde6d11a747cca9d47f901e21775a40adca080`. Read `crates/opts-world-load/src/traffic/{motion,state}.rs`, `crates/opts-traffic/src/agent/world/access.rs`, `agent/step/{accel,lanes}.rs` and `opts-world-load/src/traffic_chain.rs`.

- move_traffic reads Bevy Res<Time>, caps delta at 0.2 s, synchronizes environment clock/weather, subdivides into equal steps <=0.1 s, calls TrafficWorld::step, then handle_events once for the entire batch. Exact Bevy schedule registration remains unverified. Variable substeps are not a fixed-tick guarantee.
- integrate_agents advances time and calls update_stops before strategic timeouts, stuck handling and lane transitions. drain_events uses mem::take; handle_events is a concrete single-drain fan-out to ScheduledTraffic and IncidentQueue plus logging/retirement. Preserve it as the initial adapter; do not add another destructive consumer. Per-substep provenance must be captured at the producer or each completed substep, not inferred at batch drain. Preserve existing consumer timing initially; changes require regression evidence.
- handle_events checks current agent stops.len()==1 for arrival retirement after the entire batch, not the state at emission. This is a potential temporal coupling, not a confirmed bug. Test zero dwell and multi-substep arrivals before changing it.
- move_traffic and retire_scheduled remove authoritative agents based on camera distance; TrafficState uses resident tile graph and camera-relative parked obstacles. Persistent world simulation needs explicit residency/fidelity policy distinct from visual presence. Do not remove current culling in OPTS-366; preserve current behavior and plan a separate migration.
- Candidate boundary: completed traffic substep with stable local sequence, one drain owner, immutable fan-out; retain current host batch consumers and separately specify canonical world tick mapping. No global deterministic ordering claim until scheduler registration and other domains are inspected. No new crate required by this evidence.

No tests run or Rust changes. PR #67 remains the review vehicle; status unchanged.

## Schedule registration and clock authority (2027-01-02)

Pinned master `badde6d11a747cca9d47f901e21775a40adca080`. Read `crates/opts-game/src/in_game/{frame,late,mod}.rs`, `in_game/weather/mod.rs`, `crates/opts-bevy/src/{environment,plugin}.rs`, `vehicle_sim/plugin.rs`, `scenery_runtime/clock.rs`.

- Player vehicle physics is registered in FixedUpdate; input and transform synchronization in Update, camera in PostUpdate. Road traffic, pedestrian chain and AI rail run in Update, gated by InGame. Road chain explicitly orders graph rebuild, obstacle publication, variants, schedule planning, spawning, responder dispatch, movement, chain movement, variables and AI scripts. Rail late registration orders scheduled spawn and points before movement and scripts after movement. These are local partial orders, not a unified world tick.
- EnvironmentPlugin registers tick_environment, catalogue refresh and apply_environment_changes as a chained Update EnvironmentSet. SessionEnvironment is documented as the sole date/time/weather source, advanced with Time<Virtual> times its rate, with explicit change messages and revision. Reuse this authority. SceneryClock is a session projection updated after EnvironmentSet and before SceneryRuntimeSet, with explicit standalone benchmark mode. Traffic chain has no explicit EnvironmentSet edge in the inspected registration; verify transitive dependencies before claiming a race. Weather visual systems use Time<Real> and follow EnvironmentSet.
- Proposed scheduler migration: distinguish monotonic simulation tick/elapsed time from adjustable civil date/time and real/render time; retain SessionEnvironment as civil/environment authority, derive domain clock views, explicitly order environment input, domain steps, commit, event dispatch and presentation. Fixed or multirate domain steps need stable phase/tick/substep metadata. Do not equate time-of-day with event identity. Audit pause, time scale (OPTS-285), clock jumps, midnight and headless/render equivalence before changing schedules; do not silently change existing domain rates.
- Candidate tests: identical input/tick stream under different render cadences; pause freezes authoritative steps/waits; time scale changes step count not physics dt; civil clock jumps do not rewind event sequence; environment revision visible at specified phase; preserve current traffic chain and rail dependency ordering. Existing schedule code is evidence only, not a passing test result.

No Rust changes, tests or CI run. Full transitive schedule graph and actual environment update implementation still need review. PR #67 remains draft; no planning status changes.

## Registry and module foundations (2027-01-02)

Pinned master `badde6d11a747cca9d47f901e21775a40adca080`. Read `crates/opts-model/src/{schema_registry,project_manifest}.rs`, `crates/opts-game/src/{settings_registry/registry,save/registry}.rs`, OPTS-223 ticket, and previously inspected Bevy/game plugin composition.

- Native schema REGISTRY is a static document-kind/version/key catalogue for project and tile, with declared bidirectional serialization coverage tests. It is not a general runtime type registry. ProjectManifest v1 stores name and next_free_id; do not confuse it with a module dependency manifest.
- OPTS-223/M-0202 already mandates a single host manifest generating the checker catalogue, typed handles and declared output writes; decision 0097 resolves throttle fraction and manifest-derived types. Reconcile platform public schemas with this work rather than create competing Anima catalogue. Ticket remains backlog with OPTS-222 dependency recorded; stale dependency note requires verification before changing it.
- SettingsRegistry uses BTreeMap descriptors, typed value normalization and capability checks; duplicate key keeps first with warning. SaveRegistry registers versioned capture/apply/migrate/check callbacks, restore stages/order and required flag; duplicate ID replaces previous. Both are useful specialized contracts, not interchangeable global registries. Public module/type collision policy should reject ambiguity, with explicit replacement only when authorized; preserve existing behavior until migration reviewed.
- SaveRegistry callbacks accept Bevy World and JSON; useful lifecycle precedent but not proof of headless checkpoint support or atomic capture. Required-section failures, event offsets and pending waits need reconciliation with replay work.
- Existing Bevy plugin composition and register_type calls provide compiled integration and reflection. Keep adapters; no evidence here of a general service provider resolver, dependency graph or sandboxed module lifecycle. Do not claim absence repository-wide without further inventory. Proposed module manifest should reference existing schema, host, settings and persistence contracts rather than flatten them into one untyped map. No new crate proposed yet.

No Rust changes, tests or CI run. Service provider and package lifecycle inventory remains incomplete; status unchanged.

## World foundations evidence (2027-01-02)

Pinned master `badde6d11a747cca9d47f901e21775a40adca080`. Read `crates/opts-model/src/{native_tile,pack}.rs`, `opts-types/src/grid.rs`, `opts-traffic-lanes/src/graph.rs`, `opts-spatial-zones-core/src/tracker.rs`, `opts-sim-powertrain/src/step.rs`, `opts-pedestrian-rules/src/crossing.rs`.

- NativeObject id_code is stable within a tile; native pack v1 has pack id, axis conventions, vehicle UUIDv5, expected part UUIDs and named attachment slots. Distinguish asset identity, persistent world instance identity, component identity and runtime handles; do not assume current IDs globally unique. Preserve existing VBL requirement D-P23-2 and native pack schema; reconcile module metadata rather than replace it. Pack format_version is schema version, not package release version.
- TileGrid supports uniform and Mercator rows, f64 positions and anchor-relative f32 offsets; native tile positions are f32 local coordinates. Preserve OMSI mapping and add explicit world/map/frame identity and transforms only after precision and georeference review. ZoneTracker emits Entered/Left with distance hysteresis; SampleGate drops backlog on long frames, so it is not automatically suitable for authoritative deterministic transitions. Distinguish presentation sampling from simulation membership.
- LaneGraph has directed successors/predecessors sorted by ID, spatial hash and lazy conflict/neighbour caches. LaneId is a vector index; stable key (u64,u32) lookup exists. Preserve specialized solver and distinguish persistent topology identity from runtime index. Geometric connectivity is existing OMSI import behavior, not permission to connect independent World maps without explicit connectors.
- Electric drive step owns charge, polarisation, voltage and torque, computes battery/mechanical/auxiliary/generator power and losses, clamps inputs and limits energy flow. Reuse this solver as resource adapter candidate; do not add a competing battery balance or claim conservation tests passed. Consumption mode factor affects charge accounting; inspect semantics before exposing physical metering or operator costs. Shared resource contracts need units, ownership, transfer boundaries and domain-specific validation.
- CrossingGates stores signal-controlled entries by millimetre-quantized geometry and SignalKey, updates aspect per frame; holds if any continuation is closed near lane end. Yellow behavior is explicitly a design assumption. Preserve existing rules while distinguishing physical constraints, technical interlocks and violable regulations; regional rule selection and signal authority need explicit contracts. Do not silently change crossing behavior.
- Candidate tests: stable instance identity across unload/reload; frame transform roundtrip and explicit map connectors; stable lane key across rebuild; deterministic zone transitions at defined sampling policy; resource accounting against solver outputs; regional rule selection without bypassing hard constraints. These are proposed tests, not executed results.

No Rust changes, tests or CI run. This completes a targeted first evidence pass across all eleven contracts, not exhaustive inventory or ADR approval. Next consolidate ownership/dependency matrix, verify existing ticket overlap and milestone intake, and propose minimal event slice acceptance before implementation. PR #67 remains draft; status unchanged.

## Consolidated review and intake recommendation (2027-01-02)

| Contract | Existing owner / evidence | Next dependency or gap |
| --- | --- | --- |
| Events | TrafficWorld, host drain, M-0118 design | OPTS-366 single publication boundary |
| Hybrid replay | OPTS-191, ADR 0070/0071, SaveRegistry | M-0184, consistent checkpoint offsets |
| Types | opts-model schema, OPTS-223 host manifest | shared public schema ownership |
| Services | compiled Bevy composition | provider resolution inventory incomplete |
| Modules | native pack and Bevy plugins | dependency/lifecycle/trust inventory incomplete |
| Scheduler | FixedUpdate, Update chains, SessionEnvironment | explicit authoritative phase/tick mapping |
| Entities | native object and part IDs, ECS | persistent instance identity |
| Spatial | TileGrid, ZoneTracker | world frames and residency policy |
| Networks | LaneGraph stable keys | shared contracts, explicit map connectors |
| Resources | electric drive solver | typed transfers and metering semantics |
| Rules | CrossingGates and technical limits | regional/historical policy selection |

M-0118 explicitly excludes implementation. Retract earlier candidate assignment of OPTS-366 to M-0118; coordinate its existing consumers M-0102/M-0098/M-0115, select an implementation milestone through intake. Existing event-system.md is unapproved: keep per-world fan-out and diagnostics, distinguish commands from facts, reconcile Bevy frame sequence with simulation substep provenance and headless ownership. Any crate boundary change requires reviewed ADR; no new crate required by first slice. OPTS-366 now contains proposed bounded scope and test criteria. OPTS-367 must respect OPTS-223/255/258 and existing Anima semantics; OPTS-368 coordinates M-0184 and ADR0071 rather than duplicate OPTS-191.

Review recommendation: approve the minimal slice contract before broader scheduler/world refactoring. Remaining blockers: implementation milestone assignment, all-branch ticket ID verification, generated planning checks, independent review of design and boundary decisions, incomplete provider/module inventory and local strict CI. Do not mark OPTS-365 done or OPTS-366 ready based on this evidence alone. No Rust changes or tests executed.

## Intake and adversarial design review (2027-01-02)

Pinned master `e8f303a52022af9f0111392b8ec832fedd3ebbdc`. PR 67 merged. Reviewed M-0098 (done, preserve routing), M-0102 (in progress, sound event bus), M-0115 (in progress, local zone messages), M-0118 (research only), and planning rules. Recommend dedicated implementation milestone for canonical simulation event infrastructure, with explicit links to these consumers; do not assign an ID or edit generated roadmap before checking concurrent allocations. This is a self-review, not the independent P-003 review.

| Failure scenario | Required mitigation / falsification test |
| --- | --- |
| Arrival and departure in one host batch | Capture immutable occurrence payload at transition; test zero dwell and multiple substeps; preserve legacy consumer timing |
| Two worlds or reused agent indices | Scope identity to world/session and agent lifetime; test distinct records; do not promise persistence yet |
| Parallel producers assign sequence by arrival race | First slice single ordered producer; test repeatability for identical substeps; future scheduler must define deterministic merge |
| Slow subscriber or queue overflow | Explicit retention and gap/error policy; no silent loss; test lagging reader and capacity boundary |
| Handler recursively emits or mutates world | Read-only delivery in slice; future commands enter explicit phase; test no reentrant publication |
| Failed state change publishes success | Publish only completed transition; test rejected/no-op transition; do not claim transaction rollback where none exists |
| Legacy consumer drains before new reader | Single drain owner and immutable fan-out; test both readers and scheduled/incident behavior |
| Save/load duplicates or skips events | Defer durable offsets to OPTS-368; label slice session-local, not replay-safe |
| Render cadence changes substeps | Scope deterministic guarantee to identical substep inputs; do not claim frame-rate independence |
| OMSI triggers conflated with domain facts | Keep compatibility adapter semantics and separate command/fact types; no legacy migration in first slice |

Proposed ADR decision: canonical public event contract independent of Bevy, with domain-owned state and one publication owner; retain specialized internal channels; evaluate existing crate placement against ADR-0005 before proposing new boundary. Alternatives: Bevy-only log (headless coupling), universal event sourcing (continuous state mismatch), independent domain buses (competing public contracts). No ADR accepted here. No source changes, tests or CI. Remaining gates: independent review, milestone and ID allocation, generated planning checks, exact-head local CI. Keep ticket statuses unchanged.

## Intake check 2027-01-02 (ID, milestone, ADR)

Checked against all 73 remote branches at `origin` as fetched 2027-01-02:

- IDs: OPTS-365 to OPTS-368 exist only in master's ticket folder; the highest OPTS number on any remote is 368. No collision.
- Milestone: highest milestone on any remote is M-0210. [M-0211](../../../src/roadmap/phase-11/M-0211.md) is registered as the proposed implementation milestone (Phase 11, candidate placement per the intake proposal). OPTS-365 to OPTS-368 carry `milestone: M-0211`.
- ADR: highest ADR in `docs/src/adr/` on any remote is 0061. [ADR-0062](../../../src/adr/0062-canonical-simulation-event-contract.md) is drafted as Proposed. Its placement uses existing pure crates; no new crate is authorized.
- Architecture: the draft keeps the contract out of Bevy crates. Links and the roadmap audit match master (same four pre-existing findings).

Not done: independent adversarial review (P-003) and owner acceptance of ADR-0062. Status of OPTS-365 stays `backlog`; OPTS-366 stays `blocked` until these are done.
