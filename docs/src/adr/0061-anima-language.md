# ADR-0061: Anima, One Language for All OPTS Content

| Metadata | Value |
| :--- | :--- |
| **ADR ID** | 0061 |
| **Status** | ✅ Accepted 2026-12-31 by the project lead (fourth draft) |
| **Date** | 2026-12-31 |
| **Deciders** | Project lead |
| **Supersedes** | None. It widens decisions D4 and D7 of the [scripting strategy](../../dev/research/opts-scripting/219-strategy.md) and the VBL stages of the [native pack strategy](../../dev/research/native-packs-and-vbl-strategy-2026-12-29.md) (see "What changes") |
| **Superseded by** | None |
| **Builds on** | [ADR-0002](0002-clean-room-policy.md), [ADR-0014](0014-data-model-separation.md), [ADR-0059](0059-native-formats-read-only-omsi.md) |
| **Research** | [What modern languages offer Anima](../../dev/research/opts-scripting/252-modern-language-survey.md) |
| **Milestone** | [M-0208](../roadmap/phase-23/M-0208.md) |

Anima is the name of the language; its files end in `.anima`. "VBL" on this page means the vehicle format that exists today and that Anima replaces.

All Anima code on this page illustrates the design. The syntax is not final, and none of it compiles today.

---

## 📌 Context

What exists on 2026-12-31 is small:

- The `opts-vbl` parser accepts one form, `vehicle <Name> { params { ... } acoustics { ... } }`.
- The generated logic is one fixed formula. It uses `mass`, `power` and `regen`; every other parameter is ignored without a message (`crates/opts-vbl/src/lower.rs`).
- VBL is turned into `opts-script-lang` source text, which is then parsed and checked again.
- Equipment options are OMSI script variables that a repaint sets by name; native content has nothing comparable.
- `opts-script-lang` has `let`, `if`, `while`, calls and two handlers (`spawn`, `tick`) for three kinds (`vehicle`, `person`, `object`). It has no user functions, modules, state machines, curves or events between parts.
- Each runtime instance owns its compiled program (`Runtime::new(program, entity, budget)`).

The project lead set these requirements on 2026-12-31:

1. An object (like a struct) is separate from its implementation (like an `impl`). The implementation is the **generalised default behaviour** of the object.
2. An **instance** is the specific thing. It may differ in values, in behaviour, and in the type of its parts: the driver's door of one car may be an outward sliding door instead of an inward swinging door, and one leaf of it may open late.
3. A struct is immutable and has getters only. An `impl` may be mutable. The instance decides last whether it can be changed. Getters and setters are implicit.
4. Loading goes from the general to the specific: struct, `impl`, instance. Modules of an instance switch equipment, as set-vars do in OMSI content.
5. Anima covers **all content OPTS supports now and later**: weather, terraforming, whole vehicles and their parts, people, animals, sound emitters, traffic lights, right of way. Every new OPTS feature must extend the language.
6. It must exceed what OMSI scripts can express, and offer a hands-off way in parallel.
7. It has a standard library, OPTS functions, and a legacy layer that translates `.osc` into `.anima`. It may become a project of its own.
8. It is statically typed, light and fast, and simple to write, although what it describes is complex. Every return is a result that the caller can ask for errors.
9. Scripts can say where a part sits, so that this is not fixed in the 3D model.
10. Modern languages are to be used as a source of ideas, and AI agents will write scripts or help to write them.

---

## 🎯 Decision

**We will design Anima as a complete, statically typed language in which a struct says what a thing is, a trait says what it can do, an `impl` gives its default behaviour, and an instance is one specific thing that may deviate from all of it. Every content domain of OPTS is reached through this one model.**

### 1. The object model

| Element | Question | Example |
| :--- | :--- | :--- |
| `struct` | What is it, and what does it consist of? | a door with an opening time and two leaves |
| `trait` | What can it do? Which operations does it offer? | everything that is a door can `open()` and `close()` |
| `impl` | How does it do that by default? | the general door behaviour |
| `variant` | Which named version of a type is it? | the four-door version |
| `instance` | Which specific thing is it? | car 1520 |

