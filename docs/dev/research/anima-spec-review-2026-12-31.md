# Anima specification review, 2026-12-31

Separate-reader review for OPTS-255, OPTS-256, OPTS-257 and OPTS-258 (milestone M-0208). It covers
[part 1](../../src/anima/01-types-and-objects.md), [part 2](../../src/anima/02-instances.md),
[part 3](../../src/anima/03-world.md), [part 4](../../src/anima/04-time-and-rules.md) and
[ADR-0061](../../src/adr/0061-anima-language.md). No specification file was edited. Each finding
gives the place, both conflicting quotes where there are two, a severity and a proposed wording.
The author decides which proposals to take.

## Scope and method

- Every line of the five files was read. Line numbers are those of `cat -n`.
- The grammars (part 1 section 1.12, part 2 section 2.11, part 3 section 3.13, part 4 section 4.10)
  were checked by reading them against every example and every form in the text. No parser was run.
- Every `A` code in the five files was listed with its places (`grep`). Codes used for two rules are in F-19 to F-21.
- All relative links in the five files resolve.
- Not checked: the OMSI data behind the census figures in part 2, the Rust code, and the conformance
  files of OPTS-261.

Severity: **High** = the text cannot be implemented as written, or an example the text uses is invalid.
**Medium** = two readings are possible, or a rule that the compiler must decide is missing.
**Low** = wording or consistency.

Counts: 5 High, 23 Medium, 14 Low (42 findings), plus two notes (F-43, F-44).

## Open points and the separate-reader box

The four tickets require a decided set of open points before the separate-reader box can be ticked.
Not all are decided, so **the box stays unticked in all four tickets.**

| Part | Open points (section) | Status |
| :--- | :--- | :--- |
| 1 | O4 (unit list) and O6 (lists from 1) | open: 1.15 rows O4 and O6 |
| 2 | O3 (further wraps) | open: 2.12 O3 |
| 3 | O1 (limits) and O5 (migrate block) | open: 3.14 O1 and O5. O3 is decided, but on an undefined term (F-13) |
| 4 | O3 (three faults) and O5 (conversations) | open: 4.11 O3 and O5. O4 is only partly decided (F-12) |

## Findings

### A. Contradictions and wrong rules

**F-01 (High) Module names: lower case or capitalised?**
- `docs/src/anima/01-types-and-objects.md:19`: "| Fields, functions, variables, modules, options | lower case with `_` | `open_time` |"
- `docs/src/anima/02-instances.md:143`: "module RoofClimate of Musterbus_18 {"; grammar `02-instances.md:247`: `module = "module" TypeName "of" (thing | path) ...`
- Same in `docs/src/adr/0061-anima-language.md:159`: "module RoofClimate of Musterbus_18 {"
- Proposed: modules are lower case. Change the examples at 02:143, 02:164 and ADR:159 to `module roof_climate of Musterbus_18`, and 02:247 to `"module" name "of" (thing | path)`. If capitals are wanted instead, add modules to the capitalised row at 01:18 and to the 1.1 table, and say so in both files.

**F-02 (High) A module of the same name on an instance: replaces or sits beside?**
- `docs/src/anima/02-instances.md:158`: "If a fleet or an instance has a module of the same name, that one **replaces** the more general one."
- `docs/src/anima/02-instances.md:164`: "`module RoofClimate of "1520" { ... }` is allowed beside the one above, because it belongs to another layer."
- `docs/src/adr/0061-anima-language.md:167`: "the more specific module of the same name wins."
- Proposed: 02:164 → "A module of the same name on a fleet or an instance replaces the one on the type (above). A232 applies only to two modules of the same name on the same thing."

**F-03 (High) Connections in variants, modules and instances**
- `docs/src/anima/04-time-and-rules.md:384`: "`variant`, `module` and `instance` may add connections, or cut one with `disconnect tank_1.outlet -> door_2.supply`."
- Grammar `04-time-and-rules.md:406`: "struct     += event | connect". Part 2 grammar has no `connect` in `variant` (02:239), `command` (02:248) or `instance` (02:241).
- Proposed: add `connect` to the grammar: `added` → `(added | connect)` in `variant`; `command = ... | connect` in `module`; `(change | option | connect)` in `instance`. Or delete the sentence at 04:384 and say that connections are written in a struct only.

