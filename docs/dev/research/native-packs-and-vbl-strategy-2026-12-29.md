# Native Content Packs & VBL Scripting Strategy

**Date:** 2026-12-29
**Milestone:** [M-0207](../../src/roadmap/phase-23/M-0207.md) (Phase 23: VBL Compatibility)
**Status:** Decisions `D-P23-1` to `D-P23-4` answered 2026-12-29 (ready for follow-up loader & `opts-vbl` implementation milestones).
**Related:** [VBL compatibility summary](vbl-compatibility-2026-12-29.md), [Phase 23 README](../../src/roadmap/phase-23/README.md), [ADR-0002](../../src/adr/0002-clean-room-policy.md), [ADR-0014](../../src/adr/0014-data-model-separation.md).

---

## 1. Current State Observed (2026-12-29)

### 1.1 `~/Dokumente/opts/assets/packs/`
- Does **not** exist yet. `assets/` currently contains only `.gitkeep`.
- OPTS therefore has no drop-in native pack directory mounted at runtime yet.

### 1.2 `~/Dokumente/VehicleBuilding/export/opts/flight_fleet/`
A real exported native content pack (gitignored in `VehicleBuilding`) already exists and demonstrates the target shape:

| Artifact | Observed Contents |
| :--- | :--- |
| `pack.ron` | `id: "flight_fleet"`, `maker: "FLIGHT"`, `format_version: 1`, `min_opts_commit: "1d5821c5b"`, `axes: (up: "+Y", gltf_forward: "+Z", bevy_forward: "-Z")`, roots (`vehicles`, `assets`, `scripts`, `repaints`) |
| `catalogue.json` | Machine index mapping `id`, deterministic UUIDv5, `kind`, and `manifest` path |
| `checksums.sha256` | Deterministic hashes for validation (`R-206`) |
| `vehicles/buses/` | `street_10`, `street_12`, `street_13`, `street_19`, `street_21`, `street_25`, `street_28` families with `m`, `le`, `ue`, `2t`/`3t`/`4t`/`5t`, and `trolley` variants (each with `vehicle.ron`, `behaviour.vbl`, `parts/body.ron`, `preview/`) |
| `vehicles/trams/` | `lightrail_23`, `lightrail_31`, `lightrail_31_se`, `lightrail_33_neo`, `rail_66`, `rail_66_neo`, `rail_66_se` |
| `scripts/stdlib/` | 11 reusable VBL modules: `articulation`, `braking`, `clearance`, `display`, `doors`, `fare`, `hvac`, `pantograph`, `rail_brake`, `traction`, `wipers` |
| `scripts/compiled/opts/` | Lowered `opts-script-lang` files (`lightrail_23.script`, `rail_66.script`, `street_19.script`) |
| `scripts/compiled/dsp/` | Acoustic/DSP specs (`*.dsp.json`) with `rooms`, `portals`, `sounds`, `event_one_shots` |
| `repaints/`, `displays/` | Per-vehicle livery folders and default route displays |

### 1.3 Concrete Gaps & Friction Points Found in `flight_fleet/`

1. **Manifest schema mismatch (`RON` vs `TOML`) and typo:** `opts-model` ([lib.rs](../../../crates/opts-model/src/lib.rs)) uses TOML per `ADR-0014`, while `flight_fleet/` emits RON (`pack.ron`, `vehicle.ron`, `parts/*.ron`) plus JSON (`catalogue.json`, `*.dsp.json`). In addition, `vehicles/buses/street_19/vehicle.ron` emits `kind: "buse"` (naive trailing-`s` strip from `"buses"`).
2. **Missing mesh payload in the vertical slice:** `parts/body.ron` references `assets/meshes/buses/street_19/body.glb`, but `assets/` is not yet populated in the exported pack (`validate_opts_pack.py --require-meshes` is the gate once `export_gltf.py` covers buses as well as trams).
3. **Lowered `.script` dialect alignment:** The exported `street_19.script` uses `print(...)`, `self.speed = speed`, and untyped `let dt = ctx.dt`. Any native loader should validate lowered output against `opts-script-lang::check()` and pin the exact host API (`self.*`, `ctx.*`, `print`).
4. **Audio/room contract ready to wire:** `street_19.dsp.json` specifies `rooms` (`exterior`, `cab`, `saloon`, `bellows`), `portals` (`lerp(900 Hz, 18 kHz, open)`, `lerp(-10 dB, 0 dB, open)`), loop pitch/gain expressions, and `event_one_shots`. OPTS now has the exact matching primitives from `M-0205` (`opts-audio-curves::PortalReading`) and `M-0206` (`opts-spatial-zones-core::InteriorRoomTracker`).