```text
trait Door {
    out position: 0..1
    sequence open()          // takes several ticks
    sequence close()
}

struct SwingDoor {
    open_time: s = 2.1 s         // definition
    left_leaf:  Leaf = new Leaf {}   // each leaf has its own state
    right_leaf: Leaf = new Leaf {}
}

impl mut Door for SwingDoor {
    out position = (self.left_leaf.position + self.right_leaf.position) / 2

    sequence open() {
        all {
            self.left_leaf.move_to(1)
            self.right_leaf.move_to(1)
        }
    }
    sequence close() {
        all {
            self.left_leaf.move_to(0)
            self.right_leaf.move_to(0)
        }
    }
}

struct Musterbus_18 {
    mass: kg = 17000 kg
    driver_door: Door = new SwingDoor {}     // a slot: anything with the trait fits
    door_2:      Door = new SwingDoor {}
    door_3:      Door = new SwingDoor {}
}
```

- **A part slot names a trait, not a struct.** This is what lets an instance install another kind of door. The compiler checks that the replacement has the trait.
- **No inheritance between structs.** Shared behaviour comes from traits with defaults, shared construction from parts, and versions from `variant`.
- Code may ask "is this a `Door`?", but not "is this a `SwingDoor`?". Code that asks for a concrete struct breaks as soon as an instance installs another one.

### 2. Instances

```text
instance "1520" = new Musterbus_18 {
    mass: 17250 kg                                      // another value
    driver_door: new OutwardSlidingDoor { open_time: 1.8 s }   // another type
    door_2.left_leaf.move_to: delayed by 0.3 s          // the default, plus a quirk
}

impl mut Door for "1520".door_3 {                       // behaviour of this car only
    sequence open() {
        wait 1 s
        try default.open()
    }
}
```

| Step | Meaning | What stays connected to the type |
| :--- | :--- | :--- |
| **Set** | another value | everything else |
| **Install** | another struct in a slot | the rest of the vehicle |
| **Wrap** | the default runs, something is added (delay, scale, limit, noise, fault) | the default, including later improvements |
| **Own `impl`** | operations written for this instance; `default.` calls the general version | every operation that is not written |

- Every part has a stable path (`door_2.left_leaf`). An instance can address any part, including one whose author did not foresee it.
- A path that no longer exists is a compile error. A deviation is never dropped silently.
- **One order decides:** struct, `impl`, variant, fleet, instance; the later one wins. A module counts for the level that it names behind `of`. Two changes of the same rank to the same path, for example from two packs, are an error that names both. The tools can show the chain for every value.

### 3. From the general to the specific: loading and the default instance

Loading always runs from top to bottom:

1. the **struct**: what the thing is;
2. its **`impl`**: how such a thing behaves in general;
3. the **instance**: what is special about this one, with its options and modules.

What appears in OPTS is always an instance:

| What the player or the map asks for | What is loaded |
| :--- | :--- |
| A repaint that names an instance | that instance |
| A type, without a specific one | the `default instance` of the type, if one is defined |
| The same, and no default instance exists | struct and `impl` alone: the general behaviour |

A repaint may name an instance and set its options; it contains no behaviour. The rule holds for everything that can be placed: vehicles, people, animals, objects, sound emitters.

### 4. Options and modules: equipment that is there or not

OMSI repaints switch equipment with `[setvar]` lines, for example whether a bus has an air conditioning unit on its roof ([setvars](../formats/text/vehicles/setvars.md)). Here this becomes a typed **option** and a **module** that reacts to it.

```text
struct Musterbus_18 {
    option roof_climate: bool = false
    roof_unit: Optional<RoofClimateUnit> = none   // the slot; omit needs an Optional slot (part 2, A230)
}

module roof_climate of Musterbus_18 {
    switch roof_climate {
        true  => install roof_unit = new RoofClimateUnit { cooling: 32 kW } at roof_front
        false => omit roof_unit
    }
}
```

