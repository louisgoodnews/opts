# OPTS-253: One definition of the content language for both compilers

**Date:** 2027-01-01. **For:** [OPTS-253](../../../planning/issues/tasks/OPTS-253-research-one-definition-of-the-language.md), [OPTS-252](../../../planning/issues/epics/OPTS-252-epic-vbl-as-a-complete-language.md), [ADR-0061](../../../src/adr/0061-anima-language.md).

**Status of this report:** partial. The Python compiler of the vehicle building project is not readable from this session (ticket line 37). Every statement about it below comes from the 2026-12-29 summary and is marked as such. Answers to questions 1, 2 and 4 are complete only for the Rust side.

## Short answer

- The definition should be the written specification in [docs/src/anima/](../../../src/anima/README.md) (edition `2027`, draft). It already has grammar, units, reading-error codes and the conformance-test convention. The `.vbl` surface that both compilers read today is a subset that is not yet checked against it.
- The two existing readers disagree on header, behaviour model, units, unknown names and diagnostic codes. Table 2 lists them.
- The Rust front-end (`opts-vbl`) silently drops input it does not understand. That is the most urgent gap, and it needs a fix before any suite is written against it.
- Proposal: a full second compiler in Python, checked by one shared conformance suite of `.anima` files with the `// error Axxx` convention of the spec (section 1.14). Recommendation kept from the decision brief.

## Sources and how they were read

| Source | What it gives | Read in this session |
| :--- | :--- | :--- |
| `crates/opts-vbl/src/` (`parser.rs`, `acoustics.rs`, `lower.rs`, `ast.rs`, `lib.rs`) and `crates/opts-vbl/tests/compile_vbl.rs` | The Rust reader of `.vbl` | yes, full read |
| `crates/opts-script-lang/src/vbl.rs`, `src/expr.rs`, `tests/vbl_interop.rs` | Diagnostic mapping and the unit list of the target language | yes |
| `docs/dev/research/vbl-compatibility-2026-12-29.md` | Summary of the Python side (header, handlers, units) | yes, summary only |
| `docs/dev/research/native-packs-and-vbl-strategy-2026-12-29.md` | Stage A (Python lowering) and Stage B (Rust front-end), decision D-P23-2 | yes |
| `docs/src/adr/0061-anima-language.md` | Object model, units, editions, compiler, conformance path | yes |
| `docs/src/anima/01-types-and-objects.md` (and parts 2 to 4 by reference) | Grammar, unit table, reading errors, conformance format | yes, parts 1 and README |
| `docs/dev/research/opts-scripting/252-modern-language-survey.md` | Feature survey, not conformance | yes |
| Python compiler (`src/vbl/`, `docs/vbl/` of the vehicle project) | Syntax, units, checks, modules | **no**, not reachable |
| WebAssembly spec test suite (`test/core`) | Example of a shared, implementation-neutral test suite | yes, via WebFetch |
| tc39 test262 | Example of a shared conformance suite used by several engines | yes, via WebFetch (metadata format not shown on the page) |
| Rust edition guide | How editions can change syntax | **no**: host did not resolve in this session |

## Question 1: What does each compiler accept, and where do they differ?

**Rust `opts-vbl`** (read in full). It accepts one top-level form, `vehicle <Name> { ... }`, with two blocks: `params` (one `name: number [unit]` per line) and `acoustics` (`room` and `portal` lines). Anything else is ignored or rejected as shown in table 2. It does not accept `on spawn` or `on tick` bodies; the lowering writes a fixed physics step instead (`crates/opts-vbl/src/lower.rs`, the emitted `on tick` text).

**Python compiler** (summary only, not verified). Per the 2026-12-29 summary (`vbl-compatibility-2026-12-29.md`, lines 17 to 19): header `script vehicle "<name>" { ... }`, handlers `on spawn` and `on tick(ctx)`, units `m`, `s`, `kmh`, `EUR`, diagnostics with path, line and column. Standard modules, checks and the full unit set are **not known**. The gap list in the same summary adds units `Bar`, `Kpa`, `Kw`, `Kn`, `Tonne`, `Deg`, `Rad`, `Kelvin`, `Hz`, `Db` to the OPTS side.