**F-04 (High) Enum cases: lower case in the grammar, capitals in the text**
- `docs/src/anima/03-world.md:297`: "case        = name (\"(\" parameters \")\")? (\"formerly\" name)?"
- `docs/src/anima/01-types-and-objects.md:18`: "Types, traits, variants, cases of an `enum` | words with capitals"; examples at 01:218-224 (`Closed`, `Moving(speed: float)`); part 1 grammar at 01:394 uses `Case`.
- Proposed: 03:297 → `case = TypeName ("(" parameters ")")? ("formerly" TypeName)?`, so 1.12 and 3.13 agree.

**F-05 (High) `moves` is mandatory in the grammar but optional in the text**
- `docs/src/anima/04-time-and-rules.md:407`: "field      += \"state\" name \":\" type \"=\" expression (\"on\" \"fault\" pattern)? \"moves\" \"{\" items(Case \"=>\" Case (\",\" Case)*) \"}\""
- `docs/src/anima/04-time-and-rules.md:298`: "`moves` may be left out. Then every change is allowed."
- Part 1 has a state without `moves` at `01-types-and-objects.md:240` ("state phase: DoorPhase = Closed  // state"), so the grammar rejects the text's own example.
- Proposed: make the clause optional: `("moves" "{" items(Case "=>" Case ("," Case)*) "}")?`. Also merge the three productions for state fields (01:388, 02:237, 04:407) into one.

**F-06 (Medium) When an `on phase` sequence is cancelled**
- `docs/src/anima/04-time-and-rules.md:290`: "It starts in the tick after the state is entered and **is cancelled as soon as the state is left**."
- `docs/src/anima/04-time-and-rules.md:291`: "After `self.phase = Ready`, the turn still runs to its next wait; then the sequence of the old state ends."
- Proposed: 04:290 → "…and **is cancelled at the end of the turn in which the state is left**." This matches 04:291 and the cancellation rule of 4.2.

**F-07 (Medium) `default.` inside an instance's own reaction**
- `docs/src/anima/04-time-and-rules.md:250`: "If an instance has its own version of a reaction, it replaces the one of the type. `default.` is not available there."
- `docs/src/anima/02-instances.md:86`: "`default.` calls the next more general layer, including its wraps. Outside such an `impl` it does not exist (`A209`)." and 02:85: "an `impl` for an instance path is completed by the type's `impl`."
- Proposed: 04:250 → "…it replaces the one of the type; `default.` calls the replaced version (section 2.3, A209)." Part 2 already allows `default.` inside an instance's `impl`.

**F-08 (Medium) `accept into` is a fourth form that the answer table does not list**
- `docs/src/anima/04-time-and-rules.md:206`: "a question without a result takes `accept` alone. Any other form is an error (`A422`)." The table at 04:199-203 has `accept value`, `refuse Error` and `hold` only.
- `docs/src/anima/04-time-and-rules.md:218`: "if self.ticket.is_none() { accept into self.ticket } else { refuse HandsFull }"; grammar 04:395: `"accept" (expression | "into" "self" "." name)?`.
- Proposed: add a row "`accept into self.name` | stores the given thing in `self.name` and ends the question with `ok`" and list it in 04:206 among the allowed forms.

**F-09 (Medium) `new Async(x)` is listed as a way of dealing with a call**
- `docs/src/anima/04-time-and-rules.md:129`: "A call that can fail must be dealt with in one of four ways."; 04:136: "| `new Async(x)` | fetch the result later |".
- `docs/src/anima/01-types-and-objects.md:157`: "**A function without brackets is handed over, not called.**" ADR:435 (criterion A11) lists three ways: "Leaving out both `ask`, `else` and `try` does not compile."
- Proposed: delete row 04:136. Add "`new Async(x)` hands the function over without calling it; its failure is dealt with at `request` (section 4.2) in one of the three ways above." Change 04:129 to "three ways".

**F-10 (Medium) The `give` rule and the question handover**
- `docs/src/anima/01-types-and-objects.md:359`: "The old name is dead afterwards (`A191`), also when it was given away in only one branch."
- `docs/src/anima/04-time-and-rules.md:222`: "The name `ticket` is dead in the `ok` branch and alive in all others."
- Proposed: add to 01:359: "A thing handed over with a question (`ask … (item: give x)`, section 4.4) keeps its name `x` in every branch in which the question was not accepted."

