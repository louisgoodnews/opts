# ADR-0061: Design VBL as a Complete Language: Behaviours, Instances, a Standard Library and a Legacy Layer

| Metadata | Value |
| :--- | :--- |
| **ADR ID** | 0061 |
| **Status** | 🟡 Proposed |
| **Date** | 2026-12-31 |
| **Deciders** | Project lead |
| **Supersedes** | None. If accepted, it widens decisions D4 and D7 of the [scripting strategy](../../dev/research/opts-scripting/219-strategy.md) and the VBL stages of the [native pack strategy](../../dev/research/native-packs-and-vbl-strategy-2026-12-29.md) (see "What changes") |
| **Superseded by** | None |
| **Builds on** | [ADR-0002](0002-clean-room-policy.md), [ADR-0014](0014-data-model-separation.md), [ADR-0059](0059-native-formats-read-only-omsi.md) |
| **Milestone** | [M-0208](../roadmap/phase-23/M-0208.md) |

All VBL code on this page illustrates the design. The syntax is not final, and none of it compiles today unless the page says so.

---

## 📌 Context

VBL is meant to script nearly all OPTS content: vehicles, people, objects. What exists on 2026-12-31 is much smaller:

- The `opts-vbl` parser accepts one form, `vehicle <Name> { params { ... } acoustics { ... } }`.
- The generated logic is one fixed formula. It uses `mass`, `power` and `regen`; every other parameter is ignored without a message (`crates/opts-vbl/src/lower.rs`).
- VBL is turned into `opts-script-lang` source text, which is then parsed and checked again.
- `opts-script-lang` has `let`, `if`, `while`, calls and two handlers (`spawn`, `tick`) for three kinds (`vehicle`, `person`, `object`). It has no user functions, modules, state machines, curves or events between parts.
- Each runtime instance owns its compiled program (`Runtime::new(program, entity, budget)`).

The project lead set these requirements on 2026-12-31:

1. An object is separate from its behaviour, through an "instance of" idea.
2. A single instance may differ from its type in behaviour, not only in values.
3. VBL must exceed the complexity that OMSI scripts offer, and offer a hands-off way in parallel.
4. VBL is to be thought of as a complete new language, with a standard library, OPTS functions and a legacy layer that translates `.osc` into `.vbl`. It may become a project of its own.

---

## 🎯 Decision

**We will design VBL as a complete language that composes behaviours into types, lets a single instance deviate from its type, and runs on the existing OPTS script VM.**

### 1. Three building blocks

| Block | Question | Example |
| :--- | :--- | :--- |
| `behaviour` | What does it do? | a door drive, a waiting passenger |
| `vehicle`, `object`, `person` (a *type*) | What is it made of? | a bus with three doors |
| `instance of` | Which one is it? | car 1520 |

A behaviour declares its surface: `params` (values with units), `needs` (inputs), `exposes` (outputs) and `emits` / `on` (events). Behaviours read and write each other only through that surface. An unconnected `needs` is a compile error.

Types are composed from behaviours. **There is no inheritance**, and there is no test for a concrete type (`x instanceof Bus`): code asks for a capability ("has a door"), not for a type.

### 2. An instance may deviate in three steps

| Step | Meaning | What stays connected to the type |
| :--- | :--- | :--- |
| **Set** | another value | everything else |
| **Wrap** | the original runs, something is added around a port (delay, scale, clamp, noise, fault) | the original behaviour, including later improvements |
| **Replace** | another behaviour with a compatible surface | the rest of the vehicle |

- Every part has a stable path, such as `door_2.right_leaf`. An instance can address any part, including one whose author did not foresee it.
- A path or port that no longer exists in the type is a compile error. A deviation is never dropped silently.
- The order is fixed: type, then set, then replace, then wrap, in source order.

### 3. One language, three levels

| Level | The author writes | OPTS supplies |
| :--- | :--- | :--- |
| **Hands-off** | a type, a year, a condition | everything else, from the standard library |
| **Adjusted** | single values and deviations | the rest |
| **Full control** | own behaviours: tick logic, state machines, curves, events | the execution |

