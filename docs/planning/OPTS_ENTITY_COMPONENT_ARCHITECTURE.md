# OPTS entity-component architecture

Status: discussion draft, 2027-01-02. Owner-confirmed direction: authoritative entity-component architecture logically independent of graphical Bevy representation. Implementation details are proposals, not accepted ADRs.

## World model

Prefer composition over deep inheritance. Support extensible typed components and relationships, reusable technical components, persistent identities independent of transient ECS handles, and explicit ownership. Anonymous NPCs may have technical identities without personal biographies. Distinguish authored asset identity, runtime entity identity and persistent world identity. Rendering, audio and UI are consumers or command producers, not competing authorities.

## Authority and persistence

Integrate hybrid event sourcing: each field has exactly one canonical authority, event-sourced projections are derived, continuous component state uses consistent checkpoints. Relevant mutations obey the shared event contract and scheduler phases. Support streaming, lifecycle, reference resolution and adaptive fidelity without silently losing persistent state. Define cross-map identity and relationship semantics, schema migrations and restoration. Avoid requiring every entity to be individually instantiated at distant fidelity levels.

## Implementation constraints

Logical independence from graphical Bevy does not require a bespoke ECS or duplicate worlds. Evaluate existing Bevy ECS headless capabilities, current opts-sim and opts-traffic data models, model types, persistence and crate dependencies before selecting storage or migration. Preserve efficient native typed access and expose public schemas through Type Registry; extensions obey module permissions and scheduler resource access. Do not introduce redundant state stores or blanket ECS conversion of domain aggregates.

## Proposed validation

Demonstrate a vehicle and reusable technical component in headless and graphical execution with the same authoritative transitions. Verify stable identity across save/load and streaming, relationship integrity, mod-defined components, permission enforcement, event consistency and fidelity transitions. Benchmark memory and execution overhead. No implementation or CI validation is claimed.
