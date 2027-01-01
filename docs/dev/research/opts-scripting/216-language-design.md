# OPTS-216: OPTS scripting language design

| Field | Value |
| :--- | :--- |
| **Story** | [OPTS-216](../../../planning/issues/tasks/OPTS-216-research-scripting-language-design.md) |
| **Milestone** | [M-0202](../../../src/roadmap/phase-22/M-0202.md) |
| **Status** | Research report. Every example is a PROPOSAL, not an accepted syntax. |
| **Date** | 2026-12-25 |
| **Clean-room** | ADR-0002. No OMSI file was opened by this session (see Clean-room facts). |

## Summary

1. Recommend a purpose-built OPTS language: a small, statically typed, block-structured language with a readable surface and event handlers.
2. Typed entity handles and `Option` lookups replace string names, so a missing object is a checked case, not a silent nil.
3. Runtime faults stop one handler call, emit a diagnostic with file and line, and never crash the simulation.
4. No recursion and no unbounded loops; a per-step instruction budget keeps scripts inside the fixed-step determinism rule.
5. Cost is the highest of the four families (own parser, checker, bytecode VM, editor services). Owner decision O1 must accept that cost, or choose an embedded Lua-like or Rhai-like language instead.

## Families

| Family | Example | Learnability (non-programmer) | Error model | Naming game objects | Typing | Sandbox fit | Embed cost |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| A. Lua-like (embed existing) | Lua 5.4, Luau | Good: small, few keywords. 1-based indexing and nil-as-default trip beginners. | `pcall` and error values; nil reads fail silently unless checked. | Tables keyed by string; a typo returns nil. Needs a wrapper layer for safety. | Dynamic. Typed variant (Luau) optional. | Good: sandbox by removing libraries and by per-state instruction limits. Engine-specific details to verify. | Low to medium: a C or Rust binding, a crate dependency, an FFI boundary. Licence and binding maintenance to check. |
| B. Python-like (embed full or subset) | CPython; Starlark-like subset | Best readability; the widest existing tutorial base. | Exceptions. Full CPython is heavy and has a global interpreter lock. | Attribute access; a typo raises at run time. | Dynamic (Starlark: frozen after load). | Weak for full CPython (time, I/O, non-determinism). Starlark is hermetic but forbids unbounded loops and recursion. | Full CPython: high (runtime size, startup, threading). Subset: medium, a second parser to maintain. |
| C. Declarative rules (event, condition, action) | Rule tables in data files | Best for non-programmers: "when X and Y, do Z". | Validation at load time; a rule either loads or is rejected. | Names are references checked at load. | Typed fields only; no general arithmetic. | Excellent: no loops, no state beyond declared fields. | Low: a parser and a rule engine, about the size of the existing data loaders. |
| D. Own typed block language (recommended) | OPTS language, designed here | Good if the surface is Python-like and the keywords are plain English; the editor carries the teaching load. | Checked at compile time; typed `Option` and `Result`; runtime faults become diagnostics. | Typed handles from queries and tags; the compiler rejects unknown names. | Static, with inference and unit types (`kmh`, `m`, `s`, `EUR`). | Excellent: we own the host surface; no ambient I/O; budgets are ours. | High: parser, checker, bytecode VM, diagnostics, editor services. Estimate: 3 to 6 milestones for a first slice (to be sized in OPTS-217). |

Assessment. Family C alone cannot express the state machines that a vehicle or ticket machine needs. Family B brings the most tutorial material but the least control over determinism. Family A is the cheapest real language with a sandbox story. Family D is the only option that meets every requirement in the owner's brief without an external language's semantics dictating ours. Its cost is the price of that control.

## Recommendation

Adopt Family D, with two borrowed ideas:

* From C: the event-handler form (`on tick`, `on event`, `on spawn`). A non-programmer reads each handler as a rule.
* From B: indentation-free but readable statements, plain English keywords, and no sigils.

Design rules (proposal):