The level is chosen **per part**, not per vehicle. Hands-off is not a second system: it expands to ordinary VBL that the author can display and continue from. Generated deviations ("condition: worn") come from a seed derived from the instance identity, so a vehicle has the same quirks in every run.

### 4. The language must be able to express

State machines with timers; curves and tables; events between parts; text for displays and ticket machines; sound triggers; functions and modules; arrays of parts (`doors[1..3]`); units on every physical value. Each feature is accepted against a named need, taken from the documented behaviour of OMSI scripts or from a native pack, not for completeness.

### 5. Libraries

| Layer | Content | May depend on |
| :--- | :--- | :--- |
| `std` | units, maths, curves, timers, filters, state helpers, seeded random; no simulator knowledge | nothing |
| `opts` | the host functions: world, time, weather, traffic, passengers, sound, displays; versioned, permitted per kind of script | `std` |
| `transit` | doors, brakes, traction, wipers, climate, displays, waiting and boarding | `std`, `opts` |
| `legacy` | helpers that reproduce OMSI semantics for translated scripts | `std`, `opts` |

New native content does not use `legacy`; the compiler warns when it does.

### 6. Compiler and runtime

- The path is source, syntax tree, checked typed intermediate form, VM bytecode. The detour through generated script text ends.
- The VM stays: pure Rust, count-based budget, single-threaded and deterministic (D1, D3, D7).
- Instances of one type share one program. An instance stores its state and its deviations; only a replaced part adds code.
- Unknown names, unused parameters and unit errors are reported with their source position.

### 7. Legacy layer: `.osc` to `.vbl`

- OPTS already compiles `.osc` for its script VM, from its own specification ([script VM](../architecture/script-vm.md), [`.osc`](../formats/text/vehicles/osc.md)). The translator starts from that compiled form, not from a second `.osc` parser.
- **Stage 1, faithful:** the output behaves the same and uses `legacy` helpers. It may read poorly.
- **Stage 2, lifted:** recognised patterns (timers, switches, door drives) become `transit` behaviours. What is not recognised stays faithful and is marked.
- **Proof:** the same inputs run through the `.osc` VM and the translated script, and the outputs are compared tick by tick. A difference is a failed translation, reported per script. "It looks right" is not evidence.
- Translation is optional. Unmodified OMSI vehicles keep running on the `.osc` VM.

**Clean-room limits ([ADR-0002](0002-clean-room-policy.md)).** A translated script is derived from its original, and the rights of the original author continue to apply. Therefore:

- The tool runs on the user's machine, on files the user owns. The output stays there and is marked as derived.
- OPTS never ships, commits or uploads translated scripts, and `std`, `opts` and `transit` are never built from translator output.
- Tests in the repository use `.osc` fixtures written by the project.
- Before a function to share translated scripts is considered, the legal question goes to a lawyer, as ADR-0002 already requires for distribution.

### 8. A separate project, but not yet

VBL lives in this repository in crates that know nothing of Bevy, `opts-game` or OMSI; the host functions reach it through an interface, and the legacy translator is a crate of its own. It moves to its own repository when all three hold:

1. a second consumer exists, for example the vehicle building tools;
2. the host interface has been stable for two OPTS releases;
3. the language has a written specification and a conformance test suite that does not need OPTS.

---

## ✅ Worked example and acceptance: car 1520

The operator, the type and the car are fictional.

```text
use transit.doors.SwingDoor

vehicle Musterbus_18 {
    params { mass: 17000 kg }
    door_1: instance of SwingDoor { open_time: 2.1 s }
    door_2: instance of SwingDoor { open_time: 2.1 s }
    door_3: instance of SwingDoor { open_time: 2.1 s }
}

// Adjusted: one known quirk.
instance of Musterbus_18 "1520" {
    door_2.right_leaf.open: delayed by 0.4 s
}

// Hands-off: no line of behaviour.
instance of Musterbus_18 "1521" {
    year: 2019
    condition: good
}
```

The concept is accepted when a headless test shows all of this:

| # | Criterion |
| :--- | :--- |
| A1 | On 1520, the right leaf of door 2 starts 0.4 s after the left leaf, within one simulation tick. Doors 1 and 3 and the left leaf match a car without deviations tick by tick. |
| A2 | 1521 opens and closes all three doors, although its source contains no behaviour. |
| A3 | When `open_time` of the type changes, both cars follow, and 1520 keeps its delay. |
| A4 | When `right_leaf` is renamed in the type, 1520 fails to compile, and the error names the path and the source line. |
| A5 | `SwingDoor` runs unchanged in an `object`, a platform door. |
| A6 | Two runs, and a run continued from a saved state in the middle of the delay, give identical outputs. |
| A7 | 100 cars of the type hold one compiled program; the test counts programs. |
| A8 | A project-written `.osc` door fixture, translated to VBL, gives the same outputs as in the `.osc` VM over the recorded inputs. |

---

## 🧠 Rationale

- **Composition over inheritance.** Vehicles combine independent parts, and the same door belongs in a bus and on a platform. This also matches an entity-component engine.
- **Wrap is the core.** A quirk written as a wrapper states only what is different. A copied script loses every later fix to the type.
- **Levels in one language.** Two systems would drift apart, and an author who outgrows the simple one would start again.
- **Keep the VM.** Budget, determinism and faults are solved there, and a second runtime would double the replay and save problem.

## 🔀 Alternatives considered

| Alternative | Why not |
| :--- | :--- |
| Instances change values only | Cannot express a fault that the type's author did not foresee |
| Class inheritance | Deep chains; an articulated electric bus has no single natural parent |
| Extend `opts-script-lang` only | It has no declarative level, so it does not give a hands-off way |
| Embed Lua or Rhai | Decided against in D1; no units, no part model |
| A separate repository now | The host interface still changes often; every change would need two coordinated releases |
| Translate `.osc` text line by line | Gives stack code in new clothes, and there is no proof of equal behaviour |

## 🔁 What changes in earlier decisions

- **D4** (fixed set of handlers per kind): behaviours may declare events. Writing only to declared outputs stays.
- **D7** (state resets when a declaration changes): stays for the first slice. State per part path would later allow keeping unaffected parts.
- **Stage D of the native pack strategy** (OMSI vehicles stay on `opts-omsi`): stays the default; the translator is added as an option.
- **Phase 23 note** ("never copies `.osc` syntax, scripts, or text"): stays true for VBL itself and for the repository.

## 🌊 Consequences

**Positive:** content is reusable across vehicles, objects and people; a fleet can have individual cars at little cost; mistakes surface at compile time.

**Negative:** this is a large, long effort: a language, libraries, a translator, documentation and tools. Port and path names become a public interface that needs versions. Wrapping makes it harder to see why a value is what it is, so the tools must show the chain of deviations.

**Risk:** the design grows faster than its proof. The countermeasure is the order below: nothing after step 2 starts before car 1520 runs.

## 🪜 Order of work

1. Language specification: grammar, types, units, evaluation order, paths, events.
2. **Proof: car 1520**, criteria A1 to A7, with one behaviour (a door).
3. `std` and `opts` interface, with versions and permissions.
4. `transit`, checked against the eleven modules of the native pack export.
5. Legacy translator, faithful stage (A8), then lifting.
6. People: waiting, boarding, choosing a seat. This is the test of whether the state machine model holds.
7. Editor and language tools: completion, chain of deviations, conversion from hands-off to source.

Each step becomes its own milestone after this ADR is accepted.

## ❓ Open questions for the project lead

1. **Name.** VBL stands for "Vehicle Behaviour Language" but covers people and objects too. Keep the letters and change the meaning, or rename before content exists?
2. **`opts-script-lang` as a surface.** Recommended: it becomes the internal form, and authors see only VBL. Otherwise the project documents two languages.
3. **Who defines VBL?** A VBL compiler in Python exists in the vehicle building project. Recommended: the specification of step 1 decides, and both compilers pass the same conformance tests.
4. **Clean-room reading of the translator.** Section 7 is the project's technical reading of ADR-0002, not legal advice.

## 🔗 References

- [Native packs and VBL strategy](../../dev/research/native-packs-and-vbl-strategy-2026-12-29.md), [VBL compatibility summary](../../dev/research/vbl-compatibility-2026-12-29.md)
- [Scripting strategy with D1 to D8](../../dev/research/opts-scripting/219-strategy.md)
- [Phase 23](../roadmap/phase-23/README.md)