- `module ... of` names a type, a fleet or an instance; the more specific module of the same name wins. The options of a type thus also work for cars without a name.
- **`omit` and `hide` are different.** `omit`: the part is not loaded; it has no weight, draws no power and makes no sound. `hide`: it is there and works, but is not drawn.
- Options have a type and a list of permitted values, and `switch` must cover all of them. A misspelt option name is a compile error.
- Options are read while loading. Changing one later needs a `mut` instance and takes effect at the next tick.
- The legacy translator turns `[setvar]` lines into options and the switches in the scripts into modules, where it recognises them.

### 5. Mutability, getters and setters

| Element | Written as | Meaning |
| :--- | :--- | :--- |
| Struct | `struct` | always immutable: getters only, no setters |
| Implementation | `impl` | operations that only read, for example a sign |
| | `impl mut` | operations may change the thing, and setters exist |
| Instance | `new` | nothing about it can be changed from outside, **even if its `impl` is `mut`** |
| | `new mut` | it can be changed through the operations and setters of its `impl mut` |

**The instance has the last word.** An AI bus is created with `new` and stays as it was defined. The player's bus or a bus in the editor is created with `new mut`. `new mut` without an `impl mut` is a compile error. There is no word `immut`: leaving out `mut` is the only form ([part 1, section 1.10](../anima/01-types-and-objects.md)).

One distinction is needed, because an immutable AI bus must still drive and open its doors:

| | Example | On an immutable instance |
| :--- | :--- | :--- |
| **Definition** | mass, installed door, opening time, options | fixed |
| **State** | speed, door position, air pressure | changes, but only through the thing's own `impl mut` |

- No foreign code writes state, whether the instance is `mut` or not. Whoever wants the door open calls `open()`; nobody sets `position = 1`. This keeps saves and replays repeatable, and "why did this door open" always has one answer.
- Getters and setters are implicit and can be written out, for example to check or compute a value. Units and ranges are checked in either case.
- A change from outside takes effect at the next tick, so the order in which scripts run cannot change the result.
- A thing with a plain `impl` has no state and needs no tick, which makes thousands of signs and trees cheap.

### 6. Three levels in one language

| Level | The author writes | OPTS supplies |
| :--- | :--- | :--- |
| **Hands-off** | a type, a year, a condition | everything else, from the libraries |
| **Adjusted** | values, other parts, quirks | the rest |
| **Full control** | own structs, traits and implementations | the execution |

The level is chosen **per part**. Hands-off is not a second system: it expands to ordinary Anima that the author can display and continue from. Generated quirks ("condition: worn") come from a seed derived from the identity of the instance, so a car has the same quirks in every run.

### 7. One model, all domains

Not everything in the world runs at the same time or has the same owner. Anima has three **phases**:

| Phase | When | Used for |
| :--- | :--- | :--- |
| `build` | in the editor or while loading; the result is stored | terraforming, placement, map generation, generated quirks |
| `tick` | fixed simulation steps, under a budget | doors, pneumatics, walking, signal programs |
| `event` | when something happens | speech, ticket printing, faults |

Domains and what Anima describes in them. The last column names existing crates that are candidates for the connection; the interfaces themselves do not exist yet.

| Domain | Anima describes | Mostly in | Near to |
| :--- | :--- | :--- | :--- |
| Weather | courses, fronts, transitions, reactions | `tick`, `event` | `opts-omsi-weather`, `opts-traffic-weather` |
| Terrain | shaping, embankments, cuttings, planting rules | `build` | `opts-terrain-core` |
| Vehicles | composition, driving behaviour, articulation limits, gears | `tick` | `opts-sim`, `opts-vehicle-traits` |
| Vehicle parts | compressed air, brakes, suspension, light, heating, climate, ticket printer, displays | `tick`, `event` | `opts-sim`, `opts-audio-curves` |
| People | walking speed, habits, what they say, when and how often | `tick`, `event` | `opts-sim-passengers`, `opts-sim-pedestrian` |
| Traffic lights | programs, requests, priority for public transport | `tick` | `opts-signals` |
| Right of way | rules per country and junction | `event` | `opts-traffic` |
| Objects | platform doors, barriers, station displays, depot equipment | `tick`, `event` | `opts-script-lang` (`object`) |

