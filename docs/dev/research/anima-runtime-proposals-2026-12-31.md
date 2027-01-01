# Anima: proposals for run and compile speed (research, 2026-12-31)

Scope: make Anima fast to compile and fast to run, as a research input for [OPTS-320](../../planning/issues/epics/OPTS-320-anima-compile-speed.md) to [OPTS-322](../../planning/issues/epics/OPTS-322-anima-cost-measurement.md). Decided points are cited, not repeated: the VM, count budget, determinism and bytecode per pack ([ADR-0061 section 12](../../src/adr/0061-anima-language.md)); instances share one program (ADR section 12; proof A8); no cross-instance state writes within a tick (ADR section 2, "the order in which scripts run cannot change the result"); checks never look beyond one function ([ADR line 304](../../src/adr/0061-anima-language.md)); recursion banned in `tick` (part 1, functions, `A142`).

**Source gap.** The `opts-anima` crate is not on `origin/master` yet. Its lexer, parser and statements are on `agent/anima-parser` ([OPTS-260](../../planning/issues/tasks/OPTS-260-anima-lexer.md), [OPTS-261](../../planning/issues/tasks/OPTS-261-anima-parser-declarations.md), [OPTS-262](../../planning/issues/tasks/OPTS-262-anima-parser-statements.md)). So the proposals below are from the specification and ADR only. No source line is cited for the crate. Every number is a target to measure, not a result.

## Cost targets and how to measure them

| Cost | Measure |
| :--- | :--- |
| Parse | MB/s and allocations per file over a pack corpus, from the lexer/parser |
| Check | ms per vehicle pack; ms to recheck after a one-line edit |
| Compile | ms per vehicle type, cold and warm |
| Run | instructions and ns per `tick` for one bus with all systems (ADR section 12 measure); ns per tick for 100 and 1000 instances |
| Memory | bytes per instance with state and deviations (ADR proof A8 counts programs, not bytes) |
| Startup | ms from pack load to first tick, cold and warm cache |

## Proposals

Each proposal gives (a) the cost, (b) the expected effect and uncertainty, (c) risk and spec part, (d) its kind.

**P1. Intern names at lexing (parse, check).** Map every name to a `u32` symbol once per pack; spans as byte offsets.
(a) parse, check. (b) Fewer string allocations and faster name lookup in the checker. Effect is likely modest; uncertain until measured. (c) No spec change; section 1.13 lexical rules only. (d) code, in OPTS-260 before it merges. Prior art: standard (rustc `Symbol`); not novel.

**P2. Recheck by signature hash (check, compile).** Since inference never crosses a function, a body edit that keeps the signature needs only that function rechecked; callers are relinked. (a) check, compile after edit. (b) Edit latency falls from whole-pack to one function. Uncertainty: which types a signature names must be in the hash. (c) Depends on ADR section 12 "never looks beyond one function"; no spec change. (d) code. Prior art found: typed_python issue 433 (signature hash, relink callers), Rust RFC 1298 (external signature per function), sbt API hash. Not novel.

**P3. Check everything, generate code only for reached types (startup, compile).** Checking stays complete; bytecode is generated only for types reached by placed instances or the `uses` list. (a) startup, compile. (b) Loading a pack with 200 types and 5 in use should skip most codegen. Uncertainty: errors in unused types still must surface, which conflicts with lazy codegen only if codegen finds errors. (c) Touches part 3 packs (3.1) and the load rules. Spec decision: [OPTS-323](../../planning/issues/tasks/OPTS-323-anima-performance-spec-decisions.md), point D1. (d) code, after D1. Prior art: lazy compilation in JITs; not novel.

**P4. Block-level budget charging (run).** The compiler sums the cost of each basic block and charges the budget once at block entry, instead of per instruction. (a) run. (b) Fewer budget checks in the VM loop. Uncertainty: the fault fires at block entry, not at the faulting instruction, so the reported position changes. (c) Touches the fault rules of part 4 (`A` fault, "a used-up budget") and part 3 budget. Spec decision D2. (d) code plus spec decision. Prior art: EVM and WebAssembly gas metering, DTVM (arXiv 2504.16552, block costs at compile time). A search for fault positions under block charging gave no answer; the position question is open. Not novel.

**P5. Static call depth for `tick` (run).** `A142` bans recursion in `tick`, so the call graph of `tick` is a DAG. Frames for `tick` can be preallocated at the worst-case depth, and the per-call depth check goes. Trait calls break the graph; for them the budget still ends the call (part 1, functions). (a) run. (b) Fewer checks per call; memory known at load. Effect uncertain; depends on how many calls go through traits. (c) Part 1 (`A142`), part 3 budget. No new syntax. (d) code plus measurement. Prior art: JVM lightweight methods with no recursion, `lex-bytecode` call-depth cap, `jazz_vm` preallocated frames. Not novel.