1. **Static types with inference.** Every value has one type. No implicit conversion between `int`, `float`, `bool` and text. Unit types catch `km/h` used as `m/s`.
2. **Names are handles.** A script gets entities through typed queries (`world.find<Bus>(tag)`), returning `Option<Bus>`. The compiler rejects unknown properties. There is no nil.
3. **Errors.** `Option` and `Result` for expected cases. Unexpected faults (for example a division by zero in a handler) abort that handler call, write a diagnostic with script, line and entity, and keep the last good state. Three faults in a row disable the handler and show it in the editor.
4. **Bounded execution.** No recursion. `while` allowed only with an instruction budget per fixed step; `for` iterates over finite collections. This follows the fixed-step rule in [determinism-replays.md](../../../src/architecture/determinism-replays.md) section 1.
5. **Sandbox by construction.** Scripts see only the host surface the engine exports (vehicle, person, object, UI command, event). No file, network, clock or thread access. Time comes only from `ctx.dt` and `ctx.step`.
6. **Randomness** comes from a seeded generator per entity, as the runtime design already requires (see [osc-runtime.md](../../../src/architecture/osc-runtime.md), Variable System, Determinism).
7. **One file, one owner.** A script declares the kind it attaches to (`vehicle`, `person`, `object`, `extension`). The compiler rejects host calls that the kind does not own.

Risks: the surface may feel too strict for beginners (mitigation: the editor offers a fix for each error); the budget may trip on legitimate heavy scripts (mitigation: budget is per script kind and visible in the editor).

## Examples

All examples below are PROPOSALS. They are not implemented and are not accepted syntax.

### Vehicle script (proposal)

```
script vehicle "city-bus-a" {
  let limit: kmh = 50 kmh

  on tick(ctx) {
    if self.speed > limit {
      self.throttle = 0.0
    }
  }

  on event door.opened(door: Door) {
    if self.speed > 0.5 kmh {
      warn "Door opened while moving" at door
    }
  }
}
```

### Person script (proposal)

```
script person "passenger" {
  let goal: Option<Stop> = none

  on spawn {
    goal = world.nearest<Stop>(self.position)
  }

  on tick(ctx) {
    match goal {
      some(stop) if self.is_at(stop) => self.board_next(),
      some(_) => self.walk_toward(goal),
      none => self.idle(),
    }
  }
}
```

### Object script (proposal)

```
script object "ticket-machine" {
  let price: EUR = 2.50 EUR

  on event button.pressed(key: Key) where key == Key.Confirm {
    if self.credit >= price {
      emit sale(price)
      self.credit = self.credit - price
    } else {
      show "Insert more money"
    }
  }
}
```

### Core-extension example (proposal)

```
extension "tutorial-hotkey" {
  command "tutorial.show" {
    title: "Show tutorial"
    key: F1
  }

  on command "tutorial.show" {
    ui.toast("Opening the tutorial")
    app.open_panel(Panel.Tutorial)
  }
}
```

## Clean-room facts

No OMSI installation was found on this machine. A filesystem search of `/`, `/home`, `/opt` and the user home for `*omsi*`, `*.osc` and similar names returned no game files, so no vehicle or const file was read. The facts below are taken from OPTS's own design documents, which earlier sessions wrote from the corpus. They are behaviour and structure facts, written here in our own words. No OMSI syntax, keyword or script text is reused, and the example syntax above has no OMSI origin.