Four forms carry most of this and belong to the language, because plain `if` chains become unreadable here:

```text
// Sequence: runs over several ticks and can be saved in the middle.
sequence depart() {
    ask self.close_doors() within 6 s {
        ok       => self.release_brake()
        error(e) => self.report(e)
    }
}

// Rules: data with a priority, not code spread over many places.
rules RightOfWay(junction: Junction, approach: Approach) -> Decision {
    rule signal    priority 30 when junction.has_signal() { Follow(Ref(junction.signal)) }
    rule sign      priority 20 when approach.has_sign()   { Follow(Ref(approach.sign)) }
    rule from_right priority 10 when always               { YieldTo(Ref(approach.right)) }
}

// Speech: situation, frequency, variety. Texts are keys, so they can be translated.
speech WaitingPassenger(bus: Ref<Bus>) {
    when bus.delay > 5 min, at most once per 4 min, chance 30 % { say one_of(late_1, late_2) }
    when weather.rain(at: self.place) > 0.5, at most once per 10 min { say one_of(rain_1) }
}

// Terrain: build phase, repeatable from its seed.
build fn embankment(line: Path, height: m) { terrain.raise(line, height: height, slope: 1 / 1.5) }
```

- **State machines** with exhaustive `switch` cover everything with clear states: ticket printers, signal programs, a person who waits, boards and sits.
- **Connections** link parts that exchange air, current or heat (`connect compressor.outlet -> tank_1.inlet`). A library solver with fixed steps computes them. Anima has no general equation solver.
- **Shared things have one owner.** There is one weather and one terrain. A script asks the owner through its operations; competing requests are settled by a declared priority.
- **Permissions.** A function that touches the world says so: `fn storm() uses weather.write`. A pack lists what it uses, and a door script cannot change the weather unnoticed.

**What stays in the engine.** Rendering, collision, the tyre and body solver, audio mixing and path finding remain Rust. Anima sets their parameters and connects to them at declared points; it does not replace them. This limit exists for speed and is moved per extension point, when a need is shown.

**Every new feature extends the language.** A new OPTS feature is finished only when the language can control it. The project lead decided this on 2026-12-31; it is item 12 of the Definition of Done in the [board](../../planning/BOARD.md). Until the host interface exists, the interface of a feature is written into the [language coverage register](../../dev/language-coverage.md), so that nothing has to be collected later.

### 8. Where a part sits

The script decides where a part sits. The 3D model supplies the shape and, if its author likes, **named points**; it does not have to fix positions.

```text
struct Musterbus_18 {
    roof_front: Point = body.point("roof_front")                       // a named point of the model
    roof_rear:  Point = body.at(forward: -4.20 m, up: 3.05 m)       // or a place given in the script
}

instance "1520" = new Musterbus_18 {
    roof_climate: true                                    // the unit is installed by the module (section 4)
    roof_unit at roof_front { forward: 0.40 m, up: 0.02 m, turn: 180 deg }
}
```

- Directions have names (`forward`, `right`, `up`, `turn`) and units. Nobody has to know which axis points up in which program.
- The rule of section 2 applies: the struct gives the usual place, an instance may move the part. The place in the script wins over the point in the model.
- A place belongs to the parent. A unit on the rear section of an articulated bus moves with that section.
- The part brings its weight, so moving it also moves the centre of gravity.
- The editor writes back: dragging the unit in the 3D view changes the numbers in the instance.
- A check warns when a part floats, sits inside another one, or leaves the permitted outline.
- **The limit:** a script moves whole parts. An opening in the roof skin or a bent pipe is geometry and needs another mesh, which a `variant` can select.
- `PartSlot` in `opts-model` is the starting point. Today it names an anchor node inside the `.glb` file and has no offset, so the model decides alone.

### 9. Small on the surface

What Anima describes is complex, so writing it must not be. The rule: **one way for each thing, words before symbols, and no feature that only saves characters.**

