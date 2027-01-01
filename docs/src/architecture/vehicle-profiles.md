# Vehicle Profiles: Patch Layer over a Base Vehicle (design)

| Metadata | Value |
| :--- | :--- |
| **Status** | 📝 Design, first deliverable (A1) of [M-0135](../roadmap/phase-14/M-0135.md). Nothing here is implemented. |
| **Scope** | The `VehicleProfile` TOML spec and the load sequence. The format detail goes in `formats/vehicle_override.md` (A1, second file, not yet written). Validation severities are A2; the editor is A3. |
| **Evidence tags** | **[K]** established by reading the code (path and line given). **[P]** proposal: no code yet. **❓** owner decision needed (see the last section). |

## 1. Rules fixed by the milestone

- A profile is a **patch layer**. It names a base OMSI vehicle (`.bus`), and OPTS reads the base files and applies the profile on top.
- The OMSI installation is never written. Profiles live in `<data dir>/opts/vehicles/` (on Linux `~/.local/share/opts/vehicles/`). The data-dir pattern already exists for reports and captures ([`reporting/save.rs`](../../../crates/opts-bevy/src/reporting/save.rs), line 20). [K]
- A profile that breaks the vehicle is not saved without a warning (A2).

## 2. What the loader already reads [K]

| Input | Where | Notes |
| :--- | :--- | :--- |
| Vehicle `.bus` path | `WorldLoadJob.config.vehicle_path`, resolved in [`job/resolve.rs`](../../../crates/opts-world-load/src/job/resolve.rs) (line 36) | A session names a path, or the catalogue marker resolves one. |
| `.bus` manifest | `read_vehicle_files` in [`vehicle/setup.rs`](../../../crates/opts-world-load/src/vehicle/setup.rs) (lines 15–40), `BusManifest` in [`opts-omsi-vehicles/.../bus.rs`](../../../crates/opts-omsi-vehicles/src/formats/vehicles/bus.rs) (line 123) | The only vehicle file read before spawn. A missing `[model]` entry is an error. |
| Model config (`model.cfg`) | same function; `model_config_from_bytes` | Meshes and LODs. `load_player_vehicle` in [`vehicle.rs`](../../../crates/opts-world-load/src/vehicle.rs) (line 62) spawns from it. |
| Sound config | `sound_cfgs` cache in [`job/lookup/files.rs`](../../../crates/opts-world-load/src/job/lookup/files.rs) (line 30) | Read on demand, cached per path. |
| Script, varlist and constfile names | `BusManifest.scripts`, `varnamelists`, `constfiles` (bus.rs lines 143–149) | Names only; the vehicle script route ([vehicle-scripts-route.md](vehicle-scripts-route.md)) consumes them. |
| Mass | `BusManifest.mass_tonnes` (line 158) | Read by trailers ([`trailers.rs`](../../../crates/opts-world-load/src/vehicle/trailers.rs), line 112) and by the spawn path. |
| Axle data | `BusAxle`: `spring_rate`, `damping`, `max_force` (bus.rs lines 61–65); parsed in [`bus/blocks.rs`](../../../crates/opts-omsi-vehicles/src/formats/vehicles/bus/blocks.rs) | **No consumer found** in the crates outside the parser. |
| AI brake factor | `ai_brake_performance`, parsed in [`bus/extras.rs`](../../../crates/opts-omsi-vehicles/src/formats/vehicles/bus/extras.rs) (line 76) | Used by the AI path only, if at all. |
| Engine limits | `EngineSpec` in [`opts-sim/.../drivetrain/specs.rs`](../../../crates/opts-sim/src/vehicle/drivetrain/specs.rs) (line 11, `max_rpm`; default 2200 rpm at line 24) | **Built-in defaults only**: the file does not set them. `DrivetrainModel` uses `EngineSpec::default()` (`drivetrain/model.rs`, line 52). |
| Mesh stem keying | `mesh_stem` in [`segments/overrides.rs`](../../../crates/opts-world-load/src/vehicle/segments/overrides.rs) | The existing override key: a mesh's file name without folder and extension, lower case. Only texture and depth overrides use it today. |
| TOML parser | `toml = "0.8"` in the workspace [`Cargo.toml`](../../../Cargo.toml) (line 300) | Already a workspace dependency; no new dependency. |

There is **no** `VehicleProfile`, no `vehicle_override` reader and no mesh replacement in the code today. [K]

## 3. The `VehicleProfile` TOML (proposal)