**Target language** `opts-script-lang` (`crates/opts-script-lang/src/expr.rs`, lines 40 to 58). Its units are `kmh`, `m`, `s`, `EUR`, `bar`, `kPa`, `kW`, `kN`, `t`, `deg`, `rad`, `K`, `Hz`, `dB`.

## Question 2: Which of it fits ADR-0061, and which needs migration?

ADR-0061 asks for an object model (`struct`, `trait`, `impl`, `variant`, `fleet`, `instance`), units on every physical value, ranges (`0..1`), `enum` with data, generic lists, modules, and `test` blocks. The `.vbl` surface has none of the object model. It has one vehicle per file, scalar parameters and the two acoustic declarations.

| Fits the ADR as it is | Needs a migration |
| :--- | :--- |
| Units on physical values (the `power: 260 kW` style) | Header `vehicle X {` or `script vehicle "x" {` becomes a `struct` and an `instance` |
| Room and portal declarations (as input to acoustics) | Fixed physics in `lower.rs` becomes author-written behaviour (`sequence`, `rules`, part 3 and 4) |
| Deterministic lowering into one bytecode program | Unit spellings change (see table 2, row 3) |

Migration size: `native-packs-and-vbl-strategy-2026-12-29.md` line 71 refers to a real fleet of 63 vehicles compiled by the Python side. I did not count the `.vbl` files; the fleet is in the vehicle project (not verified).

Edition: the spec already declares edition `2027` (`docs/src/anima/README.md`, line 5), and ADR-0061 line 358 says that a pack names its edition so that a later edition can change syntax. This supports the decision brief's Q3 option b: break at the new edition, with a tool only if a real pack needs it.

## Question 3: How do other languages keep several implementations equal?

Checked in this session:

- **WebAssembly spec test suite.** Tests are flat, topic-named `.wast` files in the S-expression script format. One runner takes a binary by flag, and other implementations plug in the same way. Feature proposals get their own subdirectories. (WebFetch of `WebAssembly/spec/test/core`; the assertion directives are not on that page.)
- **test262 (ECMAScript).** Over 50,000 test files, each one a test case with metadata. It is a shared suite that several engines run through their own volunteer-maintained runners. Results are tied to specific engines. The metadata format is in `INTERPRETING.md`, which was not fetched.

Not checked in this session (general knowledge, to be verified before it is cited): the Rust edition mechanism (crates on different editions interoperate; a declared edition can change syntax), and the Go compatibility promise.

Lesson taken into the proposal: a suite is implementation-neutral, has a flat file layout, has one line-based expectation per test, and covers each rule by name. The ADR (section 14, criterion 3) also asks that the suite does not need OPTS to run.

## Question 4: Does the Python compiler stay a full second compiler, or call the Rust one?

Not verifiable for the Python side. The two decisions that exist point in different directions:

- The 2026-12-29 strategy (decision D-P23-2) asks for a pure-Rust front-end so that modders do not need Python. This argues for the Rust compiler as the runtime one.
- The ADR (section 14) says the language moves to its own repository once a written spec and a conformance suite exist. That does not require one implementation.

**Proposal:** full second compiler in Python for the vehicle project's own tools, checked by the same conformance suite as `opts-vbl`. Revisit option b (Python calls Rust) once the suite is stable. This is the brief's option a.

## Table 2: Differences between the readers, each with a proposal

Rows marked *Rust* are verified by reading the code. Rows marked *Python* come from the 2026-12-29 summary and cannot be checked from here.