**F-11 (Medium) `Port<medium>` is not a type of the grammar, and the media are fixed**
- `docs/src/anima/01-types-and-objects.md:57`: "and `Port<medium>` for connections"; the `plain` production at 01:405 has no `Port`.
- `docs/src/anima/04-time-and-rules.md:424`: "type       += \"Port\" \"<\" (\"Air\" | \"Current\" | \"Heat\") \">\""
- Proposed: 1.2 → "`Port<Air>`, `Port<Current>` and `Port<Heat>` (section 4.9); further media are added to the list there." Add `Port` to `plain` in 1.12, or state that it is defined in 4.10.

**F-12 (Medium) Status of O4 in part 4 contradicts itself**
- `docs/src/anima/04-time-and-rules.md:378`: "**Decided 2026-12-31** (section 4.11, O4)."
- `docs/src/anima/04-time-and-rules.md:434`: "**Open:** fuel, which the tendency does not name".
- Proposed: 04:378 → "**Partly decided** (section 4.11, O4): coolant is the next medium; fuel is open." OPTS-258 says "O1, O2 and O4 are decided"; that must be corrected too.

**F-13 (Medium) A decided point uses a term that is not defined**
- `docs/src/anima/03-world.md:95`: "…packs that belong to one vehicle…. Whether a pack \"belongs to one vehicle\" is not yet defined in the pack file."
- `docs/src/anima/03-world.md:319` (3.14 O3): "Decided 2026-12-31: told; for `world.spawn` and `traffic.control` in packs that belong to one vehicle, the player also agrees".
- Proposed: either define it in 3.1 (for example a key `vehicle = "Musterbus_18"` in `[anima]`), or set O3 to "partly open: the meaning of 'belongs to one vehicle'". The second is the honest status.

**F-14 (Medium) Three phases in the ADR, two rows in the text**
- `docs/src/anima/03-world.md:28`: "ADR-0061 names three phases. In the rules, `tick` and `event` are the same: both run inside a simulation step."; the table at 03:30-34 has `build` and `tick` only.
- `docs/src/adr/0061-anima-language.md:209`: "Anima has three **phases**:"; ADR:215: "| `event` | when something happens | speech, ticket printing, faults |".
- Proposed: 3.2 → "ADR-0061 names three phases. `event` runs inside `tick` (section 4.5) and shares its budget (ADR-0061, section 12), so the table has two rows." Or add an `event` row.

**F-15 (Medium) Permission name for placing things**
- `docs/src/anima/03-world.md:75`: "Only `world.place(...)` puts it into the world, at step 1 of the next tick."
- `docs/src/anima/03-world.md:102`: "| `world.spawn` | placing things in the world and removing them |"
- Proposed: 3.4 row → "`world.spawn` | `world.place(...)` and removal (section 3.3)".

**F-16 (Medium) Permissions of a question**
- `docs/src/anima/03-world.md:92`: "A question runs with the permissions of the one who is asked. Whoever offers a question that changes the weather writes `uses weather.write` behind it, and so everybody can see it."
- Proposed: "A `question` that changes the world writes its `uses` in its signature in the trait. The thing that answers may use only the permissions declared there (A322)." Then the sentence "runs with the permissions of the one who is asked" can go.

**F-17 (Medium) Reactions to an event of a thing behind a `Ref`**
- `docs/src/anima/04-time-and-rules.md:231`: "| `on self.printer.printed(ticket) { }` | when a part, or a thing behind a `Ref`, reports this event |"
- Grammar 04:413: `"self" ("." name)+ ("(" name ("," name)* ")")?`. Only `self` is accepted at the start.
- Proposed: 04:413 → `(name | "self") ("." name)+ ("(" name ("," name)* ")")?`, and the same for the `on` lines at 04:414.

**F-18 (Medium) `uses` on `rules` and `speech` is not in the grammar**
- `docs/src/anima/03-world.md:293`: "signature  += uses?                                    // behind \"fails\"; also question, rules, speech"
- Grammar `04-time-and-rules.md:417` (`rules = "rules" TypeName (...) "{" ...`) and 04:419 (`speech = ...`) have no `uses`.
- Proposed: add `uses?` after the parameter list in both productions.

**F-19 (Medium) A206 is used for two different rules**
- `docs/src/anima/02-instances.md:55`: "**State** cannot be set by a path, not even on a `new mut` instance (`A206`)." and the same line: "The definitions and options of a `new` instance cannot be set after loading (`A206`)".
- Proposed: give the second rule a new code, A215 (free today).