```toml
# <data dir>/opts/vehicles/<name>.toml
profile_format = 1                       # [P] schema version, integer

[base]
vehicle_path = "Vehicles/DAF_XF_105/DAF_XF_105.bus"   # [P] relative to the OMSI install
fingerprint = "sha256:…"                 # [P] hash of base .bus, model.cfg, scripts (see §5)

[audio]
sound_cfg = "sound.cfg"                  # [P] replaces the [sound] entry of the base .bus

[scripts]
script_set = "my_engine_set"             # [P] a directory of .osc files, replaces [script]
const_overrides = { engine_max_rpm = 2400 }   # [P] keys must exist in the base constfile

[mass]
mass_tonnes = 11.5                       # [P] replaces BusManifest.mass_tonnes (t)

[[mesh_overrides]]                       # [P] one table per replaced mesh
target_mesh = "bus_body.o3d"             # [P] mesh_stem key; index for duplicates (see §4)
target_index = 0                         # [P] optional, for a repeated mesh
new_mesh = "bus_body_long.o3d"           # [P] file in the profile's own folder or the catalogue
translation = [0.0, 0.0, 0.0]            # [P] metres, model space
rotation = [0.0, 0.0, 0.0]               # [P] degrees, XYZ Euler
scale = [1.0, 1.0, 1.0]                  # [P] per axis, must be > 0
```

Field table:

| Field | Type | Default | Unit | Status |
| :--- | :--- | :--- | :--- | :--- |
| `profile_format` | integer | required | — | [P] |
| `base.vehicle_path` | string | required | path | [P]; the loader already takes a `.bus` path [K] |
| `base.fingerprint` | string | required | hash | [P] |
| `audio.sound_cfg` | string | base value | path | [P]; `sound_cfg` field exists [K] |
| `scripts.script_set` | string | base value | directory | [P]; `scripts` list exists [K] |
| `scripts.const_overrides` | table of number | none | constfile units | [P]; constfile format exists [K] |
| `mass.mass_tonnes` | float | base value | t | [P]; field exists [K] |
| `mesh_overrides[].target_mesh` | string | required | mesh stem | [P]; `mesh_stem` exists [K] |
| `mesh_overrides[].target_index` | integer | 0 | — | [P] |
| `mesh_overrides[].new_mesh` | string | required | path | [P] |
| `mesh_overrides[].translation / rotation / scale` | float × 3 | 0 / 0 / 1 | m / deg / factor | [P]; no code |

**Not proposed in this version:** axle, spring and brake fields. `spring_rate`, `damping` and `max_force` are parsed [K] but nothing consumes them, so overriding them would change nothing. They wait for the physics owner (M-0073 is cited in the [route](vehicle-scripts-route.md) for per-wheel suspension).

### Worked examples (on paper)

- **Override kind `const_overrides`:** `engine_max_rpm = 2400` is valid only if the base constfile already defines that name. Adding a new name is an error, not a silent addition.
- **Override kind `mesh_overrides`:** `target_mesh = "bus_body.o3d"` with no `target_index` replaces the first occurrence. A second occurrence needs `target_index = 1`.

Validation severities (block / warn / info) and the three real vehicle pairs are A2.

## 4. Load sequence (proposal)

1. **Select.** A profile is shown in the vehicle list as a derived entry. Its repaints and equipment options come from the base. [P]
2. **Parse the profile.** TOML parse, then schema check (`profile_format`, required fields, types, `scale > 0`). A failure stops here. The base vehicle is not touched.
3. **Check the fingerprint.** Hash the base files. A mismatch with `base.fingerprint` is a warning, and the profile still loads with the new base. [P]
4. **Load the base.** The existing `read_vehicle_files` runs unchanged on the base `.bus` and returns the `BusManifest` and `ModelConfigRecord`. [K]
5. **Patch in memory.** Replace the manifest fields (`sound_cfg`, scripts, mass) and the constfile values, then the mesh list. The base files on disk are not modified. [P]
6. **Spawn.** The existing `load_player_vehicle` path runs on the patched values. [K for the path, P for the patch]

Precedence: **profile over base**, field by field. A field absent from the profile keeps the base value. Mesh overrides apply in file order.

**Invalid file.** Parse and schema errors reject the profile with the file path and the line or key, the same way `read_vehicle_files` reports a bad `.bus` today (it returns an error string with the path). [K for the reporting pattern, P for the rejection.] The base vehicle still loads. Nothing is written to the profile. A profile that fails schema validation can not be saved; a failure in the runtime patch falls back to the base vehicle with a logged warning. [P]

## 5. Open questions for the owner (❓)

1. **Chains.** Is a profile of a profile forbidden in the first version? (The milestone says no chains; confirm.)
2. **Base change.** When the fingerprint differs, should the profile load with a warning (proposed) or be refused?
3. **Component swaps.** [OPTS-052](../../planning/issues/tasks/OPTS-052-vehicle-component-swaps.md) moved to [M-0169](../roadmap/phase-18/M-0169.md). Confirm that this schema does not carry swap fields.
4. **Mesh addressing.** Is `target_mesh` plus `target_index` enough, or should it use the `model.cfg` path?
5. **Physics fields.** Which axle and brake fields should become overridable, and who owns the physics side (no consumer exists yet)?
6. **Engine limits.** Should `max_rpm` come from the constfile (as proposed) or from a new engine file? No file in the code sets it today.
7. **Scope of `script_set`.** Does a profile replace the whole script set or add to it? Script-set swaps across vehicle generations (the `ST*` script texture sets) are unresolved.