| # | Area | Rust `opts-vbl` (file:line) | Other side | Proposal |
| :-- | :--- | :--- | :--- | :--- |
| 1 | Header | `vehicle <Name> {` (`parser.rs`, `parse_header`) | Python: `script vehicle "<name>" {` (Python, summary line 17). Spec: `struct` and `instance` (part 2) | Spec form; a `.vbl` file of the old header is migrated (Q2). |
| 2 | Behaviour | No handlers. Unknown `on` blocks are skipped without a message (`parser.rs`, block handling at depth 2) and the physics is fixed in `lower.rs` | Python: `on spawn`, `on tick(ctx)` (summary line 18). Spec: `sequence`, `rules`, budget (parts 3, 4) | Author-written behaviour in spec form. Fixed physics stays a test fixture, not a language feature. |
| 3 | Unit spellings | `to_si` accepts `t`, `tonne`, `kW`, `MW`, `kPa`, `bar`, `kmh`, `km/h` (`lower.rs` 37 to 42) | `opts-script-lang` has `t`, `kW`, `kPa`, `kmh`, but no `tonne`, `MW`, `km/h`, `kg`, `min`, `h`, `ms` (`expr.rs` 40 to 58). Spec: `kg`, `km/h`, `MW`, `Pa`, `degC`, `ms`, `min`, `h` (`01-types-and-objects.md` 91 to 113) | One unit table: the spec table (rule 1.3). Spelling `kmh` and `t` are migrated. |
| 4 | Unknown unit word | `to_si` returns the value unchanged (`lower.rs` 43). `mass: 18 lb` is read as 18 kg without a message | Spec: A008 (1.13) | Reject with A008. **Defect.** |
| 5 | Unknown parameter name | Ignored (`lower.rs` 60, `_ => {}`) | Spec and ADR section 12: unknown names and unused parameters are reported | Report with a code. The epic note (OPTS-252) already names this. **Defect.** |
| 6 | Trailing words on a param line | Only the second word is kept as the unit; the rest is dropped (`acoustics.rs` 45 to 55). `mass: 1 kg, power: 2 kW` loses `power` silently | Spec: one item per line or after a comma (1.12) | Reject extra words. **Defect.** |
| 7 | Unknown word in a room line | Skipped (`acoustics.rs` 104, `_ => i += 1`). `lowpass` without `Hz` is accepted (85 to 90) | Spec: A001 to A008 | Reject; require the unit. **Defect.** |
| 8 | Non-finite numbers | Rust's `f64` parser accepts `inf` and `NaN` (`acoustics.rs` 49 to 51) | Spec: A003 for a number that does not fit its type | Reject non-finite numbers. |
| 9 | Ranges | Values are clamped silently (`lower.rs` 57, `mass = si.max(1.0)`) | Spec 1.2: a constant outside its range is A111 | Report A111; clamping only for calculated values, reported once. |
| 10 | Duplicate names | Two rooms with one name are accepted (`acoustics.rs` `validate_acoustics` checks only portals) | Spec: duplicate names are an error (part 1) | Reject duplicates. |
| 11 | Reserved `exterior` | Special-cased in `lower_acoustics` (`lower.rs`) | Not in spec | Decide with the owner (open point O-R1 below). |
| 12 | Diagnostic codes, spelling | Parser and validator emit CamelCase (`ExpectedToken`, `InvalidNumber`, `UnknownName`; `parser.rs` 38, 42, 47, 64, 72, 80, 115, 126; `acoustics.rs` 17) | `map_vbl_error_code` matches snake_case (`expected_token`, `unknown_name`; `opts-script-lang/src/vbl.rs` 50, 57). Every other kind falls to `ErrorCode::Unsupported`, printed as `P003` | **Defect:** every `.vbl` diagnostic reaches the editor as `P003`. The interop test (`tests/vbl_interop.rs` line 86) checks only `unknown_kind`. Proposal: one code table with the spec's `A` codes, and a test per kind. |
| 13 | Block structure | Block starts only when the line starts with `params` or `acoustics` (`parser.rs`); `vehicle X { params {` on one line is not recognised | Spec: free layout with newline or comma separators (1.12) | Specify layout in the spec; one rule for both compilers. |
| 14 | Python diagnostics | Rust: path, line, column (`VblDiagnostic`) | Python: `Span(path, line, column)` (summary line 20) | Same span form; add a column for every error. |
| 15 | Lists, enums, modules, tests | Absent | Spec part 1 (`enum`, `List<T>`), part 3 (`test` blocks) | Not in the first cut. The suite covers only the rules that exist. |

