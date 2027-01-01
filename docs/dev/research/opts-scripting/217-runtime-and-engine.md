# 217: Scripting runtime and engine integration

| Metadata | Value |
| :--- | :--- |
| **Story** | [OPTS-217](../../../planning/issues/tasks/OPTS-217-research-scripting-runtime-and-engine-integration.md) |
| **Milestone** | [M-0202](../../../src/roadmap/phase-22/M-0202.md) |
| **Date** | 2026-12-25 |
| **Scope** | Research only. No code, no build, no OMSI binary or asset (ADR-0002). |

## Summary

1. OPTS needs a deterministic, bounded, pure-Rust runtime for scripts that run inside `FixedUpdate`; a plain Bevy system per script is not enough.
2. The repository already has such a VM: `opts-sim`'s script VM is Bevy-free, a stack machine with interned names, seeded randomness and a 64-level macro limit. It is the strongest starting point.
3. Among third-party runtimes, Rhai (Apache-2.0 or MIT) fits best: pure Rust, operation-count limits, `no-std` listed. Its determinism is not stated by its own page, so it needs our own test.
4. Wasmtime gives the strongest isolation and fuel-based deterministic metering, but its embedding and script-authoring cost is too high for a user-facing language.
5. Recommendation: an OPTS bytecode VM (derived from `opts-sim`) with a per-tick instruction budget, fed by a read-only snapshot and a deferred command buffer; hot reload swaps validated programs at tick boundaries only.

## Runtimes

Licences marked *verified* were read on the project page. Size and determinism figures are not measured here: no build ran, so every size is *not verified*.

| Name | Licence | Language | Size | Determinism | Sandbox | Embedding cost |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **OPTS VM** (`opts-sim` script VM, extended) | Project code | Rust | Existing crate code, no C, size not measured | Designed in: seeded RNG, fixed-order names, no wall clock (see below) | Own: instruction budget, macro depth 64 | Low: already in the tree, Bevy-free |
| **Rhai** 1.x | Apache-2.0 or MIT, at your choice (*verified*, GitHub page) | Rust | not verified | Not stated on the project page; float paths need our test | Operation limit, call-stack, string-size limits (*names verified*, numbers not verified); immutable engine cannot mutate its environment | Low: pure Rust, `no-std` listed (*verified*) |
| **mlua + Luau** | mlua MIT (*verified*); Luau MIT (*verified* via search result) | Rust bindings over C++ | not verified | Not verified; JIT backend is an option that may differ | Luau sandbox mode and interrupt handler (*verified* on mlua page for sandbox; interrupt from Luau docs search) | Medium: C++ build (vendored feature) |
| **mlua + Lua 5.4 / LuaJIT** | MIT (*verified*) | Rust bindings over C | not verified | LuaJIT not bit-stable across platforms, assumed; not verified | Needs own hook; no built-in sandbox outside Luau | Medium: C build |
| **piccolo** | Listed as CC0-1.0 / MIT (*search result only*) | Pure Rust | not verified | Fuel per `Executor::step`, stackless (*search result*) | Fuel stepping; pre-1.0, API breaks expected | Low, but immature |
| **Rune** | Apache-2.0 or MIT (*search result*) | Rust | not verified | Multithreaded execution is listed, which conflicts with rule 1 unless disabled | Not verified | Low to medium; MSRV 1.88 |
| **Wasmtime** (WebAssembly guests) | Apache-2.0 (*verified*, README) | Rust host, guest in any language that compiles to Wasm | Large, not verified | Fuel metering is deterministic; epoch interruption is not (*docs page not fetched; search result*) | Strongest: linear memory, no host access except imports | High: heavy crate, script authors need a compile step |

Not checked: Lua variants beyond the above, Python, JavaScript engines (QuickJS, Boa), and Starlark. They are not included because the first slice needs a small deterministic core, and each adds a large runtime.

## Integration with the ECS and the fixed tick

The rules in [determinism-replays.md](../../../src/architecture/determinism-replays.md) apply directly: simulation state depends only on fixed steps and inputs, iteration that changes results is in a fixed order, and every random draw comes from a seeded generator.

