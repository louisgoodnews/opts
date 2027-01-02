# Universal Simulation Platform — strategic proposal

Status: Discussion draft, 2027-01-02. This is not an accepted ADR or a committed roadmap.

## Vision

The project owner has clarified that OPTS should ultimately become a comprehensive platform for simulation across domains. Public transport is the starting point and reference application, not the permanent boundary. Preserve the open-source ethos, existing clean-room OMSI compatibility strategy and investment in a playable transport simulator.

The platform should enable creators to build, combine, execute and inspect simulations rather than require the core team to implement every conceivable domain.

## Proposed architecture

- Domain-neutral kernel: simulation time, scheduling, entities, state transitions, events, lifecycle and resource contracts. Bus, passenger and stop semantics belong to domain modules.
- Headless-first execution: rendering, audio and interactive input are optional adapters. Support batch execution and automated tests without a graphical session.
- Composable domain modules: explicit interfaces, units, coordinate systems, event ordering, ownership and synchronization contracts. Support different time scales and numerical solvers rather than imposing one universal fixed-step model.
- Reproducibility: seeded random streams, versioned scenario manifests, snapshots, replay and state comparison. Define determinism guarantees explicitly; cross-platform floating-point equivalence must be demonstrated, not assumed.
- Universal scripting: evolve the existing script language and VM through concrete use cases toward general system and agent behavior. Retain VBL and legacy compatibility as domain-facing frontends where appropriate. Provide typed host interfaces, diagnostics, resource limits and sandboxing.
- Authoring ecosystem: editor, SDK, documented extension interfaces, native content packages, Blender workflows and AI-assisted creation. Generated content and scripts should remain inspectable, testable and subject to licensing and security checks.
- Presentation adapters: preserve Bevy integration while keeping domain logic independent of the renderer.

Conceptual dependency direction:

    Applications / editor / SDK
                |
    Domain modules and interoperability
                |
    Simulation kernel and execution contracts

Rendering, audio, scripting and persistence integrate through explicit interfaces. This is a target concept, not a description of the current crate graph.

## Potential domains

Public transport, road traffic, rail, logistics, industrial systems, urban planning, economics, aviation and user-defined simulations. These are illustrative extension opportunities, not promised deliverables.

A compelling long-term demonstration would couple transport demand, economic activity, weather, energy infrastructure and human behavior in a shared scenario. Modules should exchange well-defined data rather than depend on each other's internal implementation.

## Research and interactive simulation

An open strategic question is whether scientific experimentation should be a first-class product goal alongside interactive experiences. The recommended option is to support both through a shared execution model, with optional research tooling: parameter sweeps, experiment manifests, telemetry export, statistical analysis interfaces and provenance.

Human agents could support configurable needs, decision processes, learning and individual differences. Scientific use requires empirical validation, uncertainty reporting and documented assumptions; plausible behavior alone does not establish psychological validity.

## Incremental delivery

1. Complete a coherent public transport vertical slice: a playable route with vehicle operation, traffic, passengers and schedules. Stabilize packaging and regression coverage.
2. Inventory existing crate boundaries and complete relevant migration away from legacy facades. Identify genuinely reusable mechanisms in the existing model, simulation, traffic and scripting crates.
3. Demonstrate headless execution and reproducibility on the transport reference scenario. Measure performance and define supported guarantees.
4. Introduce a small contrasting domain, such as discrete-event logistics, to test whether proposed abstractions generalize. Extract shared interfaces only where demonstrated by both use cases.
5. Demonstrate coupled domains, then mature SDK, editor, content packaging and extension documentation. Expand research tooling if the owner accepts that product direction.

These stages are proposed sequencing, not new roadmap phase numbers or delivery commitments.

## Acceptance evidence for future work

- A small non-transport simulation runs without importing transport-specific types or rendering dependencies.
- The same transport scenario can run interactively and headlessly with equivalent domain outcomes under documented conditions.
- Repeated runs with identical manifests and seeds satisfy declared reproducibility guarantees.
- Two independently implemented domains exchange versioned, unit-aware data through documented contracts.
- An external author can create and execute a minimal extension using the documented SDK and scripting interfaces.
- Research-oriented claims, if adopted, are supported by validation evidence and exportable provenance.

## Risks and safeguards

Avoid premature abstraction, an unbounded feature backlog, duplicating mature general-purpose engine functionality and destabilizing existing OMSI compatibility. Keep transport development active, use measurable vertical slices and introduce abstractions through demonstrated needs. Treat AI-generated extensions as untrusted until validated. Preserve asset licensing and clean-room boundaries.

## Decisions for discussion

- Should scientific and interactive simulation be equal first-class goals?
- Which contrasting domain should serve as the second reference implementation?
- What determinism and numerical accuracy guarantees should the kernel offer?
- Which extension mechanisms should be stable public contracts?
- Should the OPTS name remain the umbrella brand or eventually identify the transport reference application?

## Relationship to existing project governance

This proposal complements the existing vision, roadmap, architecture decisions, scripting work and local CI process. It does not supersede them. Accepted changes should be translated into focused ADRs and appropriately scoped backlog items through the existing planning and review workflow. No implementation, crate renaming or roadmap changes are authorized by this draft alone.
