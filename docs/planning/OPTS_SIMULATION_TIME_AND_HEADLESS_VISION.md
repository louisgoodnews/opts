# OPTS simulation time and headless execution vision

Status: discussion draft, 2027-01-02. Owner-confirmed direction: native real-time, slow-motion, accelerated, paused, headless and batch simulation, including fully automated execution without a player or graphical interface. Technical details are proposals, not accepted ADRs.

## Execution model

Separate simulation time, wall-clock time and rendering. Use the same authoritative simulation rules in graphical and headless execution. Support requested time multipliers, pause, and proposed single-step and uncapped execution. Actual throughput depends on hardware and workload. Do not silently reduce simulation fidelity to achieve a requested speed. Allow independent, explicit fidelity policies while preserving relevant state and outcomes within documented tolerances.

## Automation

Propose a versioned CLI for loading scenarios, selecting content profiles and seeds, running until a simulation-time or event condition, recording checkpoints and exporting metrics. Support batch parameter sweeps and independent parallel runs with bounded resources, isolated output directories, structured diagnostics and meaningful exit codes. Integrate with Creator, Analytics, Connect and supported Anima interfaces. Preserve offline operation and optional player-hosted multiplayer; no mandatory servers. Multiplayer time controls require host authority.

## Reproducibility

Record scenario inputs, content versions, random seeds, external inputs, time policies and relevant configuration. Keep simulation ordering independent of rendering frame rate where practical. Document reproducibility limits, avoid promising bitwise equivalence without evidence, and test graphical/headless equivalence against defined invariants. Review existing clocks, scheduling, Bevy dependencies, simulation crates and local CI before selecting implementation details.

## Proposed validation

Run an authored bus service without a graphical interface or player; compare real-time and accelerated runs with identical inputs. Verify pause, resume, checkpoint restoration, time-based events, batch isolation, exports and failure diagnostics. Measure throughput and resource usage without claiming fixed speed guarantees. Integrate small headless regression scenarios into existing local CI where feasible. No implementation or CI validation is claimed.
