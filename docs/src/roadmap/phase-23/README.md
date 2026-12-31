# 🔌 Phase 23: VBL Compatibility

*Goal: make OPTS natively compatible with the Vehicle Behaviour Language (VBL, `.vbl`) as a high-level declarative front-end compiling to `opts-script-lang`, with full unit parity, diagnostic mapping for `opts-script-canvas`, portal low-pass acoustics, and vehicle-local spatial rooms.*

**Status:** 🟡 Active — `M-0203`–`M-0206` complete 2026-12-29 (`24ddf7c1c`); `M-0207` owner decisions `D-P23-1`–`D-P23-4` answered 2026-12-29 ([native packs & VBL strategy](../../../dev/research/native-packs-and-vbl-strategy-2026-12-29.md), [VBL compatibility summary](../../../dev/research/vbl-compatibility-2026-12-29.md)).

## Clean-Room Note (`ADR-0002`)

VBL is an original declarative syntax inspired by Modelica, Faust, and BeamNG. It never copies OMSI `.osc` syntax, scripts, or text, and is fully compliant with [ADR-0002](../../adr/0002-clean-room-policy.md).

## Sequencing

1. **[M-0203](M-0203.md)** — `opts-script-lang::Unit` SI/transit unit extensions.
2. **[M-0204](M-0204.md)** — VBL `Span`/`Diagnostic` mapping to `opts-script-lang::ErrorCode` for `opts-script-canvas` and end-to-end compile fixture.
3. **[M-0205](M-0205.md)** — `opts-audio-curves` portal low-pass cutoff and room-isolation curve type (`PortalReading`).
4. **[M-0206](M-0206.md)** — `opts-spatial-zones` vehicle-local `ZoneKind` (`cab`, `saloon`, `bellows`) and exterior tunnel/bridge event bridge.
5. **[M-0207](M-0207.md)** — Native content pack & VBL scripting strategy (owner decisions `D-P23-1`–`D-P23-4`).
6. **[M-0208](M-0208.md)** — Anima, the OPTS content language: design and proof ([ADR-0061](../../adr/0061-anima-language.md), accepted 2026-12-31).
7. **[M-0209](M-0209.md)** — Anima front end: parser and type checker for part 1 of the specification.

## Milestones

| Milestone | Title | Priority | Dependencies |
| :--- | :--- | :--- | :--- |
| [M-0203](M-0203.md) | VBL unit parity in `opts-script-lang` | 🟡 Medium | [M-0202](../phase-22/M-0202.md) |
| [M-0204](M-0204.md) | VBL diagnostics & `opts-script-canvas` interop | 🟡 Medium | [M-0202](../phase-22/M-0202.md), [M-0203](M-0203.md) |
| [M-0205](M-0205.md) | Portal low-pass acoustics & room isolation (`opts-audio-curves`) | 🟡 Medium | [M-0027](../phase-4/M-0027.md) |
| [M-0206](M-0206.md) | Vehicle-local spatial zones (`opts-spatial-zones`) | 🟡 Medium | [M-0115](../phase-11/M-0115.md) |
| [M-0207](M-0207.md) | Native content pack & VBL scripting strategy | 🟡 Medium | [M-0202](../phase-22/M-0202.md), [M-0203](M-0203.md)–[M-0206](M-0206.md) |
| [M-0208](M-0208.md) | Anima, the OPTS content language (design) | 🟡 Medium | [M-0202](../phase-22/M-0202.md), [M-0207](M-0207.md) |
| [M-0209](M-0209.md) | Anima front end: parser and type checker | 🟡 Medium | [M-0208](M-0208.md) |
