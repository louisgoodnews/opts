# OPTS simulation scheduler architecture

Status: discussion draft, 2027-01-02. Owner-confirmed direction: central extensible Bevy-independent scheduler coordinating all authoritative simulation systems and one authoritative simulation time. Technical details are proposals, not accepted ADRs.

## Time and scheduling

Support periodic multi-rate, scheduled and event-driven execution, explicit dependencies, adaptive fidelity, pause, time acceleration, stepping and headless execution. Distinguish simulation time from wall time, rendering time and external timestamps. Use domain-appropriate numerical steps and documented synchronization boundaries. Illustrative frequencies are not requirements. Preserve one logical scheduling authority without requiring one thread or one global queue.

## Execution and consistency

Propose input, scheduling, execution, commit, event dispatch and optional checkpoint phases. Define dependency graphs, read/write access contracts, deterministic conflict resolution, stable ordering and safe parallel execution. Integrate with hybrid event sourcing, canonical event publication and consistent checkpoint offsets. Prevent unbounded recursive dispatch; define when newly emitted events become eligible and when resumed continuations may issue commands. Support Anima suspension, cancellation and simulation-time timeouts without blocking execution threads. Define overload and catch-up policies without silently changing simulation rules.

## Extension and integration

Modules declare scheduling requirements, dependencies, resource access and execution budgets through versioned contracts. Integrate type and service registries and permission boundaries. Preserve reproducibility metadata including scheduler configuration and provider versions. Bevy integration must not create a second authoritative clock. Inventory existing scheduling, time, physics, traffic, scripting and Bevy mechanisms before selecting implementation; reuse existing mechanisms where suitable rather than creating a competing scheduler.

## Proposed validation

Demonstrate coupled multi-rate vehicle and passenger systems with event-driven Anima waits. Verify pause, acceleration, headless execution, dependency cycles, conflicting writes, cancellation, overload, checkpoint restoration and replay under declared determinism guarantees. Benchmark parallel execution and numerical accuracy. No implementation or CI validation is claimed.