**F-20 (Medium) A004 is used for a rule that is not about syntax**
- `docs/src/anima/02-instances.md:159`: "Any other statement is an error (`A004`)."
- `docs/src/anima/01-types-and-objects.md:445`: "| `A004` | something specific was expected, such as `}` or a name |"
- Proposed: a new code A235 ("a statement that a module may not contain"). A004 stays for reading errors.

**F-21 (Low) A201 is used for a third rule**
- `docs/src/anima/02-instances.md:20`: "Two changes of the **same layer** to the same path are an error…" (A201); `04-time-and-rules.md:323`: "Two packs that both want to replace the same rule are an error (`A201`)."
- Proposed: 04:323 → new code A454 (free today).

**F-22 (Medium) "Identity" means two things**
- `docs/src/anima/03-world.md:49`: "things take their turn by their identity number, which every thing gets when it is created and which is saved."
- `docs/src/anima/02-instances.md:227`: "The seed comes from the full name of the instance alone, not from the drive."
- `docs/src/adr/0061-anima-language.md:205`: "Generated quirks … come from a seed derived from the identity of the instance".
- Proposed: ADR:205 → "come from a seed derived from the full name of the instance (part 2, section 2.10)".

**F-23 (Medium) The layer table does not list all the layers of the option order**
- `docs/src/anima/02-instances.md:9-18`: six layers, no `repaint` and no `player`.
- `docs/src/anima/02-instances.md:21`: "Options are settled first, in the order struct, variant, fleet, instance, repaint, player."
- Proposed: add rows for `repaint` and `player` with their place, or change 02:21 to refer to the table and say where repaints and the player sit.

**F-24 (Medium) No register of error codes**
- `docs/src/anima/01-types-and-objects.md:440-449` lists only `A001` to `A008`. Codes `A101` to `A470` appear only inside the text, and no table says what each means. Section 1.14 needs the names of the rules, and OPTS-261 / M-0209 need the codes to have conformance files.
- Proposed: add a section 1.16 "Error codes" with one line per code (code, section, meaning). Then a check can compare the codes in the text with the register. The duplicate codes in F-19 to F-21 are found this way.

**F-25 (Medium) Compiler rules without an error code**
The rules below are checks the compiler makes, or rules the author must follow, and no code is named:
- `docs/src/anima/01-types-and-objects.md:207`: "In the head of `if`, `switch`, `for` and `while`, a `new ... { }` needs parentheses" (parse error, no code).
- 01:212: "but not kept, because the list goes on owning it" (for an element that is lent from a list; A192 covers parameters only).
- 01:214: "`break` and `continue` do not exist." (what is reported when they are written?).
- 01:227: the number of names in a pattern.
- 01:274: "`trait PowerDoor: Door + Electric`" when a struct lacks `Electric`.
- 04:207: `accept`, `refuse` and `hold` outside `on ask`.
- 04:348: `say` outside a sequence or a speech.
- 04:384: `disconnect` of a connection that does not exist.
- 04:407 / 04:298: a `moves` case that the enum does not have.
- 02:162: the check of more than 1,024 combinations "happens while loading" (no code for a failure at load time).
- `docs/src/adr/0061-anima-language.md:320`: `ask` on a call that cannot fail "is reported as unnecessary" (a hint, but no code).
- Proposed: give each a code in the range of its part, or say in the text that it is a hint and name it. OPTS-258 already lists several of these; add the others to its list.

**F-26 (Medium) An example that is not valid under the rules**
- `docs/src/anima/04-time-and-rules.md:243`: "mut fn finish() { emit printed(Ref(self.ticket)) }" is written at the top level, outside an `impl`, but uses `self`. Under 1.10 and 1.5 `self` exists only in an `impl` or a struct, and a `mut fn` belongs to a thing.
- Proposed: put the function in an `impl mut` block of the thing that owns `self.ticket`, and name that block.

**F-27 (Medium) Acceptance example uses names that the text does not define**
- `docs/src/adr/0061-anima-language.md:421`: "car 1521, which consists of `new Musterbus_18 { year: 2019, condition: good }`."
- `docs/src/anima/02-instances.md:116-121` (option example): no `year`. Part 2 section 2.10 says the option is "`condition: Condition = Good`, with the cases `New`, `Good`, `Worn` and `Neglected`", and enum cases are capitalised (01:18).
- Proposed: `condition: Good` (or `Worn`), and either declare `year: int` as an option of `Musterbus_18` or drop it.