---

## 2. Strategy: Native Content Packs in OPTS

Build native pack support in four small, clean-room (`ADR-0002`) layers that reuse existing crates and never couple engine code to `opts-omsi`:

1. **Layer 1 — Pack manifest & validator (`opts-model::pack` or `opts-pack`):**
   - Define strongly typed `PackManifest`, `VehicleManifest`, `PartManifest`, `Slot`, `Port`, and `VehicleKind` (`Bus`, `Tram`, `Rail`, `Trolleybus` — fixing the `"buse"` string bug via typed enums).
   - Enforce pack invariants at load time: deterministic UUIDv5 uniqueness, `expected_uuids` completeness, checksum verification (`checksums.sha256`), and exact pack-relative paths (eliminating heuristic `opts-mesh-dir` probing).
   - Keep `axes` explicit (`+Y` up, `+Z` glTF forward → `-Z` Bevy forward) so transform conversion happens in one place.
2. **Layer 2 — Catalogue integration (`opts-catalogue`):**
   - Add a second discovery path alongside the OMSI SQLite scanner that reads `assets/packs/*/pack.ron` (or `.toml`) and optional external pack roots configured by the user.
   - Populate the same `VehicleRecord` / livery queries so menus and spawn code treat native packs and legacy OMSI vehicles uniformly.
3. **Layer 3 — Bevy glTF vehicle assembly (`opts-bevy`):**
   - Load `.glb` parts listed in `parts/*.ron`, attach multi-part consists (`front_car`, `joint`, `trailer`, `trolley_poles`) via named `slots`, and bind `motion_channels` (`open`, `wipe`, `steer`, `kneel`) from glTF extras.
   - Resolve repaints strictly from `repaints/<vehicle_id>/<livery>/` so adding liveries never touches geometry manifests.
4. **Layer 4 — Acoustics & interior zones (`opts-audio-curves`, `opts-spatial-zones-*`):**
   - Parse `*.dsp.json` rooms and portals into `InteriorRoom` / `InteriorRoomTracker` (`M-0206`) and `PortalReading` (`M-0205`), layered on top of `opts-audio-curves::Distance` rolloff.
   - Feed exterior tunnel/bridge `ZoneEntered`/`ZoneLeft` events into VBL `clearance` and `exterior` reverb inputs.

---

## 3. Strategy: VBL as OPTS's Future Scripting System

Keep the **two-layer architecture** already started in Phase 23:

- **Execution layer (runtime):** `opts-script-lang` stays OPTS's pure-Rust, sandboxed bytecode VM (`D1`–`D7` in `M-0202`): static types, SI units (`M-0203`), count-based instruction budget, fixed handlers (`on spawn`, `on tick(ctx)`), deterministic single-threaded ticking, zero C/C++ dependencies.
- **Authoring layer (language & ecosystem):** **VBL** becomes the high-level declarative domain language that compiles down to `opts-script-lang` (logic/physics) and declarative DSP specs (acoustics), with `VblDiagnostic` / `map_vbl_error_code` (`M-0204`) feeding `opts-script-canvas` and a future LSP (`D8`).

### Phased Evolution Path

