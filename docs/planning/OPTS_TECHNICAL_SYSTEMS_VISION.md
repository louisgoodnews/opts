# OPTS modular technical systems vision

Status: discussion draft, 2027-01-02. Owner-confirmed direction: native modular technical component kit. OPTS Technical Systems is a proposed working name; technical details are proposals, not accepted ADRs.

## Component library

Provide reusable, extensible electrical, pneumatic, hydraulic, mechanical, propulsion, thermal, electronic and wear components. Components declare parameters, state, typed ports, units, physical constraints and supported behavior. Compose vehicle systems from connected components rather than requiring every creator to implement all subsystems independently. Support reusable assemblies, regional and historical variants, and custom Anima behavior through supported interfaces.

## Simulation

Propose domain-appropriate solvers, explicit coupling and conservation checks where applicable. Do not force all domains into one solver or promise engineering-grade accuracy without validation. Model failures, maintenance, energy use and emergent consequences from component state and connections. Preserve vehicle-specific safety interlocks and identical physical rules for realistic, simplified and external controls. Support adaptive fidelity, headless execution, persistence and replay with documented limits.

## Authoring

Expose component graphs, parameters and diagnostics through native authoring tools and the shared Creator CLI for humans and agents. Link functional components to Blender geometry and interaction points without coupling physical simulation to rendering. Validate units, incompatible ports, missing connections, solver constraints and dependencies. Provide versioned extension contracts for data, supported Anima behavior and trusted native solvers where needed. Review existing vehicle, VBL, Anima and simulation architecture before introducing new abstractions.

## Proposed validation

Build a representative bus pneumatic subsystem from reusable components; demonstrate pressure consumption, compressor failure and vehicle-specific consequences. Demonstrate electrical and propulsion integration, component reuse in another vehicle, persistence and headless execution. Compare against documented reference behavior and measure solver cost. No implementation or CI validation is claimed.