**Types.** Anima is statically typed and checked completely before anything runs.

| Where | Type | Why |
| :--- | :--- | :--- |
| Fields, options, state, parameters, return values, traits | **must be written** | others read and use them; an error is reported where it was made |
| Local variables | may be left out: `let pause = 0.3 s` is a time | the value next to it already says it; the editor shows the type |
| Local variables without a clear value, such as an empty list | must be written | there is nothing to infer from |

Inference costs nothing while the simulation runs, because it is finished before the script starts. It is also kept cheap for the compiler: it never looks beyond one function, there are no implicit conversions, and overloads do not exist. That is where Swift's checker becomes slow, and Anima leaves it out. A pack may demand written types everywhere (`types: explicit`).

**Results.** Every call gives a result, without anybody writing `Result` in a signature. Traits and public functions list their possible errors behind `fails`, so that a caller knows them even when another part is installed.

```text
ask door_2.open() {                      // deal with both cases
    ok       => log("door 2 is open")
    error(e) => driver.show(e.text())
}

let pressure = tank_1.read() else 0 bar  // use a replacement value
try door_2.open()                        // pass the error on to my caller
fail DoorBlocked { by: "passenger" }     // report an error of my own
```

- The compiler knows which functions can fail. A possible error that is neither asked for, replaced nor passed on is a **compile error**, so none is lost silently.
- A function that cannot fail is used directly. It has no extra cost, and `ask` on it is reported as unnecessary.
- `error` can be split by kind: `error(DoorBlocked) => ...`.
- There are no exceptions and no `null`. A value that may be missing has the type `Optional` and is asked in the same way.

**Control flow.** Four forms, all with braces:

| Form | Notes |
| :--- | :--- |
| `if` / `else` | also gives a value; this replaces the `? :` of other languages |
| `switch` | must cover all cases, does not fall through, can look inside a value |
| `for door in doors`, `for i in 1..3` | the only counting loop; there is no `for (;;)` |
| `while` | under the instruction budget |

**Working together over time.** This is where Anima goes beyond usual script languages:

| Form | Example | Meaning |
| :--- | :--- | :--- |
| Pipe | `bus.doors.pipe(working).pipe(nearest, place: stop)` | read from left to right instead of inside out |
| Sequence | `wait 1 s`, `all { }`, `first { }` | steps that last several ticks; only allowed in a `sequence` |
| Beside | `new Async(self.boot)`, `.execute()`, `.request()` | a sequence that runs while the caller goes on; its result is fetched later |
| Handshake | `ask signal.green(for: Ref(self)) within 20 s { ... }` | one side asks, the other **accepts** or **refuses**, and silence becomes the error `Timeout` |
| Handover | `ask passenger.take(item: give ticket) within 10 s { ... }` | exactly one owner at every moment; after `accept` the giver can no longer use the ticket |

```text
// The other side of the handshake.
impl mut PriorityRequests for TrafficLight {
    on ask green(for vehicle: Ref<Vehicle>) {
        if self.program.can_extend() { accept 12 s } else { refuse BusyJunction }
    }
}
```

Driver and door release, bus and traffic light, two coupling vehicles, passenger and ticket printer: all are handshakes. With one form for them, "the other side never answered" cannot be forgotten.

**Ownership check, light.** Every state has one owner that writes it; everybody else reads or asks (section 5). `give` moves an owner. The compiler checks both. Anima has no lifetimes and no borrow notation as Rust has: the VM manages memory, so authors need not.

**Left out on purpose:** inheritance, operator overloading, macros, exceptions, implicit conversions, default arguments that depend on other arguments, several spellings for one thing.

**Also part of the language:** units on every physical value and value ranges (`0..1`); `enum` with data; generic lists (`List<Door>`); modules, curves and tables; randomness only from named, seeded sources; no access to the wall clock, files or network. A pack names the language **edition** it was written for, so a later edition can change syntax without breaking it. `test "door 2 opens late" { ... }` runs headless.

### 10. Written by people and by AI agents

Much of this content will be written by AI agents or with their help. What helps them also helps people:

- **One way to write it.** One official formatter, no style variants, few special cases.
- **Errors that can be acted on.** Every diagnostic has a stable code, a position and, where possible, a proposed fix, as text and as JSON.
- **A readable interface.** The compiler exports all traits, units, options and permissions as a schema, so an agent does not have to guess names.
- **Fast proof.** `test` blocks run headless and give the same result every time.
- **Bounded damage.** Permissions (`uses`) and the budget apply to agent-written scripts like to all others.

### 11. Libraries

| Layer | Content | May depend on |
| :--- | :--- | :--- |
| `std` | units, maths, curves, timers, filters, seeded random; no simulator knowledge | nothing |
| `opts` | the versioned host interface: `opts.weather`, `opts.terrain`, `opts.traffic`, `opts.people`, `opts.sound`, `opts.display` and more | `std` |
| `transit` | doors, brakes, air, traction, wipers, climate, displays, signals, waiting and boarding | `std`, `opts` |
| `legacy` | helpers that reproduce OMSI semantics for translated scripts | `std`, `opts` |

New native content does not use `legacy`; the compiler warns when it does.

### 12. Compiler and runtime

- **OPTS compiles Anima itself.** Authors ship `.anima` source and need no tool. OPTS checks and compiles it when a pack is loaded and keeps the bytecode; it compiles again only when the source, the compiler or the host interface changes. Saving a file in the editor reloads it.
- **The checker also stands alone.** `anima check` and the editor use the same checker as the game, so there is one answer to "is this correct".
- **No machine code for now.** Bytecode is portable, can be limited by a budget and gives the same result everywhere. Native code is considered only if a measurement shows that the VM is too slow.
- The path is source, syntax tree, checked typed intermediate form, VM bytecode. The detour through generated script text ends.
- The VM stays: pure Rust, count-based budget, single-threaded and deterministic (D1, D3, D7). One point of D7 changes: after a changed script, state that still fits is kept ([part 3](../anima/03-world.md), section 3.8). The budget applies to `tick` and `event`; `build` has its own, larger one.
- Instances of one type share one program. An instance stores its state and its deviations.
- Speed is a requirement with a number, set from measurements in proof 1: time to check and compile a whole vehicle, and instructions per tick for a bus with all systems.
- Unknown names, unused parameters and unit errors are reported with their source position.

### 13. Legacy layer: `.osc` to `.anima`

- OPTS already compiles `.osc` for its script VM, from its own specification ([script VM](../architecture/script-vm.md), [`.osc`](../formats/text/vehicles/osc.md)). The translator starts from that compiled form, not from a second `.osc` parser.
- **Stage 1, faithful:** the output behaves the same and uses `legacy` helpers. It may read poorly.
- **Stage 2, lifted:** recognised patterns (timers, switches, door drives) become `transit` structs. What is not recognised stays faithful and is marked.
- **Proof:** the same inputs run through the `.osc` VM and the translated script, and the outputs are compared tick by tick. A difference is a failed translation, reported per script.
- Translation is optional. Unmodified OMSI vehicles keep running on the `.osc` VM.

**Clean-room limits ([ADR-0002](0002-clean-room-policy.md)).** A translated script is derived from its original, and the rights of the original author continue to apply. Therefore:

- The tool runs on the user's machine, on files the user owns. The output stays there and is marked as derived.
- OPTS never ships, commits or uploads translated scripts, and `std`, `opts` and `transit` are never built from translator output.
- Tests in the repository use `.osc` fixtures written by the project.
- Before a function to share translated scripts is considered, the legal question goes to a lawyer, as ADR-0002 already requires for distribution.

### 14. A separate project, but not yet

Anima lives in this repository in crates that know nothing of Bevy, `opts-game` or OMSI; the host functions reach it through an interface, and the legacy translator is a crate of its own. It moves to its own repository when all three hold:

1. a second consumer exists, for example the vehicle building tools;
2. the host interface has been stable for two OPTS releases;
3. the language has a written specification and a conformance test suite that does not need OPTS.

---

## ✅ Acceptance

All names are fictional. Both proofs are headless tests.

