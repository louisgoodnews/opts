# OPTS transport planning vision

Status: discussion draft, 2027-01-02. Owner-confirmed direction: native line, timetable, vehicle circulation, staff scheduling, fare, demand analysis, service optimization and network planning tools, supporting manual and automated planning. Technical details are proposals, not accepted ADRs.

## Planning lifecycle

Connect demand analysis, network and line design, timetable creation, vehicle circulation, staff scheduling, fares, simulation and evaluation. Use actual simulated demand and operational metrics. Support iterative planning, alternative scenarios and comparison through Analytics and headless execution. Distinguish planning proposed infrastructure from modifying authored maps; autonomous city development remains deferred.

## Manual and automated workflows

Expose shared planning operations through native UI and documented CLI/API contracts for humans, optimization algorithms and authorized agents. Support editable proposals, explicit constraints, feasibility diagnostics and approval before applying changes. Consider vehicle capacity, turnaround times, charging, infrastructure capacity, accessibility, staff availability and regional/historical operating rules. Do not promise globally optimal solutions. Support extensible planning algorithms and supported Anima behavior.

## Interoperability

Evaluate GTFS, GTFS-Realtime, NeTEx and SIRI for applicable import/export and operational exchange workflows. Preserve source provenance, licensing, identifiers, service calendars and time zones. Distinguish static schedules from real-time updates; report unsupported fields and lossy conversions. Keep the canonical internal model independent of any single exchange format. Review existing importers, timetable, routing, economy and scripting architecture before specifying APIs.

## Proposed validation

Create a line and timetable manually and through automation; validate vehicle and staff assignments; simulate a service day and compare alternative plans using defined metrics. Demonstrate applicable standard-format round trips with documented limitations, headless execution and persistence. No implementation or CI validation is claimed.
