# VBL Compatibility Research Summary (from `~/Dokumente/VehicleBuilding`)

| Metadata | Value |
| :--- | :--- |
| Date | 2026-12-29 |
| Source | `~/Dokumente/VehicleBuilding/docs/vbl/{README,opts-integration}.md` and `docs/research/vbl-opts-compatibility.md` |
| Pinned OPTS base in source | `1d5821c5b` (Bevy 0.20, `ron 0.8`, `M-0202`) |
| Phase | [Phase 23: VBL Compatibility](../../src/roadmap/phase-23/README.md) (`M-0203`–`M-0206`) |

## Summary of Findings

The Vehicle Behaviour Language (**VBL**, `.vbl`) in `~/Dokumente/VehicleBuilding` is an original,
declarative, unit-checked scripting language for transit vehicles (clean-room compliant with
[ADR-0002](../../src/adr/0002-clean-room-policy.md)). Its `compile_opts_script()` lowers validated
`VehicleScript` definitions directly into semicolon-free `opts-script-lang` source:

- Header: `script vehicle "<name>" { ... }`
- Handlers: `on spawn { ... }` (init) and `on tick(ctx) { ... }` (fixed tick, bounded budget)
- Units already aligned: `m`, `s`, `kmh`, `EUR`
- Diagnostics: `Diagnostic(severity, message, Span(path, line, column))`

## Gaps Turned Into Phase 23 Milestones

| Gap | Target OPTS Crate | Milestone |
| :--- | :--- | :--- |
| Add SI/transit units (`Bar`, `Kpa`, `Kw`, `Kn`, `Tonne`, `Deg`, `Rad`, `Kelvin`, `Hz`, `Db`) | `opts-script-lang` | [M-0203](../../src/roadmap/phase-23/M-0203.md) |
| Map VBL diagnostics to `opts-script-lang::ErrorCode` and pin a lowered-script fixture | `opts-script-lang`, `opts-script-canvas` | [M-0204](../../src/roadmap/phase-23/M-0204.md) |
| Add portal low-pass cutoff (`900 Hz..18 kHz`) and room gain (`-10..0 dB`) curve (`PortalReading`) | `opts-audio-curves` | [M-0205](../../src/roadmap/phase-23/M-0205.md) |
| Reuse `ZoneTracker` for vehicle-local interior rooms (`cab`, `saloon`, `bellows`) and bridge tunnel `ZoneEntered`/`ZoneLeft` events | `opts-spatial-zones` | [M-0206](../../src/roadmap/phase-23/M-0206.md) |