**Proof 1, one car.** Car 1520 as in section 2 (without its own `impl`), and car 1521, which consists of `new Musterbus_18 { year: 2019, condition: good }`.

| # | Criterion |
| :--- | :--- |
| A1 | On 1520, the left leaf of door 2 starts 0.3 s after the right leaf, within one simulation tick. Door 3 matches a car without deviations tick by tick. |
| A2 | The driver's door of 1520 is another struct than that of 1521, and the same calling code opens both. |
| A3 | 1521 opens and closes all three doors, although its source contains no behaviour. |
| A4 | When `open_time` in `SwingDoor` changes, door 2 of both cars follows, and 1520 keeps its delay. |
| A5 | When `left_leaf` is renamed, 1520 fails to compile, and the error names the path and the source line. |
| A6 | Writing `position` from outside is a compile error. So is changing `mass` of a car created with `new`; with `new mut` it works at the next tick. The car created with `new` still opens its doors. |
| A7 | Two runs, and a run continued from a saved state in the middle of the delay, give identical outputs. |
| A8 | 100 cars of the type hold one compiled program; the test counts programs. |
| A9 | With `roof_climate = false`, the unit is not loaded: the car is lighter by its mass and has no such part. With `true` it is there. A misspelt option does not compile. |
| A10 | A repaint that names 1520 loads 1520. Asking for the type loads the default instance if there is one, and otherwise struct and `impl` alone. |
| A11 | `door_2.open()` on a blocked door gives the error `DoorBlocked`. Leaving out both `ask`, `else` and `try` does not compile. |
| A12 | The climate unit sits where the instance puts it, the centre of gravity moves with it, and the `.glb` file is unchanged. |

**Proof 2, not a vehicle.** A stop with a platform door, a traffic light and a waiting person in changing weather.

| # | Criterion |
| :--- | :--- |
| B1 | `SwingDoor` runs unchanged as the platform door. |
| B2 | The traffic light follows a program written in Anima and answers the handshake of a bus: accepted, refused and no answer each lead to their own branch. |
| B3 | The person speaks about the rain only when it rains, and no more often than declared; the same seed gives the same sentences. |
| B4 | Terrain raised in the `build` phase is identical in two runs from the same seed. |
| B5 | A pack whose `pack.toml` does not list `weather.write` and whose script calls a weather operation does not compile (A321). |

**Translator, later.** C1: a project-written `.osc` door fixture, translated to Anima, gives the same outputs as in the `.osc` VM over the recorded inputs.

---

## 🧠 Rationale

- **Struct, trait, impl** is known from Rust, the language of the engine, and separates what the project lead wants separated. The trait is the addition that makes exchangeable parts safe.
- **Wrapping keeps the connection.** A quirk states only what is different. A copied script loses every later fix to the type.
- **The instance decides mutability.** It is the last and most specific reference, so one look at it answers whether a thing can change.
- **Phases** let one language shape terrain and drive a door without giving either the wrong time budget.
- **Keep the VM.** Budget, determinism and faults are solved there; a second runtime would double the replay and save problem.

## 🔀 Alternatives considered

| Alternative | Why not |
| :--- | :--- |
| First draft of this ADR: `behaviour` blocks as the central element | Hides what an object *is*; the struct and `impl` split of the project lead is clearer |
| Struct inheritance | Deep chains; an articulated electric bus has no single natural parent |
| Slots with a concrete struct | An instance could then not install another kind of door |
| `impl` writes into the struct | The struct would then no longer say what the general thing is; two cars of a type could change each other |
| Everything mutable, or setters for state | Any script could change any door; saves and replays become unreliable |
| One language per domain | Weather, signals and people influence each other; eight small languages would each need tools and documentation |
| Extend `opts-script-lang` only | No declarative level, no part model |
| Types written everywhere | More noise in short functions; available per pack for those who want it |
| Types left out everywhere | Errors then appear far from their cause, and a reader has to guess what a function takes |
| Exceptions | Nobody sees in the source that a call can fail |
| Positions only in the 3D model | Every other place of a part would need another export |
| Embed Lua or Rhai | Decided against in D1; no units, no part model |
| A separate repository now | The host interface still changes often; every change would need two coordinated releases |

