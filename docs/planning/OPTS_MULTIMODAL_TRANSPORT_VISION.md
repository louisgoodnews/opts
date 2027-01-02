# OPTS multimodal transport vision

Status: discussion draft, 2027-01-02. Owner-confirmed direction: multimodal transport with no categorical exclusion of transport modes, and player operation wherever the content implements the required functionality. Technical details are proposals, not accepted ADRs.

## Scope

Public transport remains the product focus, with buses as the existing development starting point. Support extensibility toward road, rail, water, cable, air and micromobility modes and pedestrian journeys. Do not interpret this as a commitment to implement every mode first-party or as a general-purpose game engine. Content may declare supported player operation, autonomous operation and passenger capabilities independently, where applicable.

## Architecture

Propose shared capability contracts for transport identity, movement, network access, occupancy, boarding, schedules, dispatch, energy, maintenance and control. Keep mode-specific physics, infrastructure constraints and operational rules specialized rather than imposing a universal vehicle physics model. Integrate with world time, weather, regional and historical profiles, events, accessibility, passenger routing and operator economics. Support intermodal journeys and transfers across connected networks. Simplified vehicle controls should remain optional assistance selected at scenario start, not alternative physics.

## Extensibility

Expose documented versioned extension interfaces and supported Anima behavior hooks. Distinguish data-driven content, scripted behavior and trusted native extensions where specialized solvers require them. Validate declared capabilities and dependencies. Unsupported modes or controls must produce clear diagnostics rather than silently pretending to be simulated. Review existing vehicle, traffic, rail, scripting and importer architecture before specifying APIs.

## Proposed validation

Demonstrate a bus and a second transport mode sharing world time, passenger routing and operational events while using appropriate specialized movement models. Demonstrate a multimodal transfer and capability-aware player operation. Preserve state across fidelity transitions. No implementation or CI validation is claimed.
