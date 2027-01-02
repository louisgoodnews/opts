# OPTS events and operational disruptions vision

Status: discussion draft, 2027-01-02. Owner-confirmed direction: extensible events arising from simulation, authored scenarios, Anima and direct player intervention during a running simulation. Technical contracts below are proposals, not accepted ADRs.

## Event sources and consequences

Use shared event contracts for endogenous simulation events, player interventions, scenario timelines and supported Anima triggers. Examples include vehicle failures, accidents, road closures, signal faults, special events, staffing shortages and operational disruptions. Events should affect actual simulation state rather than merely display notifications. Model causal interactions across traffic, infrastructure, passenger routing, schedules, dispatch and operator economics. Avoid assuming that a particular weather condition necessarily causes an accident.

## Player and creator tools

Propose an in-session event editor with location, timing, duration, parameters and resolution controls. Support creator-authored conditional triggers and timelines through the content CLI and supported Anima interfaces. Validate parameters, permissions and dependencies. Scenario override policies and multiplayer host authorization remain open decisions. Distinguish an injected incident from a naturally simulated one without changing the realism of its consequences.

## Architecture and persistence

Propose typed, versioned, extensible event definitions; stable identifiers; simulation-time scheduling; causal provenance; explicit lifecycle and resolution; and persistent event state. Distinguish domain events reporting state changes from commands requesting changes. Use deterministic ordering where practical, avoid unbounded cascading loops, and preserve relevant state across adaptive fidelity and connected maps. Expose appropriate diagnostics and dispatch notifications. Review existing event and scripting architecture before introducing new abstractions.

## Proposed validation

Demonstrate the same road closure through player, scenario and supported script inputs; verify rerouting, delays and passenger consequences. Demonstrate a vehicle failure and dispatch recovery. Test persistence, replay, permissions and bounded cascading behavior. No implementation or CI validation is claimed.