## 🔁 What changes in earlier decisions

- **D4** (fixed set of handlers per kind; writes only to declared outputs): kinds and handlers are replaced by traits and phases. Writing only to declared outputs stays and becomes stricter.
- **D7** (state resets when a declaration changes): stays for `opts-script-lang`. Anima keeps the state that still fits (specification part 3, section 3.8).
- **Stage D of the native pack strategy** (OMSI vehicles stay on `opts-omsi`): stays the default; the translator is added as an option.
- **Phase 23 note** ("never copies `.osc` syntax, scripts, or text"): stays true for Anima itself and for the repository.

## 🌊 Consequences

**Positive:** one language for all content; parts are reusable across domains; a fleet has individual cars at little cost; mistakes surface at compile time.

**Negative:** this is a large, long effort: a language, four libraries, a host interface per domain, a translator, documentation and tools. Paths and traits become a public interface that needs versions. A chain of deviations is harder to read than a single file, so the tools must show it.

**Risk:** the design grows faster than its proof. The countermeasure is the order below: no domain is built out before proofs 1 and 2 pass.

## 🪜 Order of work

1. Language specification, in parts: object model, types and mutability; instances, options, modules and order; phases and permissions; sequences, rules and state machines.
2. **Proof 1**, car 1520.
3. **Proof 2**, the stop: shows that the model holds outside vehicles.
4. `std` and the `opts` interface, with versions and permissions.
5. Domains one by one: vehicle parts, signals and right of way, people, weather, terrain. Each brings its part of `opts` and `transit`.
6. Legacy translator: faithful stage (C1), then lifting.
7. Editor and language tools: completion, chain of deviations, conversion from hands-off to source.

Each step becomes its own milestone.

## ☑️ Answered by the project lead (2026-12-31)

- **Name.** Anima. The extension is `.anima` and not `.anim`, which Unity and Maya use for animation files. A search on 2026-12-31 found no language of this name; it was not a trademark search.
- **Ownership check.** The light form of borrow checking in section 9: one owner per state, `give` moves it, no lifetimes.
- **Types.** Primitives (`int`, `float`, `bool`, `text`) always have a value; `Int`, `Float`, `Number` and `Optional<T>` may be `none`. A changeable variable has `mut` in its type.
- **Comparisons** are methods with a `bool` as the answer; `<`, `>`, `<=`, `>=` are short forms. **Pipes** are methods too.
- **Waiting** is no foreign element: a sequence simply waits, and `Async` wraps one that runs beside.
- **Modules** may belong to a type as well.
- **Style.** Statically typed, no syntactic sugar, compiled by OPTS itself.
- **One language for authors.** `opts-script-lang` becomes the internal form. Authors learn and see only the outward language.
- **Every new feature extends the language.** Item 12 of the Definition of Done.
- **Mutability.** The struct is immutable, the `impl` may be `mut`, the instance decides last (section 5).
- **The specification decides.** A written specification defines the language, and the Python compiler of the vehicle building project and the Rust compiler both follow it. The research for it is [OPTS-253](../../planning/issues/tasks/OPTS-253-research-one-definition-of-the-language.md).

## ❓ Still open

- **Clean-room reading of the translator.** Section 13 is the project's technical reading of ADR-0002, not legal advice. Sharing translated scripts waits for a lawyer.
- **Details of the syntax.** The examples show the direction. The [language specification](../anima/README.md) decides.

## 🔗 References

- [What modern languages offer Anima](../../dev/research/opts-scripting/252-modern-language-survey.md)
- [Native packs and VBL strategy](../../dev/research/native-packs-and-vbl-strategy-2026-12-29.md), [VBL compatibility summary](../../dev/research/vbl-compatibility-2026-12-29.md)
- [Scripting strategy with D1 to D8](../../dev/research/opts-scripting/219-strategy.md)
- [Phase 23](../roadmap/phase-23/README.md)
