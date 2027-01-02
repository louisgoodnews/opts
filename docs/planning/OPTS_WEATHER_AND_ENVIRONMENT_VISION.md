# OPTS weather and environment vision

Status: discussion draft, 2027-01-02. Owner-confirmed direction: dynamic offline weather, optional real weather data, player-controlled weather, creator-authored weather scenarios, and meaningful effects on traffic. Technical details are proposals, not accepted ADRs.

## Weather sources

Use one environmental simulation with interchangeable weather sources: manual player settings, dynamic regional climate-based generation, authored scenario timelines and optional external real-weather providers. Preserve offline operation and historical or fictional scenarios. External data is optional; record inputs for reproducible saves and replay. Scenario rules should explicitly define whether and when players can override authored weather; this remains an open decision.

## Functional consequences

Weather is not merely rendering. Propose coupled effects on road adhesion, braking, visibility, traffic speeds, following distances, pedestrian travel, public transport delays, energy demand and infrastructure operation. Rail adhesion and weather-related operating restrictions should use appropriate vehicle and regional rules. Distinguish precipitation from accumulated snow, ice and surface moisture; model transitions and persistence rather than instantaneous visual toggles. Keep realistic physical consequences regardless of the weather source or simplified vehicle controls.

## World integration and authoring

Use spatially varying weather fields and shared world time, with consistent transitions across connected maps. Disconnected regions may have independent local weather under the same world clock. Regional and historical profiles provide climate, seasonal and operational context. Expose extensible weather parameters, timelines and supported behavior hooks through the content editor, CLI and Anima interfaces. Validate units, ranges and dependencies. Avoid assuming current Anima or weather APIs support these features.

## Proposed validation

Demonstrate manual weather, seeded dynamic weather and an authored scenario timeline using the same simulation interfaces. Compare dry and wet road behavior, visibility-dependent traffic responses and resulting timetable delays. Verify surface-state persistence, connected-map continuity and adaptive simulation fidelity. Test offline operation and external-provider failure handling. Review existing environment, traffic, physics and scripting implementations before committing to algorithms. No implementation or CI validation is claimed.