**P6. Struct-of-arrays instance state with compile-time field slots (run, memory).** Fields of a type become dense array slots, fixed at compile time; an instance holds one row, and deviations are a sparse overlay (part 2). (a) run, memory. (b) No name lookup per access; state per instance smaller. Uncertainty: deviations from `new mut` may make rows dense anyway. (c) Part 2 (instances) and part 3 section 3.8 (state kept after a changed script): the row layout must survive a script change, which is a spec question. (d) code plus spec note. Prior art: archetype ECS and SoA layout (Madrona, arXiv 2606.14919); not novel as a layout. **Searched**: a scripting language with SoA across instances; no direct match found.

**P7. Batched `tick` over instances of one type (run).** All instances of a type run the same bytecode over SoA lanes. ADR section 2 already makes the result independent of script order, so lane order cannot change results. Floats stay unfused, as part 1 requires (IEEE 754, no fusion). (a) run. (b) Many doors, signs or cars per tick in one loop. Uncertainty: high; branchy code diverges lanes. Measure only after P6. (c) Part 1 number rules and part 4 tick order. No spec change if ADR section 2 holds. (d) code, later. Prior art: batched many-world simulators (Madrona, SIGGRAPH 2023) and vectorized DB interpreters. **Searched**: a deterministic scripting VM that batches one bytecode over instances; no match in one search. Novelty not claimed.

**P8. Sleep and wake for quiet instances (run).** A `tick` is skipped while no declared input changed and no timer is due. The compiler derives the inputs from the reads of `tick`. (a) run. (b) Many instances idle most ticks (doors, signs). Needs a measurement first: the share of no-op ticks in proof 1. (c) Part 4 (`tick`) and ADR section 2; the "wake" rule is new syntax or an implied rule. Spec decision D3. (d) measurement, then code. Prior art: Box2D island sleeping; Bevy change detection. Not novel.

**P9. Profile-pinned budget in `pack.toml` (run, startup).** The per-type budget is measured once and written to the pack; the loader checks that the host fits it. (a) run, startup. (b) No guessing of budgets; load fails early if a pack needs more. Uncertainty: budgets go stale when the host changes (already a recompile trigger). (c) Part 3 budget and `pack.toml`; it adds a field. Owner decision D4. (d) spec decision plus measurement. **Searched**: profile-guided optimization and per-tick script budgets were found separately (Android PGO guide; Makepad arcade budget note); no pinned-budget design in one search. Novelty not claimed.

**P10. Persistent bytecode cache (startup).** Key: source hash, compiler version, host interface hash. Editor and game share the cache; `anima check` uses the same checker (ADR section 12). (a) startup, compile. (b) Warm start avoids codegen. (c) No spec change. (d) code. Not novel.

**P11. Units erased after checking (run).** Unit and dimension errors are reported at compile time (ADR section 12), then bytecode works on plain floats, with no runtime tag. (a) run. (b) No cost for units at run time. Effect small; measure instructions per tick with and without units. (c) Part 1 section 1.3 units table; no change. (d) code. Prior art: F# units of measure are erased at run time; not novel.

**P12. Measure the VM first (measurement).** ADR section 12 says native code is considered only "if a measurement shows that the VM is too slow", but it names no number. Before any native-code talk, measure the existing `.osc` VM on a bus tick: instructions and ns per tick. That gives the baseline and the threshold question D5. (a) run. (b) Decides whether P4 to P7 are needed at all. (c) ADR section 12 and the `.osc` VM ([script VM](../../src/architecture/script-vm.md)). (d) measurement plus owner decision D5.

## Novel solutions

Per the owner's requirement, each novelty claim is checked against a search. Searches were standard mode; I read titles and snippets only.

- **N1. Batched SoA lanes for a deterministic scripting VM (P7, P6).** Searched: yes. No direct match. Novelty **not established**; treat as unverified.
- **N2. Pinned per-type budget from a profile, stored in the pack (P9).** Searched: yes. The parts exist separately (PGO, per-tick budgets). Novelty **not established**.
- **N3. Fault position under block-level charging (P4).** Searched: yes, no answer found. Open question, not a claim.
- **N4. Signature-local recheck because inference stops at one function (P2).** Searched: yes. Prior art found (typed_python, RFC 1298). **Not novel.** The only new part is the rule that ADR section 12 already states.

Everything else in this report is known practice. It is not claimed as novel.

## Decisions for the owner (OPTS-323)

- **D1.** Must errors in types that no instance uses fail the pack load? (P3)
- **D2.** Where is the budget fault reported: at the block, or at the instruction? (P4)
- **D3.** Is a `wake on` rule allowed, or do wakes follow only from declared reads? (P8)
- **D4.** Does `pack.toml` carry a pinned budget per type? (P9)
- **D5.** What VM time per bus tick is "too slow" for native code? (P12)

## Not done

- No reading of `opts-anima` source (not on `master`).
- No measurement; all effects are estimates.
- Search results are snippets, not full pages.