| # | Fact used by this design | Source (OPTS repo, commit c648b064) | How it was obtained |
| :--- | :--- | :--- | :--- |
| F1 | Scripts run on a stack-based machine with a float stack and a string stack; host calls pop arguments and push results. | [osc-runtime.md](../../../src/architecture/osc-runtime.md), "Callback registry" | Read from the OPTS design doc. Its claim comes from a corpus check (tagged [C] there). Not re-checked here. |
| F2 | A block runs to its end; there is no yield and no coroutine. | osc-runtime.md, "Execution model" | Read from the OPTS design doc. |
| F3 | Script parts run in a fixed front-to-back order each step, with separate init and frame blocks. | osc-runtime.md, "One consist step" | Read from the OPTS design doc. |
| F4 | Inputs and outputs are predefined variable lists, split by who writes them. | osc-runtime.md, "Variable interface" and "Three kinds of variable" | Read from the OPTS design doc. |
| F5 | Trigger kinds: key, hot-spot, engine, script; an engine trigger may return one number. | osc-runtime.md, "Trigger and event interface" | Read from the OPTS design doc (one case cited to a corpus file there). |
| F6 | Parts of one vehicle can share a variable store and are linked by control cables. | osc-runtime.md, Problem statement item 4 and "Stores" | Read from the OPTS design doc. |
| F7 | Event payloads are text (announcement names). | osc-runtime.md, Trigger and event interface | Read from the OPTS design doc. |

What the design takes from these facts: scripts need named inputs and outputs per object, a fixed step order, no blocking waits, and a way to pass events with payloads. None of them dictates syntax.

## Owner decisions

| ID | Question | Recommendation |
| :--- | :--- | :--- |
| O1 | Build our own language (Family D) and accept the cost, or embed an existing one (A or B)? | Build D for the first slice. Keep A as the named fallback if OPTS-217 finds the VM cost too high. |
| O2 | Braces or indentation for blocks? | Braces: the editor and error recovery are simpler, and the examples show them. |
| O3 | Static types required, or optional with inference? | Required, with inference, so beginners write no annotations. |
| O4 | Is a per-step instruction budget acceptable for `while`? | Yes. Budget per script kind, shown in the editor. |
| O5 | Should the handler set be fixed by kind (vehicle, person, object, extension), or open? | Fixed for the first slice; extension scripts may register commands. |

## What I could not verify

* Lua 5.4 and Luau: the sandboxing and embedding notes are from memory. `www.lua.org` did not resolve from this session, so the manual was not read.
* Rhai: the Rust embedding notes are from memory. `rhai.rs` did not resolve from this session.
* Crate names, licences and maintenance of Lua and Rhai bindings: not checked.
* Starlark's full rule set: the spec was read in part (first 100 000 of about 160 000 characters). The loop and recursion rules come from the part read.
* The Family D cost estimate (3 to 6 milestones) is an estimate; OPTS-217 must size it.
* OMSI-side behaviour: no game file was read, so F1 to F7 rest on OPTS documents and have not been checked against a game installation.
* Learnability for non-programmers: no user test was run. The claim is a design judgement.

## Sources

| Source | Read on | Used for |
| :--- | :--- | :--- |
| [docs/src/architecture/osc-runtime.md](../../../src/architecture/osc-runtime.md) (repo, commit c648b064) | 2026-12-25 | Clean-room facts F1 to F7 |
| [docs/src/architecture/determinism-replays.md](../../../src/architecture/determinism-replays.md) (repo, commit c648b064) | 2026-12-25 | Fixed-step and determinism rules |
| [docs/src/adr/0002-clean-room-policy.md](../../../src/adr/0002-clean-room-policy.md) (repo, commit c648b064) | 2026-12-25 | Clean-room policy |
| [docs/src/roadmap/phase-22/M-0202.md](../../../src/roadmap/phase-22/M-0202.md) (repo, commit c648b064) | 2026-12-25 | Scope and acceptance criteria |
| https://raw.githubusercontent.com/bazelbuild/starlark/master/spec.md | 2026-12-25 (first 100 000 characters) | Starlark: deterministic, no unbounded loops or recursion, frozen globals, no exceptions |
| https://github.com/bazelbuild/starlark/blob/master/spec.md | 2026-12-25 (navigation only, content cut) | Attempted; no content |
| https://www.lua.org/manual/5.4/manual.html | 2026-12-25, failed (host not resolved) | Not read |
| https://rhai.rs/book/ | 2026-12-25, failed (host not resolved) | Not read |