**F-28 (Medium) Faults or errors: four names, two categories**
- `docs/src/anima/04-time-and-rules.md:107`: "…and the runtime fault `AlreadyStarted` elsewhere. `request` before `execute` … is treated in the same way (`NotStarted`)."
- `docs/src/anima/04-time-and-rules.md:108`: "…afterwards the error is `AlreadyTaken`."
- `docs/src/anima/04-time-and-rules.md:104`: "`request` can always report `Cancelled`, besides the errors of the sequence."
- Proposed: say for each name whether it is an error (listed in `fails`, dealt with by the caller) or a fault (not catchable, section 4.3). For example: "`AlreadyTaken` and `Cancelled` are errors of `request`; `AlreadyStarted` and `NotStarted` are faults."

**F-29 (Medium) Curves are promised but not specified**
- `docs/src/adr/0061-anima-language.md:358`: "modules, curves and tables"; ADR:374: "`std` | units, maths, curves, timers, filters, seeded random".
- Parts 1 to 4 do not mention curves at all.
- Proposed: add a line to 1.15 (or a new open point) "Curves: not in edition 2027; `std` gets them with the domain steps (ADR-0061, order of work)."

**F-30 (Low) Test-only `.as(Struct)` against the rule on structs**
- `docs/src/anima/03-world.md:267`: "`.as(SwingDoor)` looks at the struct that is really installed … Only tests have this (`A360`)."
- `docs/src/anima/01-types-and-objects.md:275`: "Asking for a struct is an error (`A170`)." ADR:101: "Code that asks for a concrete struct breaks as soon as an instance installs another one."
- Proposed: 1.9 → "…Asking for a struct is an error (`A170`), except `.as(Struct)` in a `test` (section 3.11, `A360`)."

### B. Words that are used but not defined

**F-31 (Low) "Warning" is used, but the text has only errors and hints**
- `docs/src/anima/02-instances.md:186`: "Checks that give warnings: floating (`A241`)…"; ADR:379: "the compiler warns when it does."
- `docs/src/anima/01-types-and-objects.md:22`: "Another form is an error (`A101`), not a warning, so all packs look alike." Part 4 at 04:110 uses "hint".
- Proposed: use "hint" in 2.7 and in ADR:379, or define the three severities in 1.13.

**F-32 (Low) "Several spellings" is excluded, but the text has several**
- `docs/src/adr/0061-anima-language.md:356`: "…several spellings for one thing."
- `docs/src/anima/01-types-and-objects.md:48`: "`Float` is the short name of `Optional<float>`"; 01:34: "`30 %` (is `0.3`)".
- Proposed: ADR:356 → "a second spelling for a thing that already has one, except the short names of section 1.2 and the percent sign."

**F-33 (Low) Grammar notation and gaps**
- `docs/src/anima/01-types-and-objects.md:429`: "test        = expression \"is\" pattern"; no production uses `test`, and `expression` (01:419) refers to the operators by prose. Proposed: add `test` to `operand` or `expression`.
- `docs/src/anima/02-instances.md:233`: "The notation and the missing names are those of part 1", but the `+=` notation (02:237, 02:254, 02:265, 04:405) is not defined in part 1. Proposed: define in 1.12: "`X += …` adds alternatives to a production defined elsewhere."
- `docs/src/anima/02-instances.md:265`: `impl += "impl" "mut"? path "for" thing ("." way)? "{" ... "}"`: the `...` is not a production. Proposed: list the members.
- `docs/src/anima/04-time-and-rules.md:391`: "statement  += \"wait\" expression"; 04:400: "operand    += ask | \"wait\" \"until\" expression (\"within\" expression)?". Proposed: `wait = "wait" ("until" expression ("within" expression)? | expression)`.
- `docs/src/anima/03-world.md:298`: `renamed` is not used anywhere; 03:305: `since = "since" version`, and `version` is not defined.
- `docs/src/anima/01-types-and-objects.md:24`: `from` is reserved but no construct uses it. Proposed: remove it from the list or define its use.
- Percent literal: `docs/src/anima/01-types-and-objects.md:432` (`literal`) has no percent form; `docs/src/anima/02-instances.md:254` adds `literal += number "%"`. OPTS-255 names the same gap. Proposed: move the percent form into 1.12.

**F-34 (Low) Methods that the text uses but never defines**
- `docs/src/anima/04-time-and-rules.md:186-187`: "if self.phase.is_green() { accept 12 s } else if self.requests.full() { refuse BusyJunction }". Enums have no `is_green`, and lists have no `full`.
- Proposed: `if self.phase is Green { accept 12 s } else if self.requests.count() >= 8 { refuse BusyJunction }`, or define the methods.

