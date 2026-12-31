# ISS-252: What modern languages offer VBL

**Date:** 2026-12-31. **For:** [ADR-0061](../../../src/adr/0061-vbl-as-a-language.md), [ISS-252](../../../planning/issues/epics/ISS-252-epic-vbl-as-a-complete-language.md).

The question of the project lead: a struct-like object, a general default behaviour attached to it, instances that are specific, immutability by default, implicit getters and setters. How do modern languages handle this, and what should VBL take over?

## Findings

| Topic | What the source says | Taken over in VBL |
| :--- | :--- | :--- |
| Default behaviour | Rust: a trait can carry default methods; a type keeps or overrides each one [1]. Swift: protocol extensions give implementations to conforming types [2] | `trait` with defaults, `impl` for the general behaviour of a struct |
| Asking for a capability | Swift: `is` and `as` test for conformance to a protocol, not only for a type [2] | `is <Trait>` is allowed, a test for a concrete struct is not |
| Immutability | Rust: variables are immutable by default, `mut` opts out [3] | immutable by default, `mut` opts out |
| Getters and setters | Kotlin: every property has a generated getter; a mutable one also has a setter; both can be replaced, for example for validation [4]. Swift: read-only computed properties [5] | the same rule |
| Reacting to a change | Swift: property observers run on every set, even with an equal value [5] | `on change`, but only when the value differs (own choice: fewer events per tick) |
| Changing part of a behaviour | Kotlin: `by` forwards an interface to an object, and single members can be overridden [6] | "wrap": the original runs, one member is changed |
| Exchangeable parts | Modelica: a `replaceable` component can be redeclared, limited by a `constrainedby` type [7] | a part slot names a trait; an instance puts any struct with that trait there |
| Who wins | OpenUSD: one fixed strength order over named kinds of layers; the strongest opinion wins [8]. Nickel: priorities `default` and `force`; equal priorities that cannot be combined are an error [9] | one fixed order; two changes of equal rank to one path are an error |
| Variants | OpenUSD variant sets, "switchable reference" [8]; Flecs prefab variants, which are prefabs that inherit from prefabs [10] | `variant`: a named set of changes to a type |
| Shared data | Flecs: inherited components are stored once and shared by the instances [10] | configuration shared until an instance changes it |
| Side effects | Koka: effects are inferred and are part of the function type; `total`, `exn`, `div`, `ndet`, `io` [11] | `uses` lists what a function may touch; inferred inside a module, written at its boundary |
| Sequences over time | Verse: `sync` waits for all, `race` cancels the losers; both need the `suspends` effect [12]. Godot: `await` a signal or coroutine [13] | `sequence`, `wait`, `all`, `first` |
| State machines | Modelica: clocked state machines; one assignment per variable and clock tick, conflicts are found in translation [14] | the same rule for state machines and outputs |
| Conflicting mods | Factorio: ordered data stages before the game runs; the game records which mod changed which prototype [15] | a build phase before the simulation; the chain of changes can be shown |

## Not taken over

- **General equation solving (Modelica).** Powerful for pneumatics and heating, but a solver inside the language costs predictability of time per tick. VBL gets connections with a fixed library solver instead.
- **Rollback of any failed condition (Verse).** The OPTS VM already drops the outputs of a failed call; a second transaction model is not needed.
- **Ownership and lifetimes (Rust).** They solve memory safety without a runtime. VBL runs in a VM, and its authors are not systems programmers.
- **Inheritance between structs.** Variants and traits cover the need.

## What I could not verify

- I read the documents, and tried none of the languages for this report.
- The Verse row rests on a search result that summarises the Book of Verse, not on the page itself. The same holds for Factorio.
- Two sources could not be loaded: Mojo traits and CUE.
- The statement about time per tick in "Not taken over" is a judgement, not a measurement.

## Sources

Read on 2026-12-31. The files marked (repo) were read from the official documentation repository.

1. Rust Book, ch. 10-02 Traits (repo `rust-lang/book`)
2. The Swift Programming Language, Protocols (repo `swiftlang/swift-book`)
3. Rust Book, ch. 03-01 Variables and Mutability (repo `rust-lang/book`)
4. Kotlin docs, Properties (repo `JetBrains/kotlin-web-site`)
5. The Swift Programming Language, Properties (repo `swiftlang/swift-book`)
6. Kotlin docs, Delegation (repo `JetBrains/kotlin-web-site`)
7. Modelica Specification, chapter Inheritance, Modification, and Redeclaration (repo `modelica/ModelicaSpecification`)
8. OpenUSD Glossary, entries LIVERPS, Opinions, VariantSet (repo `PixarAnimationStudios/OpenUSD`)
9. Nickel manual, Merging (repo `tweag/nickel`)
10. Flecs, Prefabs Manual (repo `SanderMertens/flecs`)
11. Koka tour, section on effects (repo `koka-lang/koka`)
12. Book of Verse, Concurrency: <https://verselang.github.io/book/14_concurrency/>
13. Godot docs, GDScript basics (repo `godotengine/godot-docs`)
14. Modelica Specification, chapter State Machines (repo `modelica/ModelicaSpecification`)
15. Factorio API docs, Data Lifecycle: <https://lua-api.factorio.com/latest/auxiliary/data-lifecycle.html>