**Where scripts run.** Scripts run in `FixedUpdate`, in one system set, after the physics step, as `VehicleScriptPlugin` already does (`crates/opts-bevy/src/vehicle_script.rs`, `vehicle_sim/plugin.rs`). They never run in `Update` or in rendering. Bevy runs `FixedUpdate` zero or more times per frame to catch up (*Bevy cheatbook, search result*), so a script's effect depends on the step count, not on frame timing. This matches rule 1.

**What a script may read.** Only a read-only view that the host builds at the start of the set:

* the fixed step index and the fixed step length (never wall-clock time or `Res<Time>` of the real clock);
* the component values the script declares in its manifest (for example a vehicle's speed, throttle, brake), copied in fixed id order;
* the script's own state and its seeded generator.

**What a script may write.** Scripts do not touch ECS components directly. They append commands (set a declared output, raise an event, spawn or despawn a declared entity kind) to a command buffer. The host applies that buffer after all scripts in the set have run, sorted by (script id, entity id, command index). This is the snapshot-then-commit shape that N2 (OPTS-166) also needs, and it makes the result independent of the order Bevy schedules scripts.

**Parallelism.** Scripts run on one thread in this design. Rayon inside `FixedUpdate` is not allowed (rule 5), and a single-threaded VM avoids that question for the first slice. If parallel scripts are wanted later, the reduction must meet section 2 of the rules and pass the bit-equality test with 1, 2, 4 and 8 workers first.

**Floats.** Scripts use the same `f64` path as the reference simulation. A script float operation that is reordered by a fast path is a float-rule change and needs owner approval (rule 4). The VM must not use fused multiply-add unless the host writes `mul_add`.

**Test.** Add a script bit-equality test beside `crates/opts-traffic/tests/determinism_baseline.rs`: the same script set, the same seed and the same inputs produce the same state hash on 1 worker and across repeated runs. This test does not exist yet; the rules page lists it as a gap for vehicle simulation.

## Limits

| Limit | Proposal | Basis |
| :--- | :--- | :--- |
| Time | Instruction budget per script per step, counted by the VM, not by a clock. Exceeding it stops that script for the step and reports a diagnostic; the state is not committed for that script. | Count-based budgets are reproducible; Rhai's operation counter and piccolo's fuel are the same idea (*search results*). Wasmtime fuel is the deterministic form of this (*search result*). |
| Memory | Caps on string length, array and map length, and total arena bytes per script. | Rhai names string-size limits (*verified*); array and map caps are not verified for Rhai, so they are an OPTS choice. |
| Calls | Maximum call depth (the existing macro depth of 64 is a starting point); maximum host calls per step; no recursion without a depth check. | The existing VM uses 64 for macros (`docs/src/architecture/script-vm.md`). |
| Spawns and events | A per-step cap on spawned entities and emitted events, so one script cannot flood the tick. | Matches the spawn budget idea in rule 2. |
| Wall clock | None. The host may measure real time for a warning only, never for control flow. | Rule 1. |

The budget numbers are not measured. They should be set after the first slice runs the VM on real scripts (the current vehicle corpus runs at a median of 80 µs per frame, per `script-vm.md`).

## Hot reload

[hot-reload.md](../../../src/architecture/hot-reload.md) already defines the pattern for OMSI files: debounce, validate first, apply on the main thread, and roll back on error. Apply it to scripts:

1. Watch the script folder (the existing watcher covers this; no new watcher).
2. Parse and compile the changed script into a new program on a task-pool thread. Nothing running changes yet.
3. On success, swap the program at the next fixed-step boundary, never inside a step.
4. On failure, keep the old program running and raise `ReloadFailed` with the file and the line.
5. Script state is kept only if the new program declares the same state fields. Otherwise the instance is reset to `{init}`, and that is shown to the user.

Rust code is out of scope, as in the existing page. Rune claims hot reloading (*search result*), but it is not a reason to choose it, since its own threading model conflicts with rule 1.

## Recommendation

**Build an OPTS bytecode VM in pure Rust, derived from the existing `opts-sim` script VM, with an instruction budget per step, a read-only snapshot in and a sorted command buffer out, and hot reload at step boundaries.** Use Rhai only as a fast prototype if the owner wants a working language before the VM is finished; its determinism must be shown by our own test first.

Reasons:

* The repository already has a deterministic, Bevy-free VM with interned names and seeded randomness. Reusing it avoids a third-party determinism question.
* Every third-party option here either needs C (mlua, Luau), a compile step for authors (Wasmtime), or has a determinism claim we could not verify (Rhai, piccolo, Rune).
* The budget and the command buffer are ours to define, so the limits in section 3 can be enforced exactly.

## Owner decisions

1. **Own VM or third-party runtime?** Recommendation: own VM. Option: Rhai as a prototype, or Luau if the language is Lua-like (OPTS-216 decides the syntax first).
2. **Instruction budget per script per step.** Recommendation: set it from measurements of the first slice; no number is fixed now.
3. **Script write set.** Which components may a script change? Recommendation: declared outputs only, in the manifest.
4. **Parallel scripts later?** Recommendation: no, not in the first slice; revisit only with the section 2 test.
5. **Hot reload of script state.** Recommendation: reset to `{init}` when the declared state changes; show it to the user.

## What I could not verify

* No build ran (rule: no cargo here), so no crate size, compile time or binary cost is measured for any runtime.
* Rhai's determinism for floats and its array and map limits: the Rhai book (`rhai.rs`) could not be fetched (host did not resolve), and the GitHub page does not state them.
* Wasmtime's determinism guidance and licence file: `docs.wasmtime.dev` did not resolve; the licence comes from the GitHub README only.
* piccolo's licence (two listings, not the file) and its maturity; Rune's threading model.
* Luau's interrupt API and memory limits in the mlua binding: the mlua page does not cover them.
* Bevy 0.20 changes to `FixedUpdate` and `Time<Fixed>`: search results covered Bevy 0.13 to 0.18 only.
* Whether the existing `opts-sim` VM is bit-stable across platforms. The rules page (section 7) says bit identity across platforms is not claimed.

## Sources

Read on 2026-12-25 unless stated.

* mlua repository and licence: https://github.com/mlua-rs/mlua (fetched 2026-12-25); crate listing https://docs.rs/crate/mlua/0.12.3 (search result)
* Rhai repository and licence: https://github.com/rhaiscript/rhai (fetched 2026-12-25)
* Rhai operation limit (search result only): https://rhai.rs/book/safety/max-operations.html (page not fetched: host did not resolve)
* Wasmtime repository and licence: https://github.com/bytecodealliance/wasmtime (fetched 2026-12-25)
* Wasmtime deterministic execution (search result only): https://docs.wasmtime.dev/examples-deterministic-wasm-execution.html (page not fetched: host did not resolve)
* Wasmtime interruption (search result): https://docs.wasmtime.dev/examples-interrupting-wasm.html
* Luau sandbox and licence (search result): https://luau.org/sandbox ; https://github.com/axstin/luau
* piccolo repository (search result): https://github.com/kyren/piccolo
* Rune repository (search result): https://github.com/rune-rs/rune
* Bevy fixed timestep (search result, older Bevy): https://bevy-cheatbook.github.io/fundamentals/fixed-timestep.html
* Hot-lib-reloader (search result, Bevy caveats): https://github.com/rksm/hot-lib-reloader-rs
* Repository pages read: `docs/src/architecture/determinism-replays.md`, `docs/src/architecture/hot-reload.md`, `docs/src/architecture/script-vm.md`, `docs/src/roadmap/phase-20/M-0184.md`, `docs/src/roadmap/phase-22/M-0202.md`, `docs/dev/issues/OPTS-217-research-scripting-runtime-and-engine-integration.md`; code: `crates/opts-game/src/app.rs`, `Cargo.toml` (Bevy 0.20).