**F-35 (Low) Examples that use names not declared in the same example**
- `docs/src/anima/02-instances.md:169-176`: `roof_unit` appears in an instance of a struct whose listing (169-173) has no `roof_unit`.
- `docs/src/anima/04-time-and-rules.md:362-367`: `connect … -> door_2.supply` in `struct Musterbus_18`, which has no `door_2`.
- `docs/src/anima/01-types-and-objects.md:376`: "`target: Ref<Stop> = Ref(stop)`" as a field value: `stop` is not in scope. Section 1.8 (line 254) allows a usual value to use constants and the fields above it only.
- Proposed: add the missing parts to each listing, or write "(declared as in section 2.5)".

**F-36 (Low) The "Definition" row of the struct table**
- `docs/src/anima/01-types-and-objects.md:248`: "| Definition | `name: Type` | nobody, or the setters of a `mut` instance |" versus 01:238: "open_time:  s = 2.1 s            // definition, with a usual value".
- Proposed: "`name: Type = value`".

**F-37 (Low) A trait that demands a sequence needs `impl mut`, and that is not said**
- `docs/src/anima/01-types-and-objects.md:305`: "`impl` only reads: it holds no `mut fn` and no `sequence` (`A182`)."; 01:264-265: "sequence open() fails DoorBlocked" in the trait; 01:282: "impl mut Door for SwingDoor".
- Proposed: add to 01:305: "A trait that demands a sequence is implemented with `impl mut`."

**F-38 (Low) "First unit of this list" and the angle row**
- `docs/src/anima/01-types-and-objects.md:124`: "**Stored** is always the first unit of this list".
- 01:98: "| Angle | `deg` `rad` |": the table lists `deg` first, but the stored unit is `rad`.
- Proposed: "Stored is the unit in the list below" (and keep the table), or list `rad` before `deg`.

### C. Numbers, decisions and examples

**F-39 (Low) "Exactly the same bits" is stated as a rule, but the save does not yet do it**
- `docs/src/anima/03-world.md:190`: "Numbers are written so that reading them gives exactly the same bits."
- `docs/src/anima/03-world.md:208`: "the session save writes decimal numbers with the precision of `f32`".
- Proposed: 03:190 → "Numbers must be written so that reading them gives exactly the same bits. Until the session save changes (ADR-0011), this is not yet met."

**F-40 (Low) ADR and part 1 disagree on which things must have a written type**
- `docs/src/adr/0061-anima-language.md:300`: "Fields, options, state, parameters, return values, traits | **must be written**"; `01-types-and-objects.md:129`: "Types must be written for fields, options, `state`, `out`, parameters and return values (`A130`)."
- Proposed: ADR:300 → "…`out` …" in place of "traits".

**F-41 (Low) `build fn` in the ADR omits `uses`**
- `docs/src/adr/0061-anima-language.md:255`: "build fn embankment(line: Path, height: m) { terrain.raise(line, height: height, slope: 1 / 1.5) }"; `03-world.md:142`: "build fn embankment(line: Path, height: m) uses terrain.write {".
- Both are allowed (a non-public function gets its permissions worked out). Proposed: add `uses terrain.write` to the ADR example so that it matches part 3.

**F-42 (Low) `tick.length` is not in the interface**
- `docs/src/anima/03-world.md:60`: "`tick.length` is the duration of a step." It is not in part 1 and not in the host list of 3.10.
- Proposed: list `tick.length` as a host value in 3.10.

**F-43 (Low) Re-used codes that mean the same thing: no change needed**
- A401 (only in a sequence): 04:45, 04:79, 04:213. A310 (foreign things): 03:68, 03:69. A144 (plain fn): 01:152, 03:212. A190 (writing another thing's state): 01:358, 04:381. These are one rule each, so they stay.

**F-44 (Low) The statement that `%` is not a literal is out of date**
- OPTS-255 says "`%` (`30 %`) is not a literal" in section 1.12. Part 2 now adds it (`02-instances.md:254`). The OPTS-255 note should say that the form lives in part 2 until 1.12 is updated (F-33).

## Ticket updates

Each ticket links this review. Each box stays unticked, for the reasons in the table above.

## Not done

- No specification file was changed; the findings are proposals for the author.
- The grammars were read, not parsed. A parser or the conformance files (OPTS-261) would find more.
- Proposed codes (A215, A235, A454) are free today, but only the author can allocate them.