| Stage | Scope | Benefit |
| :--- | :--- | :--- |
| **Stage A — Offline lowering (current)** | `VehicleBuilding`'s Python `src/vbl/` compiles `.vbl` → `scripts/compiled/opts/*.script` + `*.dsp.json`. | Zero runtime risk; validates real 63-vehicle fleet immediately. |
| **Stage B — Pure-Rust `opts-vbl` front-end** | Port VBL lexer/parser/unit-checker/lowering into a pure-Rust crate depending only on `opts-script-lang`. | Removes Python dependency for modders; enables live hot-reload, real source spans in `opts-script-canvas`, and LSP reuse. |
| **Stage C — Stdlib & multi-domain expansion** | Generalize the 11 `vbl/stdlib/*.vbl` modules into a versioned OPTS standard library covering `ScriptKind::{Vehicle, Person, Object}` (signals, station displays, platform screen doors, depot equipment). | One declarative language for all native OPTS content. |
| **Stage D — Legacy coexistence** | OMSI vehicles continue running through `opts-omsi`; all native packs and new authored mods use VBL → `opts-script-lang` exclusively (`ADR-0002`). | Clean separation, no forced rewrite of legacy assets. |

### Future Expansion Opportunities
- **Typed `self.*` / `ctx.*` host contract:** versioned schema shared between `opts-vbl`, `opts-script-lang`, and `opts-bevy` so renamed channels fail at compile time instead of runtime.
- **Declarative physics/acoustics coupling:** drive `PortalReading` and `InteriorRoomTracker` directly from VBL `room`/`portal`/`sound` blocks instead of hand-authored sidecar JSON.
- **Headless CI verification:** run every pack's compiled scripts through `opts-script-lang::Runtime` for a fixed tick budget and assert deterministic JSON-lines telemetry (`D6`).
- **Node/graph & IDE interop:** `opts-script-canvas` opens `.vbl` source directly with live diagnostics, unit hover info, and hot-reload on save (`D5`, `D7`).

---

## 4. Owner Decisions (Decided 2026-12-29)

| ID | Question | Decision |
| :--- | :--- | :--- |
| **D-P23-1** | Pack manifest format: RON (`pack.ron`, `vehicle.ron`, `parts/*.ron`) vs TOML (`opts-model` / `ADR-0014`)? | **Deferred to research:** standardize on **TOML** in `opts-model` (`ADR-0014`), with a thin optional RON adapter only if needed while transitioning `VehicleBuilding`. |
| **D-P23-2** | Should OPTS load `.vbl` directly via a pure-Rust `opts-vbl` crate, or only load pre-compiled `.script` files? | **Require `.vbl` from day one:** build a pure-Rust `opts-vbl` front-end crate compiling `.vbl` directly to `opts-script-lang` bytecode (no Python runtime dependency, no reliance on pre-compiled `.script` files). |
| **D-P23-3** | Where should `assets/packs/` content live in git? | **Yes (recommended):** keep `assets/packs/` **gitignored** for large packs and commit only tiny clean-room test fixtures under `tests/fixtures/`. |
| **D-P23-4** | Audio DSP backend for `*.dsp.json`: integrate `fundsp` or evaluate expressions natively over `opts-audio-curves::PortalReading`? | **Eval natively:** evaluate rooms, `PortalReading`, and `Distance` natively over `opts-audio-curves` (no `fundsp` dependency). |

---

## 5. Recommended Next Steps

1. Decide **D-P23-1**–**D-P23-4**.
2. Fix `"buse"` → `"bus"` (or typed `Bus`) and align `street_19.script` host API with `opts-script-lang::check()` in `VehicleBuilding`.
3. Create a minimal clean-room fixture pack (1 bus, 1 `.glb`, 1 `.vbl` + compiled `.script`, 1 `.dsp.json`) to drive the `opts-pack` / `opts-catalogue` / `opts-bevy` loader milestones.
4. Draft an ADR recording VBL as OPTS's canonical high-level scripting front-end on top of `opts-script-lang`.
