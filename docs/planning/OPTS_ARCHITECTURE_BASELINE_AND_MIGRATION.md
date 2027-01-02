# OPTS architecture baseline and migration

Status: initial evidence-based inventory, not an accepted ADR or complete audit. 2027-01-02. Master tree inspected: 48be88dbba34929c5806fa7def5aa9088b30161b (tree SHA, not commit). Preserve the public transport and immersive urban simulation scope; no general game engine. Evolutionary migration, not rewrite.

## Consolidated target contracts

Event Dispatcher: canonical public events; hybrid event sourcing: discrete durable facts and continuous authoritative state; Type Registry: public schemas; Service Registry: explicit dependencies; modules/plugins: extension lifecycle and trust; Scheduler: authoritative time; entity-component world: identity and composition; Spatial System: reference frames; Network System: topology; Resource System: typed quantities and transfers; Rules and Constraints: domain rules and Anima integration. These are logical responsibilities, not eleven mandated new crates. Existing domain solvers remain authoritative. No competing state stores or generic abstraction without demonstrated reuse.

## Initial evidence and gaps

- Events: docs/src/architecture/event-system.md describes M-0118 consolidation proposal, a per-world Bevy message log and plain envelope in opts-sim. It is marked unapproved. crates/opts-traffic/src/agent/events.rs defines typed TrafficEvent including ArrivedAtStop and DepartedStop. crates/opts-game/src/passengers/system/events.rs delegates passenger simulation events to presentation feed. Reconcile M-0118 with canonical Bevy-independent public event contract, command/fact separation and durable history; reuse domain events and adapters.
- Replay and scheduling: docs/src/architecture/determinism-replays.md documents fixed 64 Hz default, FixedUpdate, seeded traffic, deterministic ordering, same-build/same-machine bit equality, traffic baseline test. It reports accepted decision 0071/0096 input log with full-state keyframes every 64 steps for traffic only, no replay implementation yet. Preserve this baseline; reconcile hybrid event sourcing with existing decision before changing format or guarantees. Read decisions directly in next pass.
- Core: crates/opts-sim/Cargo.toml has model, passenger, pedestrian, powertrain, rail and script dependencies, glam, serde and bincode, no direct Bevy dependency. Do not infer full transitive independence from manifest alone.
- Types: crates/opts-types/src/lib.rs provides format-neutral tile grid, height, lane and path helpers; not a general registry. crates/opts-script-lang/src/lib.rs exposes parsing, static checking, units, runtime and events. Inspect existing schemas and host bindings before extending.
- Spatial: docs/src/architecture/coordinates.md documents OMSI mesh/entity conversions and unresolved world/tile questions. Tree contains spatial-zones, tile-loading and terrain crates. Global frames and world profiles require further analysis; preserve clean-room compatibility.
- Networks: tree contains opts-traffic-lanes/src/graph.rs and opts-sim-passenger-model/src/graph.rs; implementations not yet inspected. Compare semantics before extracting shared contracts.
- Services/modules/resources/rules/entity persistence: inventory incomplete. Tree names alone do not prove capability or absence. Existing registry, save, powertrain, signals and pedestrian-rule code are candidates for inspection.

## Proposed migration order

1. Reconcile existing ADRs, decisions, roadmap and M-0118 with target contracts; pin a commit and map all eleven responsibilities to source and tests.
2. Select a minimal existing traffic ArrivedAtStop event as first vertical slice (alternative to earlier door example; validate feasibility). Preserve existing behavior; add canonical typed envelope and presentation adapter only where needed.
3. Add discovery and nonblocking Anima subscription/wait when host interface supports it. Verify deterministic ordering, cancellation, permissions and no silent loss.
4. Extend existing traffic replay baseline with consistent checkpoints and discrete event history, subject to approved ADR reconciliation. Test headless and graphical integration.
5. Extract reusable service, module, spatial, network, resource and rule contracts only from demonstrated consumers. Maintain current layered crate graph and local CI gates.

## Exit criteria and limitations

Full inventory requires source-level ownership, dependency and test evidence for each responsibility, existing decision review, gap classification, migration dependencies and scoped work items. This first pass is not that full inventory. No source changes, tests, benchmarks, roadmap edits, issue creation or merge performed. Do not claim existing capabilities from design documents alone.