## Proposed outline of the specification

The spec draft already has the outline. One change: it must say in one place which grammar is the source of truth for both compilers.

1. Files, names and values; unit table (rule 1.3). **One unit list, with the spec's spellings.**
2. Reading errors: the code table of section 1.13, extended to everything in table 2 rows 4 to 10 and 12.
3. Object model (parts 1 and 2).
4. Phases, permissions, budget (part 3).
5. Sequences, rules, state machines (part 4).
6. Edition and pack rule: a pack names its edition; a compiler refuses an edition it does not know.
7. Conformance (section 1.14 and the format below).

## Proposed format of the conformance tests

- One test is one `.anima` file, as in section 1.14. The first line names the rule. Expected errors are comments on the line they belong to: `// error A008`.
- A compiler passes when it reports exactly the named codes on exactly those lines, and nothing else. Column is optional in the first cut.
- Files live in one directory in the repository, for example `conformance/anima/edition-2027/`, grouped by spec part. Neither compiler is a dependency of that directory.
- A small runner is written once, in Python, and the Rust side calls it through its own test. The runner needs nothing from OPTS (ADR section 14, criterion 3).
- Positive tests (must compile, with a `test` block of part 3 once it exists) use `// ok` on the line they check.

### Worked test (proposal)

```text
// rule 1.3 units: a word behind a number must be a unit
struct Bus {
    mass: kg = 18 lb      // error A008
}
```

Expected: exactly one error, `A008`, on line 2. Today `opts-vbl` reads `18 lb` as 18 kg and reports nothing (table 2, row 4). Whether the Python compiler rejects it cannot be checked here. Once the Python side is readable, this test is the first one to run on both compilers.

## What could not be verified

- The Python compiler: syntax, units, checks, modules, diagnostics. All Python rows in table 2 are from the summary only.
- Fleet size and the content of the `.vbl` files (the migration work of question 2).
- The Rust edition mechanism (host not reachable in this session).
- The metadata format of test262 (`INTERPRETING.md` not fetched) and the WebAssembly assertion directives.
- No Rust test was run; `cargo` was not used in this session, as instructed. The defects in table 2 are from reading the code, and the mapping defect (row 12) should be confirmed by a test before it is fixed.

## Decisions for the project lead

Each with a recommendation. Items 1 to 3 come from the decision brief of 2026-12-31 and are not decided here.

1. **Q1, full second compiler or call Rust.** Recommendation: a (full second compiler, one shared suite). *Owner decision, open.*
2. **Q2, access to `src/vbl/` and `docs/vbl/` of the vehicle project.** Recommendation: copy the two folders or a summary where this session can read them, after a licence and clean-room check (CLAUDE.md section 8). *Owner decision, open.* Without it, questions 1, 2 and 4 stay open.
3. **Q3, migration or break at the new edition.** Recommendation: b (break at edition 2027, tool only if a pack needs it). *Owner decision, open.*
4. **Open point O-R1: the name `exterior`.** Keep it as a reserved room name, or make it a library value? Proposal: a reserved name, written in the spec, not a special case in the compiler. *Owner decision, open.*
5. **Unknown-unit policy.** Proposal: rejection with A008 (table 2, row 4). Not a change of meaning; it needs the owner to accept that `.vbl` files with unknown units stop compiling.

## Acceptance check (ticket)

- [ ] Answers to the four questions with sources and with what could not be verified: **open**. Questions 1, 2 and 4 are answered for the Rust side only.
- [ ] Table of differences with proposals: **open** for the Python column. The Rust side and the spec side are complete (table 2).
- [x] Outline of the specification and format of the conformance tests with one worked test: section "Proposed outline" and "Proposed format".
- [x] Decisions for the project lead with a recommendation each: section "Decisions for the project lead".
